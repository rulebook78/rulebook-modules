//! `max-holders`: caps the number of identities that hold a token.
//!
//! Holders are counted per identity in the token's identity registry, not per
//! wallet, so one investor with several wallets counts once. Register this
//! module on the `Transferred`, `Created` and `Destroyed` hooks; missing one
//! makes the books drift.
//!
//! An operation is rejected only when it raises the holder count above the cap.
//! Forced and recovery transfers are exempt from the cap but are still counted.

#![no_std]

#[cfg(test)]
mod test;

use rulebook_shared::{self as shared, RulebookError};
use soroban_sdk::{
    contract, contractevent, contractimpl, contracttype, panic_with_error, Address, Env, String,
};
use stellar_tokens::rwa::compliance::{
    modules::{
        storage::{get_compliance_address, set_compliance_address, set_irs_address},
        ComplianceModule,
    },
    AccountSnapshot, TransferKind,
};

#[contracttype]
#[derive(Clone)]
enum Key {
    Max(Address),
    Count(Address),
    /// `(token, identity)`.
    Balance(Address, Address),
    PresetCompleted(Address),
}

/// Emitted when the holder cap of a token is set.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MaxHoldersSet {
    #[topic]
    pub token: Address,
    pub max: u32,
}

/// Emitted when an existing holder is recorded during migration.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HolderPreset {
    #[topic]
    pub token: Address,
    #[topic]
    pub identity: Address,
    pub balance: i128,
}

#[contract]
pub struct MaxHolders;

#[contractimpl]
impl MaxHolders {
    pub fn __constructor(e: &Env, admin: Address) {
        shared::init_admin(e, &admin);
    }

    pub fn admin(e: &Env) -> Address {
        shared::admin(e)
    }

    pub fn transfer_admin(e: &Env, new_admin: Address, operator: Address) {
        shared::transfer_admin(e, &new_admin, &operator);
    }

    /// Sets the identity registry used to map wallets of `token` to identities.
    pub fn set_identity_registry_storage(e: &Env, token: Address, irs: Address, operator: Address) {
        shared::require_admin(e, &operator);
        set_irs_address(e, &token, &irs);
    }

    /// Sets the holder cap. Lowering it below the current count removes nobody;
    /// it only stops the count from growing.
    pub fn set_max_holders(e: &Env, token: Address, max: u32, operator: Address) {
        shared::require_admin(e, &operator);
        shared::write(e, &Key::Max(token.clone()), &max);
        MaxHoldersSet { token, max }.publish(e);
    }

    /// Records a holder that existed before the module was bound. Setting the
    /// same identity again replaces its balance.
    pub fn preset_holder(
        e: &Env,
        token: Address,
        identity: Address,
        balance: i128,
        operator: Address,
    ) {
        shared::require_admin(e, &operator);
        if Self::is_preset_completed(e, token.clone()) {
            panic_with_error!(e, RulebookError::PresetAlreadyCompleted);
        }
        if balance < 0 {
            panic_with_error!(e, RulebookError::InvalidConfig);
        }
        let old = Self::identity_balance(e, token.clone(), identity.clone());
        set_balance(e, &token, &identity, old, balance);
        HolderPreset {
            token,
            identity,
            balance,
        }
        .publish(e);
    }

    /// Closes the preset phase for `token`.
    pub fn mark_preset_completed(e: &Env, token: Address, operator: Address) {
        shared::require_admin(e, &operator);
        shared::write(e, &Key::PresetCompleted(token), &true);
    }

    pub fn is_preset_completed(e: &Env, token: Address) -> bool {
        shared::read(e, &Key::PresetCompleted(token)).unwrap_or(false)
    }

    /// The configured cap, or `None` if the rule is not configured.
    pub fn max_holders(e: &Env, token: Address) -> Option<u32> {
        shared::read(e, &Key::Max(token))
    }

    /// Number of identities with a non-zero balance.
    pub fn holder_count(e: &Env, token: Address) -> u32 {
        shared::read(e, &Key::Count(token)).unwrap_or(0)
    }

    pub fn identity_balance(e: &Env, token: Address, identity: Address) -> i128 {
        shared::read(e, &Key::Balance(token, identity)).unwrap_or(0)
    }
}

/// Stores a new identity balance and keeps the holder count in step.
fn set_balance(e: &Env, token: &Address, identity: &Address, old: i128, new: i128) {
    let key = Key::Balance(token.clone(), identity.clone());
    if new == 0 {
        e.storage().persistent().remove(&key);
    } else {
        shared::write(e, &key, &new);
    }
    let count = MaxHolders::holder_count(e, token.clone());
    let count = match (old == 0, new == 0) {
        (true, false) => count.checked_add(1),
        (false, true) => count.checked_sub(1),
        _ => return,
    };
    let count = count.unwrap_or_else(|| panic_with_error!(e, RulebookError::MathOverflow));
    shared::write(e, &Key::Count(token.clone()), &count);
}

fn debit(e: &Env, token: &Address, identity: &Address, amount: i128) {
    let old = MaxHolders::identity_balance(e, token.clone(), identity.clone());
    if old < amount {
        panic_with_error!(e, RulebookError::BalanceUnderflow);
    }
    set_balance(e, token, identity, old, old - amount);
}

fn credit(e: &Env, token: &Address, identity: &Address, amount: i128) {
    let old = MaxHolders::identity_balance(e, token.clone(), identity.clone());
    let new = old
        .checked_add(amount)
        .unwrap_or_else(|| panic_with_error!(e, RulebookError::MathOverflow));
    set_balance(e, token, identity, old, new);
}

/// Rejects the operation if it raised the holder count above the cap.
fn enforce_cap(e: &Env, token: &Address, count_before: u32) {
    let max = MaxHolders::max_holders(e, token.clone())
        .unwrap_or_else(|| panic_with_error!(e, RulebookError::NotConfigured));
    let count = MaxHolders::holder_count(e, token.clone());
    if count > count_before && count > max {
        panic_with_error!(e, RulebookError::MaxHoldersExceeded);
    }
}

#[contractimpl(contracttrait)]
impl ComplianceModule for MaxHolders {
    fn on_transfer(
        e: &Env,
        from: AccountSnapshot,
        to: AccountSnapshot,
        amount: i128,
        kind: TransferKind,
        token: Address,
    ) {
        get_compliance_address(e, &token).require_auth();
        if amount <= 0 {
            return;
        }
        let from_id = shared::sender_identity(e, &token, &from.address);
        let to_id = shared::identity_of(e, &token, &to.address);
        if from_id == to_id {
            return;
        }
        let before = MaxHolders::holder_count(e, token.clone());
        debit(e, &token, &from_id, amount);
        credit(e, &token, &to_id, amount);
        match kind {
            TransferKind::Standard | TransferKind::Delegated(_) => enforce_cap(e, &token, before),
            TransferKind::Forced | TransferKind::Recovery => {}
        }
    }

    fn on_created(e: &Env, to: AccountSnapshot, amount: i128, token: Address) {
        get_compliance_address(e, &token).require_auth();
        if amount <= 0 {
            return;
        }
        let identity = shared::identity_of(e, &token, &to.address);
        let before = MaxHolders::holder_count(e, token.clone());
        credit(e, &token, &identity, amount);
        enforce_cap(e, &token, before);
    }

    fn on_destroyed(e: &Env, from: AccountSnapshot, amount: i128, token: Address) {
        get_compliance_address(e, &token).require_auth();
        if amount <= 0 {
            return;
        }
        let identity = shared::identity_of(e, &token, &from.address);
        debit(e, &token, &identity, amount);
    }

    fn name(e: &Env) -> String {
        String::from_str(e, "max-holders")
    }

    fn set_compliance_address(e: &Env, token: Address, compliance: Address, operator: Address) {
        shared::require_admin(e, &operator);
        set_compliance_address(e, &token, &compliance);
    }
}

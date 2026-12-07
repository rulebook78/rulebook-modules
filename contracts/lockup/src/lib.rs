//! `lockup`: time-based holding periods on a permissioned token.
//!
//! Every mint, and optionally every transfer, creates a lock lot on the
//! receiving wallet. A lot unlocks at `max(now + duration, release_at)`, in
//! ledger timestamp seconds. The duration is the one of the wallet's investor
//! class when it has one, otherwise the token default.
//!
//! OpenZeppelin ships `initial_lockup_period`, which counts ledgers and locks
//! mints only. This module uses timestamps, so holding periods do not drift
//! with ledger close time, and supports a fixed release date, investor classes
//! and locks on received tokens.
//!
//! Register it on the `Transferred`, `Created` and `Destroyed` hooks. Forced
//! transfers consume locks along with the seized tokens; recovery moves the
//! locks and the investor class to the new wallet.

#![no_std]

#[cfg(test)]
mod test;

use rulebook_shared::{self as shared, RulebookError};
use soroban_sdk::{
    contract, contractevent, contractimpl, contracttype, panic_with_error, Address, Env, String,
    Symbol, Vec,
};
use stellar_tokens::rwa::compliance::{
    modules::{
        storage::{get_compliance_address, set_compliance_address},
        ComplianceModule,
    },
    AccountSnapshot, TransferKind,
};

/// Maximum distinct unlock times per wallet. Lots that share an unlock time are
/// merged. A mint or receipt that needs one more lot is rejected; the holder's
/// existing tokens are not affected.
pub const MAX_LOTS: u32 = 100;

/// The lockup rule of a token.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rule {
    /// Holding period for wallets without an investor class override.
    pub duration_secs: u64,
    /// Nothing minted or received under this rule unlocks before this
    /// timestamp. Zero means no fixed date.
    pub release_at: u64,
    /// Also lock tokens received by transfer, not only minted tokens.
    pub lock_received: bool,
}

/// An amount that stays locked until `unlock_at`.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Lot {
    pub amount: i128,
    pub unlock_at: u64,
}

#[contracttype]
#[derive(Clone)]
enum Key {
    Rule(Address),
    /// `(token, class)`.
    ClassDuration(Address, Symbol),
    /// `(token, wallet)`.
    WalletClass(Address, Address),
    /// `(token, wallet)`.
    Lots(Address, Address),
    PresetCompleted(Address),
}

/// Emitted when the rule of a token is set.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleSet {
    #[topic]
    pub token: Address,
    pub duration_secs: u64,
    pub release_at: u64,
    pub lock_received: bool,
}

/// Emitted when the holding period of an investor class is set.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassDurationSet {
    #[topic]
    pub token: Address,
    #[topic]
    pub class: Symbol,
    pub duration_secs: u64,
}

/// Emitted when a wallet is assigned to, or removed from, an investor class.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WalletClassSet {
    #[topic]
    pub token: Address,
    #[topic]
    pub wallet: Address,
    pub class: Option<Symbol>,
}

/// Emitted when an existing lock is recorded during migration.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LockPreset {
    #[topic]
    pub token: Address,
    #[topic]
    pub wallet: Address,
    pub amount: i128,
    pub unlock_at: u64,
}

#[contract]
pub struct Lockup;

#[contractimpl]
impl Lockup {
    pub fn __constructor(e: &Env, admin: Address) {
        shared::init_admin(e, &admin);
    }

    pub fn admin(e: &Env) -> Address {
        shared::admin(e)
    }

    pub fn transfer_admin(e: &Env, new_admin: Address, operator: Address) {
        shared::transfer_admin(e, &new_admin, &operator);
    }

    /// Sets the rule for `token`. Existing lots keep their unlock time.
    pub fn set_rule(e: &Env, token: Address, rule: Rule, operator: Address) {
        shared::require_admin(e, &operator);
        shared::write(e, &Key::Rule(token.clone()), &rule);
        RuleSet {
            token,
            duration_secs: rule.duration_secs,
            release_at: rule.release_at,
            lock_received: rule.lock_received,
        }
        .publish(e);
    }

    /// Sets the holding period of an investor class.
    pub fn set_class_duration(
        e: &Env,
        token: Address,
        class: Symbol,
        duration_secs: u64,
        operator: Address,
    ) {
        shared::require_admin(e, &operator);
        let key = Key::ClassDuration(token.clone(), class.clone());
        shared::write(e, &key, &duration_secs);
        ClassDurationSet {
            token,
            class,
            duration_secs,
        }
        .publish(e);
    }

    /// Assigns a wallet to an investor class, or clears it with `None`.
    pub fn set_wallet_class(
        e: &Env,
        token: Address,
        wallet: Address,
        class: Option<Symbol>,
        operator: Address,
    ) {
        shared::require_admin(e, &operator);
        store_class(e, &token, &wallet, &class);
        WalletClassSet {
            token,
            wallet,
            class,
        }
        .publish(e);
    }

    /// Records a lock on tokens a wallet held before the module was bound.
    pub fn preset_lock(
        e: &Env,
        token: Address,
        wallet: Address,
        amount: i128,
        unlock_at: u64,
        operator: Address,
    ) {
        shared::require_admin(e, &operator);
        if Self::is_preset_completed(e, token.clone()) {
            panic_with_error!(e, RulebookError::PresetAlreadyCompleted);
        }
        if amount <= 0 || unlock_at <= e.ledger().timestamp() {
            panic_with_error!(e, RulebookError::InvalidConfig);
        }
        let mut lots = live_lots(e, &token, &wallet);
        add_to(e, &mut lots, Lot { amount, unlock_at });
        require_lot_bound(e, &lots);
        store_lots(e, &token, &wallet, &lots);
        LockPreset {
            token,
            wallet,
            amount,
            unlock_at,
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

    pub fn rule(e: &Env, token: Address) -> Option<Rule> {
        shared::read(e, &Key::Rule(token))
    }

    pub fn class_duration(e: &Env, token: Address, class: Symbol) -> Option<u64> {
        shared::read(e, &Key::ClassDuration(token, class))
    }

    pub fn wallet_class(e: &Env, token: Address, wallet: Address) -> Option<Symbol> {
        shared::read(e, &Key::WalletClass(token, wallet))
    }

    /// Lots that are still locked at the current ledger time.
    pub fn lots(e: &Env, token: Address, wallet: Address) -> Vec<Lot> {
        live_lots(e, &token, &wallet)
    }

    /// Total amount that is still locked at the current ledger time.
    pub fn locked_amount(e: &Env, token: Address, wallet: Address) -> i128 {
        total(e, &live_lots(e, &token, &wallet))
    }
}

fn store_class(e: &Env, token: &Address, wallet: &Address, class: &Option<Symbol>) {
    let key = Key::WalletClass(token.clone(), wallet.clone());
    match class {
        Some(class) => shared::write(e, &key, class),
        None => e.storage().persistent().remove(&key),
    }
}

fn live_lots(e: &Env, token: &Address, wallet: &Address) -> Vec<Lot> {
    let stored: Option<Vec<Lot>> = shared::read(e, &Key::Lots(token.clone(), wallet.clone()));
    let now = e.ledger().timestamp();
    let mut live = Vec::new(e);
    for lot in stored.iter().flat_map(|lots| lots.iter()) {
        if lot.unlock_at > now {
            live.push_back(lot);
        }
    }
    live
}

fn store_lots(e: &Env, token: &Address, wallet: &Address, lots: &Vec<Lot>) {
    let key = Key::Lots(token.clone(), wallet.clone());
    if lots.is_empty() {
        e.storage().persistent().remove(&key);
    } else {
        shared::write(e, &key, lots);
    }
}

fn checked_add(e: &Env, left: i128, right: i128) -> i128 {
    left.checked_add(right)
        .unwrap_or_else(|| panic_with_error!(e, RulebookError::MathOverflow))
}

fn total(e: &Env, lots: &Vec<Lot>) -> i128 {
    lots.iter()
        .fold(0, |sum, lot| checked_add(e, sum, lot.amount))
}

/// Adds a lot, merging it into an existing lot with the same unlock time.
fn add_to(e: &Env, lots: &mut Vec<Lot>, new: Lot) {
    for (index, lot) in lots.iter().enumerate() {
        if lot.unlock_at == new.unlock_at {
            let amount = checked_add(e, lot.amount, new.amount);
            lots.set(
                index as u32,
                Lot {
                    amount,
                    unlock_at: lot.unlock_at,
                },
            );
            return;
        }
    }
    lots.push_back(new);
}

fn require_lot_bound(e: &Env, lots: &Vec<Lot>) {
    if lots.len() > MAX_LOTS {
        panic_with_error!(e, RulebookError::TooManyLots);
    }
}

/// Locks `amount` newly minted to, or received by, `wallet`.
fn lock(e: &Env, token: &Address, wallet: &Address, rule: &Rule, amount: i128) {
    let duration = Lockup::wallet_class(e, token.clone(), wallet.clone())
        .and_then(|class| Lockup::class_duration(e, token.clone(), class))
        .unwrap_or(rule.duration_secs);
    let now = e.ledger().timestamp();
    let unlock_at = now.saturating_add(duration).max(rule.release_at);
    if unlock_at <= now {
        return;
    }
    let mut lots = live_lots(e, token, wallet);
    add_to(e, &mut lots, Lot { amount, unlock_at });
    require_lot_bound(e, &lots);
    store_lots(e, token, wallet, &lots);
}

/// Amount of `from` not covered by a live lock, before the operation.
fn unlocked(e: &Env, token: &Address, from: &AccountSnapshot) -> i128 {
    let locked = total(e, &live_lots(e, token, &from.address));
    from.balance.saturating_sub(locked).max(0)
}

fn require_unlocked(e: &Env, token: &Address, from: &AccountSnapshot, amount: i128) {
    if amount > unlocked(e, token, from) {
        panic_with_error!(e, RulebookError::TokensLocked);
    }
}

/// Removes the locked part of a privileged movement from `from` and returns it.
fn take_locked(e: &Env, token: &Address, from: &AccountSnapshot, amount: i128) -> Vec<Lot> {
    let mut remaining = amount.saturating_sub(unlocked(e, token, from)).max(0);
    let mut kept = Vec::new(e);
    let mut taken = Vec::new(e);
    for lot in live_lots(e, token, &from.address).iter() {
        let part = lot.amount.min(remaining);
        remaining -= part;
        if part > 0 {
            taken.push_back(Lot {
                amount: part,
                unlock_at: lot.unlock_at,
            });
        }
        if lot.amount > part {
            kept.push_back(Lot {
                amount: lot.amount - part,
                unlock_at: lot.unlock_at,
            });
        }
    }
    store_lots(e, token, &from.address, &kept);
    taken
}

fn require_rule(e: &Env, token: &Address) -> Rule {
    Lockup::rule(e, token.clone())
        .unwrap_or_else(|| panic_with_error!(e, RulebookError::NotConfigured))
}

#[contractimpl(contracttrait)]
impl ComplianceModule for Lockup {
    fn on_transfer(
        e: &Env,
        from: AccountSnapshot,
        to: AccountSnapshot,
        amount: i128,
        kind: TransferKind,
        token: Address,
    ) {
        get_compliance_address(e, &token).require_auth();
        if amount <= 0 || from.address == to.address {
            return;
        }
        match kind {
            TransferKind::Standard | TransferKind::Delegated(_) => {
                let rule = require_rule(e, &token);
                require_unlocked(e, &token, &from, amount);
                if rule.lock_received {
                    lock(e, &token, &to.address, &rule, amount);
                }
            }
            TransferKind::Forced => {
                take_locked(e, &token, &from, amount);
            }
            TransferKind::Recovery => {
                let moved = take_locked(e, &token, &from, amount);
                let mut lots = live_lots(e, &token, &to.address);
                for lot in moved.iter() {
                    add_to(e, &mut lots, lot);
                }
                // A recovery is never rejected, even past `MAX_LOTS`.
                store_lots(e, &token, &to.address, &lots);
                let class = Lockup::wallet_class(e, token.clone(), from.address.clone());
                if class.is_some() {
                    store_class(e, &token, &to.address, &class);
                    store_class(e, &token, &from.address, &None);
                }
            }
        }
    }

    fn on_created(e: &Env, to: AccountSnapshot, amount: i128, token: Address) {
        get_compliance_address(e, &token).require_auth();
        if amount <= 0 {
            return;
        }
        let rule = require_rule(e, &token);
        lock(e, &token, &to.address, &rule, amount);
    }

    /// Locked tokens cannot be burned.
    fn on_destroyed(e: &Env, from: AccountSnapshot, amount: i128, token: Address) {
        get_compliance_address(e, &token).require_auth();
        require_unlocked(e, &token, &from, amount);
    }

    fn name(e: &Env) -> String {
        String::from_str(e, "lockup")
    }

    fn set_compliance_address(e: &Env, token: Address, compliance: Address, operator: Address) {
        shared::require_admin(e, &operator);
        set_compliance_address(e, &token, &compliance);
    }
}

//! Helpers shared by the Rulebook compliance modules.
//!
//! Nothing here is a contract entry point. Each module contract exposes its own
//! interface and calls these functions for access control, TTL handling and
//! identity resolution.

#![no_std]

use soroban_sdk::{
    contracterror, contractevent, contracttype, panic_with_error, Address, Env, IntoVal,
    TryFromVal, Val,
};
use stellar_tokens::rwa::{
    compliance::modules::{storage::get_irs_client, MODULE_EXTEND_AMOUNT, MODULE_TTL_THRESHOLD},
    identity_registry_storage::IdentityRegistryStorageClient,
};

/// Error codes raised by Rulebook modules.
///
/// The `max-balance` and `country-filter` modules also raise the OpenZeppelin
/// `ComplianceModuleError` codes (383-399). Rulebook codes start at 900 so that
/// a failed transaction identifies the rule that rejected it. Reverted
/// transactions emit no events, so the error code is the only signal.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RulebookError {
    /// The operator is not the module admin.
    Unauthorized = 900,
    /// The rule has not been configured for this token. Modules fail closed.
    NotConfigured = 901,
    /// A configuration or preset argument is out of range.
    InvalidConfig = 902,
    /// A preset call was made after the preset phase was finalized.
    PresetAlreadyCompleted = 903,
    /// The module books are lower than the amount leaving a wallet. This means
    /// the module was bound to a token with balances that were never preset.
    BalanceUnderflow = 904,
    /// Checked arithmetic overflowed.
    MathOverflow = 905,
    /// `max-holders`: the operation would add a holder above the cap.
    MaxHoldersExceeded = 910,
    /// `lockup`: the operation would move tokens that are still locked.
    TokensLocked = 920,
    /// `lockup`: the wallet already holds the maximum number of lock lots.
    TooManyLots = 921,
}

#[contracttype]
#[derive(Clone)]
enum AdminKey {
    Admin,
}

/// Emitted when module administration moves to a new address.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdminTransferred {
    #[topic]
    pub previous_admin: Address,
    #[topic]
    pub new_admin: Address,
}

/// Stores the first admin. Call from the contract constructor only.
pub fn init_admin(e: &Env, admin: &Address) {
    e.storage().instance().set(&AdminKey::Admin, admin);
}

/// Returns the module admin.
pub fn admin(e: &Env) -> Address {
    e.storage()
        .instance()
        .get(&AdminKey::Admin)
        .unwrap_or_else(|| panic_with_error!(e, RulebookError::NotConfigured))
}

/// Requires that `operator` signed the call and is the module admin.
pub fn require_admin(e: &Env, operator: &Address) {
    operator.require_auth();
    if *operator != admin(e) {
        panic_with_error!(e, RulebookError::Unauthorized);
    }
    extend_instance(e);
}

/// Moves administration to `new_admin`. Both the current and the new admin must
/// sign, so control cannot be handed to an address that nobody can use.
pub fn transfer_admin(e: &Env, new_admin: &Address, operator: &Address) {
    require_admin(e, operator);
    new_admin.require_auth();
    e.storage().instance().set(&AdminKey::Admin, new_admin);
    AdminTransferred {
        previous_admin: operator.clone(),
        new_admin: new_admin.clone(),
    }
    .publish(e);
}

/// Extends the TTL of the module instance and its code.
pub fn extend_instance(e: &Env) {
    e.storage()
        .instance()
        .extend_ttl(MODULE_TTL_THRESHOLD, MODULE_EXTEND_AMOUNT);
}

/// Reads a persistent entry and extends its TTL if it exists.
pub fn read<K, V>(e: &Env, key: &K) -> Option<V>
where
    K: IntoVal<Env, Val>,
    V: TryFromVal<Env, Val>,
{
    let value = e.storage().persistent().get::<K, V>(key);
    if value.is_some() {
        e.storage()
            .persistent()
            .extend_ttl(key, MODULE_TTL_THRESHOLD, MODULE_EXTEND_AMOUNT);
    }
    value
}

/// Writes a persistent entry and extends its TTL.
pub fn write<K, V>(e: &Env, key: &K, value: &V)
where
    K: IntoVal<Env, Val>,
    V: IntoVal<Env, Val>,
{
    e.storage().persistent().set(key, value);
    e.storage()
        .persistent()
        .extend_ttl(key, MODULE_TTL_THRESHOLD, MODULE_EXTEND_AMOUNT);
}

/// Resolves `account` to its identity through the token's identity registry.
pub fn identity_of(e: &Env, token: &Address, account: &Address) -> Address {
    get_irs_client(e, token).stored_identity(account)
}

/// Resolves the sender of a transfer. Account recovery removes the old wallet
/// from the identity registry before the tokens move, so fall back to the
/// recovery record.
pub fn sender_identity(e: &Env, token: &Address, account: &Address) -> Address {
    let registry: IdentityRegistryStorageClient = get_irs_client(e, token);
    match registry.try_stored_identity(account) {
        Ok(Ok(identity)) => identity,
        _ => match registry.get_recovered_to(account) {
            Some(recovered) => registry.stored_identity(&recovered),
            // Re-issue the call so the registry's own error is reported.
            None => registry.stored_identity(account),
        },
    }
}

//! `country-filter`: decides who may receive a token from the country data in
//! the token's identity registry.
//!
//! Each token runs in one mode:
//!
//! * `Allow`: the receiver needs at least one registered country on the list.
//! * `Block`: no registered country of the receiver may be on the list.
//!
//! The list checks and storage are OpenZeppelin's `country_allow` and
//! `country_restrict` module logic. Countries are ISO 3166-1 numeric codes.
//!
//! Register it on the `Transferred` and `Created` hooks. The rule keeps no
//! books, so burns need no hook and forced or recovery transfers are exempt.

#![no_std]

#[cfg(test)]
mod test;

use rulebook_shared::{self as shared, RulebookError};
use soroban_sdk::{
    contract, contractevent, contractimpl, contracttype, panic_with_error, Address, Env, String,
    Vec,
};
use stellar_tokens::rwa::compliance::{
    modules::{
        country_allow::storage as allow,
        country_restrict::storage as block,
        storage::{set_compliance_address, set_irs_address},
        ComplianceModule, ComplianceModuleError,
    },
    AccountSnapshot, TransferKind,
};

/// How the country list of a token is applied.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Allow,
    Block,
}

#[contracttype]
#[derive(Clone)]
enum Key {
    Mode(Address),
}

/// Emitted when the mode of a token is set.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModeSet {
    #[topic]
    pub token: Address,
    pub mode: Mode,
}

#[contract]
pub struct CountryFilter;

#[contractimpl]
impl CountryFilter {
    pub fn __constructor(e: &Env, admin: Address) {
        shared::init_admin(e, &admin);
    }

    pub fn admin(e: &Env) -> Address {
        shared::admin(e)
    }

    pub fn transfer_admin(e: &Env, new_admin: Address, operator: Address) {
        shared::transfer_admin(e, &new_admin, &operator);
    }

    pub fn set_identity_registry_storage(e: &Env, token: Address, irs: Address, operator: Address) {
        shared::require_admin(e, &operator);
        set_irs_address(e, &token, &irs);
    }

    /// Sets the mode. The allow list and the block list are stored separately,
    /// so changing mode never reinterprets one as the other.
    pub fn set_mode(e: &Env, token: Address, mode: Mode, operator: Address) {
        shared::require_admin(e, &operator);
        shared::write(e, &Key::Mode(token.clone()), &mode);
        ModeSet { token, mode }.publish(e);
    }

    /// Adds countries to the list of the current mode.
    pub fn add_countries(e: &Env, token: Address, countries: Vec<u32>, operator: Address) {
        shared::require_admin(e, &operator);
        match require_mode(e, &token) {
            Mode::Allow => allow::batch_allow_countries(e, &token, &countries),
            Mode::Block => block::batch_restrict_countries(e, &token, &countries),
        }
    }

    /// Removes countries from the list of the current mode.
    pub fn remove_countries(e: &Env, token: Address, countries: Vec<u32>, operator: Address) {
        shared::require_admin(e, &operator);
        match require_mode(e, &token) {
            Mode::Allow => allow::batch_disallow_countries(e, &token, &countries),
            Mode::Block => block::batch_unrestrict_countries(e, &token, &countries),
        }
    }

    pub fn mode(e: &Env, token: Address) -> Option<Mode> {
        shared::read(e, &Key::Mode(token))
    }

    /// Whether `country` is on the list of the current mode.
    pub fn is_listed(e: &Env, token: Address, country: u32) -> bool {
        match require_mode(e, &token) {
            Mode::Allow => allow::is_country_allowed(e, &token, country),
            Mode::Block => block::is_country_restricted(e, &token, country),
        }
    }
}

fn require_mode(e: &Env, token: &Address) -> Mode {
    CountryFilter::mode(e, token.clone())
        .unwrap_or_else(|| panic_with_error!(e, RulebookError::NotConfigured))
}

fn check_receiver(e: &Env, token: &Address, to: &Address) {
    match require_mode(e, token) {
        Mode::Allow => {
            if !allow::can_receive(e, to, token) {
                panic_with_error!(e, ComplianceModuleError::CountryNotAllowed);
            }
        }
        Mode::Block => {
            if !block::can_receive(e, to, token) {
                panic_with_error!(e, ComplianceModuleError::CountryRestricted);
            }
        }
    }
}

// The hooks only read state, so they need no caller authentication: a direct
// call can at worst fail the caller's own transaction.
#[contractimpl(contracttrait)]
impl ComplianceModule for CountryFilter {
    fn on_transfer(
        e: &Env,
        _from: AccountSnapshot,
        to: AccountSnapshot,
        _amount: i128,
        kind: TransferKind,
        token: Address,
    ) {
        match kind {
            TransferKind::Standard | TransferKind::Delegated(_) => {
                check_receiver(e, &token, &to.address)
            }
            TransferKind::Forced | TransferKind::Recovery => {}
        }
    }

    fn on_created(e: &Env, to: AccountSnapshot, _amount: i128, token: Address) {
        check_receiver(e, &token, &to.address);
    }

    fn on_destroyed(_e: &Env, _from: AccountSnapshot, _amount: i128, _token: Address) {}

    fn name(e: &Env) -> String {
        String::from_str(e, "country-filter")
    }

    fn set_compliance_address(e: &Env, token: Address, compliance: Address, operator: Address) {
        shared::require_admin(e, &operator);
        set_compliance_address(e, &token, &compliance);
    }
}

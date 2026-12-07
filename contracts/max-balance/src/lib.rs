//! `max-balance`: caps the balance one identity may hold.
//!
//! This is a deployable contract around the OpenZeppelin `max_balance` module
//! logic (`stellar_tokens::rwa::compliance::modules::max_balance`). Rulebook
//! adds the admin control; the accounting and the cap check are OpenZeppelin's.
//!
//! Register it on the `Transferred`, `Created` and `Destroyed` hooks. A token
//! with no configured cap has a cap of zero, so mints are rejected.

#![no_std]

#[cfg(test)]
mod test;

use rulebook_shared as shared;
use soroban_sdk::{contract, contractimpl, Address, Env, String, Vec};
use stellar_tokens::rwa::compliance::{
    modules::{
        max_balance::{storage as balance_rule, MaxBalance},
        storage::{get_compliance_address, set_compliance_address, set_irs_address},
        ComplianceModule,
    },
    AccountSnapshot, TransferKind,
};

#[contract]
pub struct MaxBalanceModule;

#[contractimpl]
impl MaxBalanceModule {
    pub fn __constructor(e: &Env, admin: Address) {
        shared::init_admin(e, &admin);
    }

    pub fn admin(e: &Env) -> Address {
        shared::admin(e)
    }

    pub fn transfer_admin(e: &Env, new_admin: Address, operator: Address) {
        shared::transfer_admin(e, &new_admin, &operator);
    }
}

#[contractimpl(contracttrait)]
impl ComplianceModule for MaxBalanceModule {
    fn on_transfer(
        e: &Env,
        from: AccountSnapshot,
        to: AccountSnapshot,
        amount: i128,
        kind: TransferKind,
        token: Address,
    ) {
        get_compliance_address(e, &token).require_auth();
        balance_rule::on_transfer(e, &from.address, &to.address, amount, &kind, &token);
    }

    fn on_created(e: &Env, to: AccountSnapshot, amount: i128, token: Address) {
        get_compliance_address(e, &token).require_auth();
        balance_rule::on_created(e, &to.address, amount, &token);
    }

    fn on_destroyed(e: &Env, from: AccountSnapshot, amount: i128, token: Address) {
        get_compliance_address(e, &token).require_auth();
        balance_rule::on_destroyed(e, &from.address, amount, &token);
    }

    fn name(e: &Env) -> String {
        String::from_str(e, "max-balance")
    }

    fn set_compliance_address(e: &Env, token: Address, compliance: Address, operator: Address) {
        shared::require_admin(e, &operator);
        set_compliance_address(e, &token, &compliance);
    }
}

#[contractimpl(contracttrait)]
impl MaxBalance for MaxBalanceModule {
    fn set_identity_registry_storage(e: &Env, token: Address, irs: Address, operator: Address) {
        shared::require_admin(e, &operator);
        set_irs_address(e, &token, &irs);
    }

    fn set_max_balance(e: &Env, token: Address, max: i128, operator: Address) {
        shared::require_admin(e, &operator);
        balance_rule::set_max_balance(e, &token, max);
    }

    fn preset_id_balance(
        e: &Env,
        token: Address,
        identity: Address,
        balance: i128,
        operator: Address,
    ) {
        shared::require_admin(e, &operator);
        balance_rule::preset_id_balance(e, &token, &identity, balance);
    }

    fn batch_preset_id_balances(
        e: &Env,
        token: Address,
        identities: Vec<Address>,
        balances: Vec<i128>,
        operator: Address,
    ) {
        shared::require_admin(e, &operator);
        balance_rule::batch_preset_id_balances(e, &token, &identities, &balances);
    }

    fn mark_preset_completed(e: &Env, token: Address, operator: Address) {
        shared::require_admin(e, &operator);
        balance_rule::mark_preset_completed(e, &token);
    }
}

use soroban_sdk::{contract, contractimpl, panic_with_error, symbol_short, Address, Env, Vec};
use stellar_tokens::rwa::{
    compliance::{
        storage as compliance, AccountSnapshot, Compliance, ComplianceError, ComplianceHook,
        TransferKind,
    },
    utils::token_binder::{self, TokenBinder},
};

/// The OpenZeppelin modular compliance contract with single-admin control.
#[contract]
pub struct TestCompliance;

fn require_admin(e: &Env, operator: &Address) {
    operator.require_auth();
    let admin: Option<Address> = e.storage().instance().get(&symbol_short!("admin"));
    if admin.as_ref() != Some(operator) {
        panic_with_error!(e, ComplianceError::TokenNotBound);
    }
}

#[contractimpl]
impl TestCompliance {
    pub fn __constructor(e: &Env, admin: Address) {
        e.storage().instance().set(&symbol_short!("admin"), &admin);
    }
}

#[contractimpl(contracttrait)]
impl TokenBinder for TestCompliance {
    fn bind_token(e: &Env, token: Address, operator: Address) {
        require_admin(e, &operator);
        token_binder::bind_token(e, &token);
    }

    fn unbind_token(e: &Env, token: Address, operator: Address) {
        require_admin(e, &operator);
        token_binder::unbind_token(e, &token);
    }
}

#[contractimpl(contracttrait)]
impl Compliance for TestCompliance {
    fn add_module_to(e: &Env, hook: ComplianceHook, module: Address, operator: Address) {
        require_admin(e, &operator);
        compliance::add_module_to(e, hook, module);
    }

    fn remove_module_from(e: &Env, hook: ComplianceHook, module: Address, operator: Address) {
        require_admin(e, &operator);
        compliance::remove_module_from(e, hook, module);
    }
}

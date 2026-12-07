use soroban_sdk::{
    contract, contractimpl, panic_with_error, symbol_short, Address, Env, MuxedAddress, String, Vec,
};
use stellar_contract_utils::pausable::{self, Pausable};
use stellar_tokens::{
    fungible::{
        total_supply::{FungibleTotalSupply, TotalSupply},
        Compose, FungibleToken,
    },
    rwa::{RWAError, RWAToken, RWA},
};

/// An OpenZeppelin RWA token with single-admin access control.
#[contract]
pub struct TestToken;

fn require_admin(e: &Env, operator: &Address) {
    operator.require_auth();
    let admin: Option<Address> = e.storage().instance().get(&symbol_short!("admin"));
    if admin.as_ref() != Some(operator) {
        panic_with_error!(e, RWAError::IdentityMismatch);
    }
}

#[contractimpl]
impl TestToken {
    pub fn __constructor(e: &Env, admin: Address, compliance: Address, verifier: Address) {
        e.storage().instance().set(&symbol_short!("admin"), &admin);
        RWA::set_compliance(e, &compliance);
        RWA::set_identity_verifier(e, &verifier);
    }
}

#[contractimpl(contracttrait)]
impl Pausable for TestToken {
    fn pause(e: &Env, caller: Address) {
        require_admin(e, &caller);
        pausable::pause(e);
    }

    fn unpause(e: &Env, caller: Address) {
        require_admin(e, &caller);
        pausable::unpause(e);
    }
}

#[contractimpl(contracttrait)]
impl FungibleToken for TestToken {
    type ContractType = Compose<(RWA, TotalSupply)>;
}

#[contractimpl(contracttrait)]
impl FungibleTotalSupply for TestToken {}

#[contractimpl(contracttrait)]
impl RWAToken for TestToken {
    fn forced_transfer(e: &Env, from: Address, to: Address, amount: i128, operator: Address) {
        require_admin(e, &operator);
        RWA::forced_transfer(e, &from, &to, amount);
    }

    fn batch_forced_transfer(
        e: &Env,
        from_list: Vec<Address>,
        to_list: Vec<Address>,
        amounts: Vec<i128>,
        operator: Address,
    ) {
        require_admin(e, &operator);
        RWA::batch_forced_transfer(e, &from_list, &to_list, &amounts);
    }

    fn mint(e: &Env, to: Address, amount: i128, operator: Address) {
        require_admin(e, &operator);
        RWA::mint(e, &to, amount);
    }

    fn batch_mint(e: &Env, to_list: Vec<Address>, amounts: Vec<i128>, operator: Address) {
        require_admin(e, &operator);
        RWA::batch_mint(e, &to_list, &amounts);
    }

    fn burn(e: &Env, user_address: Address, amount: i128, operator: Address) {
        require_admin(e, &operator);
        RWA::burn(e, &user_address, amount);
    }

    fn batch_burn(e: &Env, user_addresses: Vec<Address>, amounts: Vec<i128>, operator: Address) {
        require_admin(e, &operator);
        RWA::batch_burn(e, &user_addresses, &amounts);
    }

    fn recover_balance(
        e: &Env,
        old_account: Address,
        new_account: Address,
        operator: Address,
    ) -> bool {
        require_admin(e, &operator);
        RWA::recover_balance(e, &old_account, &new_account)
    }

    fn set_address_frozen(e: &Env, user_address: Address, freeze: bool, operator: Address) {
        require_admin(e, &operator);
        RWA::set_address_frozen(e, &user_address, freeze);
    }

    fn batch_set_address_frozen(
        e: &Env,
        user_addresses: Vec<Address>,
        freeze_list: Vec<bool>,
        operator: Address,
    ) {
        require_admin(e, &operator);
        RWA::batch_set_address_frozen(e, &user_addresses, &freeze_list);
    }

    fn freeze_partial_tokens(e: &Env, user_address: Address, amount: i128, operator: Address) {
        require_admin(e, &operator);
        RWA::freeze_partial_tokens(e, &user_address, amount);
    }

    fn batch_freeze_partial_tokens(
        e: &Env,
        user_addresses: Vec<Address>,
        amounts: Vec<i128>,
        operator: Address,
    ) {
        require_admin(e, &operator);
        RWA::batch_freeze_partial_tokens(e, &user_addresses, &amounts);
    }

    fn unfreeze_partial_tokens(e: &Env, user_address: Address, amount: i128, operator: Address) {
        require_admin(e, &operator);
        RWA::unfreeze_partial_tokens(e, &user_address, amount);
    }

    fn batch_unfreeze_partial_tokens(
        e: &Env,
        user_addresses: Vec<Address>,
        amounts: Vec<i128>,
        operator: Address,
    ) {
        require_admin(e, &operator);
        RWA::batch_unfreeze_partial_tokens(e, &user_addresses, &amounts);
    }

    fn set_compliance(e: &Env, compliance: Address, operator: Address) {
        require_admin(e, &operator);
        RWA::set_compliance(e, &compliance);
    }

    fn set_identity_verifier(e: &Env, identity_verifier: Address, operator: Address) {
        require_admin(e, &operator);
        RWA::set_identity_verifier(e, &identity_verifier);
    }
}

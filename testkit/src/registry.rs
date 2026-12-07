use soroban_sdk::{
    contract, contractimpl, panic_with_error, symbol_short, Address, Env, FromVal, Val, Vec,
};
use stellar_tokens::rwa::{
    identity_registry_storage::{
        self as identity, CountryData, CountryDataManager, IRSError, IdentityRegistryStorage,
        IdentityType,
    },
    utils::token_binder::{self, TokenBinder},
};

/// The OpenZeppelin identity registry storage with single-admin control.
#[contract]
pub struct TestRegistry;

fn require_admin(e: &Env, operator: &Address) {
    operator.require_auth();
    let admin: Option<Address> = e.storage().instance().get(&symbol_short!("admin"));
    if admin.as_ref() != Some(operator) {
        panic_with_error!(e, IRSError::IdentityNotFound);
    }
}

fn decode(e: &Env, list: &Vec<Val>) -> Vec<CountryData> {
    Vec::from_iter(e, list.iter().map(|entry| CountryData::from_val(e, &entry)))
}

fn add(e: &Env, account: &Address, id: &Address, countries: &Vec<Val>) {
    identity::add_identity(
        e,
        account,
        id,
        IdentityType::Individual,
        &decode(e, countries),
    );
}

#[contractimpl]
impl TestRegistry {
    pub fn __constructor(e: &Env, admin: Address) {
        e.storage().instance().set(&symbol_short!("admin"), &admin);
    }
}

#[contractimpl(contracttrait)]
impl TokenBinder for TestRegistry {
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
impl IdentityRegistryStorage for TestRegistry {
    fn add_identity(
        e: &Env,
        account: Address,
        identity: Address,
        country_data_list: Vec<Val>,
        operator: Address,
    ) {
        require_admin(e, &operator);
        add(e, &account, &identity, &country_data_list);
    }

    fn batch_add_identity(
        e: &Env,
        accounts: Vec<Address>,
        identities: Vec<Address>,
        country_data_lists: Vec<Vec<Val>>,
        operator: Address,
    ) {
        require_admin(e, &operator);
        for ((account, id), countries) in accounts
            .iter()
            .zip(identities.iter())
            .zip(country_data_lists.iter())
        {
            add(e, &account, &id, &countries);
        }
    }

    fn remove_identity(e: &Env, account: Address, operator: Address) {
        require_admin(e, &operator);
        identity::remove_identity(e, &account);
    }

    fn recover_identity(e: &Env, old_account: Address, new_account: Address, operator: Address) {
        require_admin(e, &operator);
        identity::recover_identity(e, &old_account, &new_account);
    }
}

#[contractimpl(contracttrait)]
impl CountryDataManager for TestRegistry {
    fn add_country_data_entries(
        e: &Env,
        account: Address,
        country_data_list: Vec<Val>,
        operator: Address,
    ) {
        require_admin(e, &operator);
        identity::add_country_data_entries(e, &account, &decode(e, &country_data_list));
    }

    fn modify_country_data(
        e: &Env,
        account: Address,
        index: u32,
        country_data: Val,
        operator: Address,
    ) {
        require_admin(e, &operator);
        let data = CountryData::from_val(e, &country_data);
        identity::modify_country_data(e, &account, index, &data);
    }

    fn delete_country_data(e: &Env, account: Address, index: u32, operator: Address) {
        require_admin(e, &operator);
        identity::delete_country_data(e, &account, index);
    }
}

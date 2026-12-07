use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env};
use stellar_tokens::rwa::identity_registry_storage::IdentityRegistryStorageClient;

/// A stand-in identity verifier: a wallet passes when it is registered in the
/// identity registry. Claims are not checked.
#[contract]
pub struct TestVerifier;

fn registry(e: &Env) -> IdentityRegistryStorageClient<'_> {
    let address: Address = e
        .storage()
        .instance()
        .get(&symbol_short!("registry"))
        .unwrap();
    IdentityRegistryStorageClient::new(e, &address)
}

#[contractimpl]
impl TestVerifier {
    pub fn __constructor(e: &Env, registry_address: Address) {
        e.storage()
            .instance()
            .set(&symbol_short!("registry"), &registry_address);
    }

    pub fn verify_identity(e: &Env, account: Address) {
        registry(e).stored_identity(&account);
    }

    pub fn recovery_target(e: &Env, old_account: Address) -> Option<Address> {
        registry(e).get_recovered_to(&old_account)
    }
}

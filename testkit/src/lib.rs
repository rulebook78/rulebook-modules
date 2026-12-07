//! A SEP-57 token stack for tests: RWA token, modular compliance contract and
//! identity registry storage, all built from the OpenZeppelin Stellar
//! Contracts library, plus a stand-in identity verifier.
//!
//! The verifier only checks that a wallet is registered. It does **not** verify
//! claims. None of these contracts is meant to be deployed.

#![no_std]

mod compliance;
mod registry;
mod token;
mod verifier;

pub use compliance::{TestCompliance, TestComplianceClient};
pub use registry::{TestRegistry, TestRegistryClient};
pub use token::{TestToken, TestTokenClient};
pub use verifier::{TestVerifier, TestVerifierClient};

use soroban_sdk::{
    testutils::{Address as _, EnvTestConfig, Ledger as _},
    vec,
    xdr::ScErrorType,
    Address, Env, Error, IntoVal, InvokeError, MuxedAddress, Val,
};
use stellar_tokens::rwa::{
    compliance::ComplianceHook,
    identity_registry_storage::{CountryData, CountryRelation, IndividualCountryRelation},
};

/// A deployed token stack with one admin.
pub struct Stack {
    pub env: Env,
    pub admin: Address,
    pub token: Address,
    pub compliance: Address,
    pub registry: Address,
    pub verifier: Address,
}

impl Stack {
    /// Deploys the stack with all authorizations mocked.
    pub fn new() -> Self {
        Self::with_env(Env::default())
    }

    /// Deploys a stack that leaves scenario snapshots out of the working directory.
    pub fn for_simulation() -> Self {
        Self::with_env(Env::new_with_config(EnvTestConfig {
            capture_snapshot_at_drop: false,
        }))
    }

    fn with_env(env: Env) -> Self {
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let registry = env.register(TestRegistry, (admin.clone(),));
        let verifier = env.register(TestVerifier, (registry.clone(),));
        let compliance = env.register(TestCompliance, (admin.clone(),));
        let token = env.register(
            TestToken,
            (admin.clone(), compliance.clone(), verifier.clone()),
        );
        TestComplianceClient::new(&env, &compliance).bind_token(&token, &admin);
        Self {
            env,
            admin,
            token,
            compliance,
            registry,
            verifier,
        }
    }

    pub fn token(&self) -> TestTokenClient<'_> {
        TestTokenClient::new(&self.env, &self.token)
    }

    pub fn compliance(&self) -> TestComplianceClient<'_> {
        TestComplianceClient::new(&self.env, &self.compliance)
    }

    pub fn registry(&self) -> TestRegistryClient<'_> {
        TestRegistryClient::new(&self.env, &self.registry)
    }

    /// Registers `module` on the given compliance hooks.
    pub fn add_module(&self, module: &Address, hooks: &[ComplianceHook]) {
        for hook in hooks {
            self.compliance().add_module_to(hook, module, &self.admin);
        }
    }

    /// Registers `module` on all three hooks.
    pub fn add_module_to_all_hooks(&self, module: &Address) {
        self.add_module(
            module,
            &[
                ComplianceHook::Transferred,
                ComplianceHook::Created,
                ComplianceHook::Destroyed,
            ],
        );
    }

    /// Registers a new identity with one wallet resident in `country`
    /// (ISO 3166-1 numeric). Returns the wallet.
    pub fn investor(&self, country: u32) -> Address {
        let identity = Address::generate(&self.env);
        self.wallet_of(&identity, country)
    }

    /// Registers a new wallet for `identity`. Returns the wallet.
    pub fn wallet_of(&self, identity: &Address, country: u32) -> Address {
        let wallet = Address::generate(&self.env);
        let data: Val = CountryData {
            country: CountryRelation::Individual(IndividualCountryRelation::Residence(country)),
            metadata: None,
        }
        .into_val(&self.env);
        self.registry()
            .add_identity(&wallet, identity, &vec![&self.env, data], &self.admin);
        wallet
    }
}

impl Stack {
    /// Mints as the admin. `Err` carries the contract error code.
    pub fn mint(&self, to: &Address, amount: i128) -> Result<(), u32> {
        outcome(self.token().try_mint(to, &amount, &self.admin))
    }

    /// A standard transfer signed by `from`.
    pub fn transfer(&self, from: &Address, to: &Address, amount: i128) -> Result<(), u32> {
        let to = MuxedAddress::from(to.clone());
        outcome(self.token().try_transfer(from, &to, &amount))
    }

    /// Burns as the admin.
    pub fn burn(&self, from: &Address, amount: i128) -> Result<(), u32> {
        outcome(self.token().try_burn(from, &amount, &self.admin))
    }

    /// An agent's forced transfer.
    pub fn forced_transfer(&self, from: &Address, to: &Address, amount: i128) -> Result<(), u32> {
        outcome(
            self.token()
                .try_forced_transfer(from, to, &amount, &self.admin),
        )
    }

    /// Moves the identity of `old` to a new wallet, then recovers the balance.
    /// Returns the new wallet.
    pub fn recover(&self, old: &Address) -> Address {
        let new = Address::generate(&self.env);
        self.registry().recover_identity(old, &new, &self.admin);
        self.token().recover_balance(old, &new, &self.admin);
        new
    }

    pub fn balance(&self, of: &Address) -> i128 {
        self.token().balance(of)
    }

    /// Moves ledger time forward.
    pub fn advance(&self, seconds: u64) {
        self.env.ledger().with_mut(|l| l.timestamp += seconds);
    }
}

/// Turns a `try_` client result into `Ok` or the contract error code.
///
/// Panics on any failure that is not a contract error, so a broken test setup is
/// never mistaken for a rule rejecting an operation.
pub fn outcome<T, C>(result: Result<Result<T, C>, Result<Error, InvokeError>>) -> Result<(), u32> {
    match result {
        Ok(Ok(_)) => Ok(()),
        Err(Ok(error)) if error.is_type(ScErrorType::Contract) => Err(error.get_code()),
        Err(Ok(error)) => panic!("invocation failed with a host error: {error:?}"),
        _ => panic!("invocation failed without an error value"),
    }
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

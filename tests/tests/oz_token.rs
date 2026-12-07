//! All four modules, as compiled Wasm, bound together to an OpenZeppelin
//! SEP-57 token.
//!
//! Build the Wasm first: `stellar contract build`.

use std::path::PathBuf;

use rulebook_country_filter::{CountryFilterClient, Mode};
use rulebook_lockup::{LockupClient, Rule};
use rulebook_max_balance::MaxBalanceModuleClient;
use rulebook_max_holders::MaxHoldersClient;
use rulebook_testkit::Stack;
use soroban_sdk::{vec, Address};
use stellar_tokens::rwa::compliance::ComplianceHook;

const DAY: u64 = 86_400;
const US: u32 = 840;
const DE: u32 = 276;
const FR: u32 = 250;

fn wasm(name: &str) -> Vec<u8> {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target"),
        PathBuf::from,
    );
    let path = target.join(format!("wasm32v1-none/release/{name}.wasm"));
    std::fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read {}: {error}. Run `stellar contract build` first.",
            path.display()
        )
    })
}

struct Modules {
    max_holders: Address,
    max_balance: Address,
    lockup: Address,
    country_filter: Address,
}

/// A fund that admits German and French investors, at most two of them, at most
/// 1000 units each, with a 30 day lockup.
fn fund() -> (Stack, Modules) {
    let s = Stack::new();
    let deploy = |name: &str| s.env.register(wasm(name).as_slice(), (s.admin.clone(),));
    let modules = Modules {
        max_holders: deploy("rulebook_max_holders"),
        max_balance: deploy("rulebook_max_balance"),
        lockup: deploy("rulebook_lockup"),
        country_filter: deploy("rulebook_country_filter"),
    };

    let holders = MaxHoldersClient::new(&s.env, &modules.max_holders);
    holders.set_compliance_address(&s.token, &s.compliance, &s.admin);
    holders.set_identity_registry_storage(&s.token, &s.registry, &s.admin);
    holders.set_max_holders(&s.token, &2, &s.admin);

    let balance = MaxBalanceModuleClient::new(&s.env, &modules.max_balance);
    balance.set_compliance_address(&s.token, &s.compliance, &s.admin);
    balance.set_identity_registry_storage(&s.token, &s.registry, &s.admin);
    balance.set_max_balance(&s.token, &1_000, &s.admin);

    let lockup = LockupClient::new(&s.env, &modules.lockup);
    lockup.set_compliance_address(&s.token, &s.compliance, &s.admin);
    let rule = Rule {
        duration_secs: 30 * DAY,
        release_at: 0,
        lock_received: false,
    };
    lockup.set_rule(&s.token, &rule, &s.admin);

    let country = CountryFilterClient::new(&s.env, &modules.country_filter);
    country.set_compliance_address(&s.token, &s.compliance, &s.admin);
    country.set_identity_registry_storage(&s.token, &s.registry, &s.admin);
    country.set_mode(&s.token, &Mode::Allow, &s.admin);
    country.add_countries(&s.token, &vec![&s.env, DE, FR], &s.admin);

    s.add_module_to_all_hooks(&modules.max_holders);
    s.add_module_to_all_hooks(&modules.max_balance);
    s.add_module_to_all_hooks(&modules.lockup);
    s.add_module(
        &modules.country_filter,
        &[ComplianceHook::Transferred, ComplianceHook::Created],
    );
    (s, modules)
}

#[test]
fn each_rule_rejects_with_its_own_code() {
    let (s, modules) = fund();
    let (anna, ben, chloe, dan) = (
        s.investor(DE),
        s.investor(FR),
        s.investor(DE),
        s.investor(US),
    );

    assert_eq!(s.mint(&dan, 1), Err(386), "country");
    assert_eq!(s.mint(&anna, 1_001), Err(393), "max balance");
    s.mint(&anna, 800).unwrap();
    s.mint(&ben, 100).unwrap();
    assert_eq!(s.mint(&chloe, 1), Err(910), "max holders");
    assert_eq!(s.transfer(&anna, &ben, 1), Err(920), "lockup");

    s.advance(31 * DAY);
    assert_eq!(s.transfer(&anna, &chloe, 1), Err(910), "max holders");
    s.transfer(&anna, &ben, 800).unwrap();
    // Anna sold out, so Chloe can take the free slot.
    s.transfer(&ben, &chloe, 100).unwrap();

    let holders = MaxHoldersClient::new(&s.env, &modules.max_holders);
    assert_eq!(holders.holder_count(&s.token), 2);
    assert_eq!(s.balance(&ben), 800);
    assert_eq!(s.balance(&chloe), 100);
}

/// Every transfer pays for every module, so keep an eye on the total. Run with
/// `--nocapture` to see the numbers.
#[test]
fn transfer_with_four_modules_stays_within_budget() {
    let (s, _) = fund();
    let (anna, ben) = (s.investor(DE), s.investor(FR));
    s.mint(&anna, 500).unwrap();
    s.advance(31 * DAY);
    s.transfer(&anna, &ben, 10).unwrap();

    let resources = s.env.cost_estimate().resources();
    println!("transfer with four modules: {resources:#?}");
    // The token, compliance, registry and verifier run natively here, so their
    // VM cost is missing. This guards against regressions in the modules and is
    // not a fee estimate.
    assert!(
        resources.instructions < 60_000_000,
        "instructions: {}",
        resources.instructions
    );
}

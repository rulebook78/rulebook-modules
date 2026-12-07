use rulebook_testkit::Stack;
use soroban_sdk::{testutils::Address as _, Address};

use crate::{MaxBalanceModule, MaxBalanceModuleClient};

const EXCEEDED: u32 = 393;
const US: u32 = 840;

fn setup(max: i128) -> Stack {
    let s = Stack::new();
    let id = s.env.register(MaxBalanceModule, (s.admin.clone(),));
    let m = MaxBalanceModuleClient::new(&s.env, &id);
    m.set_compliance_address(&s.token, &s.compliance, &s.admin);
    m.set_identity_registry_storage(&s.token, &s.registry, &s.admin);
    m.set_max_balance(&s.token, &max, &s.admin);
    s.add_module_to_all_hooks(&id);
    s
}

#[test]
fn caps_mints_and_transfers() {
    let s = setup(100);
    let (a, b) = (s.investor(US), s.investor(US));
    s.mint(&a, 100).unwrap();
    assert_eq!(s.mint(&a, 1), Err(EXCEEDED));
    s.mint(&b, 60).unwrap();
    assert_eq!(s.transfer(&a, &b, 41), Err(EXCEEDED));
    s.transfer(&a, &b, 40).unwrap();
    assert_eq!(s.balance(&b), 100);
}

#[test]
fn cap_applies_across_the_wallets_of_one_identity() {
    let s = setup(100);
    let identity = Address::generate(&s.env);
    let first = s.wallet_of(&identity, US);
    let second = s.wallet_of(&identity, US);
    s.mint(&first, 70).unwrap();
    assert_eq!(s.mint(&second, 31), Err(EXCEEDED));
    s.mint(&second, 30).unwrap();
}

#[test]
fn burns_free_capacity() {
    let s = setup(100);
    let a = s.investor(US);
    s.mint(&a, 100).unwrap();
    s.burn(&a, 25).unwrap();
    s.mint(&a, 25).unwrap();
}

#[test]
fn forced_transfers_are_exempt() {
    let s = setup(100);
    let (a, b) = (s.investor(US), s.investor(US));
    s.mint(&a, 100).unwrap();
    s.mint(&b, 100).unwrap();
    s.forced_transfer(&a, &b, 50).unwrap();
    assert_eq!(s.balance(&b), 150);
}

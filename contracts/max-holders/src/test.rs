use rulebook_testkit::{outcome, Stack};
use soroban_sdk::{testutils::Address as _, Address};
use stellar_tokens::rwa::compliance::{AccountSnapshot, TransferKind};

use crate::{MaxHolders, MaxHoldersClient};

const EXCEEDED: u32 = 910;
const US: u32 = 840;

/// A token with the module bound on all hooks and a cap of `max`.
fn setup(max: Option<u32>) -> (Stack, Address) {
    let s = Stack::new();
    let id = s.env.register(MaxHolders, (s.admin.clone(),));
    let m = MaxHoldersClient::new(&s.env, &id);
    m.set_compliance_address(&s.token, &s.compliance, &s.admin);
    m.set_identity_registry_storage(&s.token, &s.registry, &s.admin);
    if let Some(max) = max {
        m.set_max_holders(&s.token, &max, &s.admin);
    }
    s.add_module_to_all_hooks(&id);
    (s, id)
}

#[test]
fn rejects_the_holder_above_the_cap() {
    let (s, id) = setup(Some(2));
    let (a, b, c) = (s.investor(US), s.investor(US), s.investor(US));
    s.mint(&a, 100).unwrap();
    s.mint(&b, 100).unwrap();

    assert_eq!(s.mint(&c, 1), Err(EXCEEDED));
    assert_eq!(s.transfer(&a, &c, 1), Err(EXCEEDED));
    // A rejected operation leaves balances and books untouched.
    assert_eq!(s.balance(&c), 0);
    assert_eq!(MaxHoldersClient::new(&s.env, &id).holder_count(&s.token), 2);

    // Selling the whole position swaps one holder for another.
    s.transfer(&a, &c, 100).unwrap();
}

#[test]
fn counts_identities_not_wallets() {
    let (s, id) = setup(Some(1));
    let identity = Address::generate(&s.env);
    let first = s.wallet_of(&identity, US);
    let second = s.wallet_of(&identity, US);
    s.mint(&first, 10).unwrap();
    s.mint(&second, 10).unwrap();
    s.transfer(&first, &second, 10).unwrap();

    let m = MaxHoldersClient::new(&s.env, &id);
    assert_eq!(m.holder_count(&s.token), 1);
    assert_eq!(m.identity_balance(&s.token, &identity), 20);
}

#[test]
fn burning_a_position_frees_a_slot() {
    let (s, _) = setup(Some(1));
    let (a, b) = (s.investor(US), s.investor(US));
    s.mint(&a, 10).unwrap();
    assert_eq!(s.mint(&b, 1), Err(EXCEEDED));
    s.burn(&a, 10).unwrap();
    s.mint(&b, 1).unwrap();
}

#[test]
fn forced_transfers_are_exempt_but_counted() {
    let (s, id) = setup(Some(1));
    let (a, b) = (s.investor(US), s.investor(US));
    s.mint(&a, 10).unwrap();
    s.forced_transfer(&a, &b, 4).unwrap();
    assert_eq!(MaxHoldersClient::new(&s.env, &id).holder_count(&s.token), 2);
}

#[test]
fn recovery_keeps_the_count() {
    let (s, id) = setup(Some(1));
    let a = s.investor(US);
    s.mint(&a, 10).unwrap();
    let new = s.recover(&a);
    assert_eq!(s.balance(&new), 10);
    assert_eq!(MaxHoldersClient::new(&s.env, &id).holder_count(&s.token), 1);
}

#[test]
fn fails_closed_without_a_cap() {
    let (s, _) = setup(None);
    let a = s.investor(US);
    assert_eq!(s.mint(&a, 1), Err(901));
}

#[test]
fn presets_existing_holders_until_completed() {
    let (s, id) = setup(Some(1));
    let m = MaxHoldersClient::new(&s.env, &id);
    let identity = Address::generate(&s.env);
    m.preset_holder(&s.token, &identity, &50, &s.admin);
    assert_eq!(m.holder_count(&s.token), 1);
    assert_eq!(s.mint(&s.investor(US), 1), Err(EXCEEDED));

    m.mark_preset_completed(&s.token, &s.admin);
    let late = m.try_preset_holder(&s.token, &identity, &1, &s.admin);
    assert_eq!(outcome(late), Err(903));
}

#[test]
fn only_the_admin_configures() {
    let (s, id) = setup(Some(1));
    let stranger = Address::generate(&s.env);
    let result = MaxHoldersClient::new(&s.env, &id).try_set_max_holders(&s.token, &9, &stranger);
    assert_eq!(outcome(result), Err(900));
}

#[test]
fn hooks_require_the_bound_compliance_contract() {
    let (s, id) = setup(Some(5));
    let a = s.investor(US);
    let snapshot = AccountSnapshot {
        address: a,
        balance: 0,
        frozen: 0,
    };
    // Drop the mocked authorizations: a direct caller cannot forge the books.
    s.env.set_auths(&[]);
    let m = MaxHoldersClient::new(&s.env, &id);
    assert!(m.try_on_created(&snapshot, &1, &s.token).is_err());
    assert!(m
        .try_on_transfer(&snapshot, &snapshot, &1, &TransferKind::Standard, &s.token)
        .is_err());
    assert_eq!(m.holder_count(&s.token), 0);
}

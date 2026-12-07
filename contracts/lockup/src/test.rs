use rulebook_testkit::{outcome, Stack};
use soroban_sdk::{symbol_short, Address};

use crate::{Lockup, LockupClient, Rule, MAX_LOTS};

const LOCKED: u32 = 920;
const DAY: u64 = 86_400;
const US: u32 = 840;

fn rule(days: u64, release_at: u64, lock_received: bool) -> Rule {
    Rule {
        duration_secs: days * DAY,
        release_at,
        lock_received,
    }
}

fn setup(rule: &Rule) -> (Stack, Address) {
    let s = Stack::new();
    let id = s.env.register(Lockup, (s.admin.clone(),));
    let m = LockupClient::new(&s.env, &id);
    m.set_compliance_address(&s.token, &s.compliance, &s.admin);
    m.set_rule(&s.token, rule, &s.admin);
    s.add_module_to_all_hooks(&id);
    (s, id)
}

#[test]
fn minted_tokens_unlock_after_the_period() {
    let (s, id) = setup(&rule(30, 0, false));
    let (a, b) = (s.investor(US), s.investor(US));
    s.mint(&a, 100).unwrap();
    assert_eq!(s.transfer(&a, &b, 1), Err(LOCKED));

    s.advance(30 * DAY - 1);
    assert_eq!(s.transfer(&a, &b, 1), Err(LOCKED));
    s.advance(1);
    s.transfer(&a, &b, 100).unwrap();
    assert_eq!(
        LockupClient::new(&s.env, &id).locked_amount(&s.token, &a),
        0
    );
}

#[test]
fn only_the_locked_part_is_held_back() {
    let (s, _) = setup(&rule(30, 0, false));
    let (a, b) = (s.investor(US), s.investor(US));
    s.mint(&a, 100).unwrap();
    s.advance(30 * DAY);
    s.mint(&a, 50).unwrap();
    assert_eq!(s.transfer(&a, &b, 101), Err(LOCKED));
    s.transfer(&a, &b, 100).unwrap();
    // Without `lock_received` the receiver can move the tokens at once.
    s.transfer(&b, &a, 100).unwrap();
}

#[test]
fn received_tokens_can_be_locked_too() {
    let (s, _) = setup(&rule(30, 0, true));
    let (a, b) = (s.investor(US), s.investor(US));
    s.mint(&a, 100).unwrap();
    s.advance(30 * DAY);
    s.transfer(&a, &b, 40).unwrap();
    assert_eq!(s.transfer(&b, &a, 1), Err(LOCKED));
}

#[test]
fn release_date_overrides_a_shorter_duration() {
    let (s, _) = setup(&rule(0, 100 * DAY, false));
    let (a, b) = (s.investor(US), s.investor(US));
    s.mint(&a, 10).unwrap();
    s.advance(99 * DAY);
    assert_eq!(s.transfer(&a, &b, 1), Err(LOCKED));
    s.advance(DAY);
    s.transfer(&a, &b, 10).unwrap();
}

#[test]
fn investor_class_sets_its_own_period() {
    let (s, id) = setup(&rule(365, 0, false));
    let m = LockupClient::new(&s.env, &id);
    let (a, b) = (s.investor(US), s.investor(US));
    m.set_class_duration(&s.token, &symbol_short!("qib"), &(40 * DAY), &s.admin);
    m.set_wallet_class(&s.token, &a, &Some(symbol_short!("qib")), &s.admin);
    s.mint(&a, 10).unwrap();
    s.mint(&b, 10).unwrap();
    s.advance(40 * DAY);
    s.transfer(&a, &b, 10).unwrap();
    assert_eq!(s.transfer(&b, &a, 11), Err(LOCKED));
}

#[test]
fn locked_tokens_cannot_be_burned() {
    let (s, _) = setup(&rule(30, 0, false));
    let a = s.investor(US);
    s.mint(&a, 10).unwrap();
    assert_eq!(s.burn(&a, 1), Err(LOCKED));
    s.advance(30 * DAY);
    s.burn(&a, 10).unwrap();
}

#[test]
fn forced_transfers_consume_locks() {
    let (s, id) = setup(&rule(30, 0, false));
    let (a, b) = (s.investor(US), s.investor(US));
    s.mint(&a, 100).unwrap();
    s.forced_transfer(&a, &b, 60).unwrap();
    let m = LockupClient::new(&s.env, &id);
    assert_eq!(m.locked_amount(&s.token, &a), 40);
    assert_eq!(m.locked_amount(&s.token, &b), 0);
}

#[test]
fn recovery_moves_locks_and_class() {
    let (s, id) = setup(&rule(30, 0, false));
    let m = LockupClient::new(&s.env, &id);
    let (a, b) = (s.investor(US), s.investor(US));
    m.set_wallet_class(&s.token, &a, &Some(symbol_short!("qib")), &s.admin);
    s.mint(&a, 100).unwrap();
    let new = s.recover(&a);

    assert_eq!(m.locked_amount(&s.token, &new), 100);
    assert_eq!(m.locked_amount(&s.token, &a), 0);
    assert_eq!(m.wallet_class(&s.token, &new), Some(symbol_short!("qib")));
    assert_eq!(s.transfer(&new, &b, 1), Err(LOCKED));
}

#[test]
fn preset_locks_and_lot_bound() {
    let (s, id) = setup(&rule(30, 0, false));
    let m = LockupClient::new(&s.env, &id);
    let a = s.investor(US);
    for lot in 1..=u64::from(MAX_LOTS) {
        m.preset_lock(&s.token, &a, &1, &(lot * DAY), &s.admin);
    }
    // Same unlock time merges; a new one is over the bound.
    m.preset_lock(&s.token, &a, &1, &DAY, &s.admin);
    let extra = m.try_preset_lock(&s.token, &a, &1, &(1_000 * DAY), &s.admin);
    assert_eq!(outcome(extra), Err(921));
    assert_eq!(m.lots(&s.token, &a).len(), MAX_LOTS);

    m.mark_preset_completed(&s.token, &s.admin);
    let late = m.try_preset_lock(&s.token, &a, &1, &DAY, &s.admin);
    assert_eq!(outcome(late), Err(903));
}

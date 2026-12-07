use rulebook_testkit::{outcome, Stack};
use soroban_sdk::{vec, Address};

use crate::{CountryFilter, CountryFilterClient, Mode};

const NOT_ALLOWED: u32 = 386;
const RESTRICTED: u32 = 387;
const US: u32 = 840;
const DE: u32 = 276;
const FR: u32 = 250;

fn setup(mode: Option<Mode>, countries: &[u32]) -> (Stack, Address) {
    let s = Stack::new();
    let id = s.env.register(CountryFilter, (s.admin.clone(),));
    let m = CountryFilterClient::new(&s.env, &id);
    m.set_compliance_address(&s.token, &s.compliance, &s.admin);
    m.set_identity_registry_storage(&s.token, &s.registry, &s.admin);
    if let Some(mode) = mode {
        m.set_mode(&s.token, &mode, &s.admin);
        for country in countries {
            m.add_countries(&s.token, &vec![&s.env, *country], &s.admin);
        }
    }
    s.add_module_to_all_hooks(&id);
    (s, id)
}

#[test]
fn allow_mode_admits_only_listed_countries() {
    let (s, _) = setup(Some(Mode::Allow), &[DE, FR]);
    let (de, fr, us) = (s.investor(DE), s.investor(FR), s.investor(US));
    s.mint(&de, 10).unwrap();
    s.transfer(&de, &fr, 5).unwrap();
    assert_eq!(s.mint(&us, 1), Err(NOT_ALLOWED));
    assert_eq!(s.transfer(&de, &us, 1), Err(NOT_ALLOWED));
}

#[test]
fn block_mode_rejects_listed_countries() {
    let (s, id) = setup(Some(Mode::Block), &[US]);
    let (de, us) = (s.investor(DE), s.investor(US));
    s.mint(&de, 10).unwrap();
    assert_eq!(s.transfer(&de, &us, 1), Err(RESTRICTED));

    CountryFilterClient::new(&s.env, &id).remove_countries(&s.token, &vec![&s.env, US], &s.admin);
    s.transfer(&de, &us, 1).unwrap();
}

#[test]
fn forced_transfers_are_exempt() {
    let (s, _) = setup(Some(Mode::Block), &[US]);
    let (de, us) = (s.investor(DE), s.investor(US));
    s.mint(&de, 10).unwrap();
    s.forced_transfer(&de, &us, 10).unwrap();
    assert_eq!(s.balance(&us), 10);
}

#[test]
fn fails_closed_without_a_mode() {
    let (s, id) = setup(None, &[]);
    assert_eq!(s.mint(&s.investor(DE), 1), Err(901));
    let result = CountryFilterClient::new(&s.env, &id).try_add_countries(
        &s.token,
        &vec![&s.env, DE],
        &s.admin,
    );
    assert_eq!(outcome(result), Err(901));
}

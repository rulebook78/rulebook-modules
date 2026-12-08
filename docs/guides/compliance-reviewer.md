# Guide for compliance reviewers

You review a token's rule set (as counsel, a transfer agent or an internal compliance team) and want to
see what the rules do before the token goes live. You do not need to read Rust.

## What the simulator answers

"Given these rules and these investors, which of these operations go through, and which rule blocks each
of the others?" It runs the **same compiled contracts** that the issuer deploys, in a local Soroban
environment with an OpenZeppelin SEP-57 token, and checks every step against your expectation.

It does not answer whether the rules are the right ones for an offering. That stays your judgement.

## 1. Install

You need Rust 1.91 or newer and the Stellar CLI 27.1.0. Clone both repositories next to each other:

```bash
git clone https://github.com/rulebook78/rulebook-modules
git clone https://github.com/rulebook78/rulebook-simulator
rustup target add wasm32v1-none
cd rulebook-modules
stellar contract build --locked
cargo build --locked -p rulebook-host
cd ../rulebook-simulator
```

## 2. Write a scenario

A scenario is a YAML file. This one describes a fund open to German (276) and French (250) investors, at
most two of them, at most 1,000 units each, with a 30-day lockup:

```yaml
name: Fund with a holder cap and lockup
token:
  modules:
    - max-holders: { max: 2 }
    - max-balance: { max: 1000 }
    - lockup: { days: 30 }
    - country-filter: { mode: allow, countries: [250, 276] }
investors:
  anna: { country: 276 }
  ben: { country: 250 }
  chloe: { country: 276 }
  dan: { country: 840 }
steps:
  - mint: { to: dan, amount: 1 }
    expect: { blocked_by: country-filter }
  - mint: { to: anna, amount: 1001 }
    expect: { blocked_by: max-balance }
  - mint: { to: anna, amount: 800 }
    expect: ok
  - mint: { to: ben, amount: 100 }
    expect: ok
  - mint: { to: chloe, amount: 1 }
    expect: { blocked_by: max-holders }
  - transfer: { from: anna, to: ben, amount: 1 }
    expect: { blocked_by: lockup }
  - advance: { days: 30 }
    expect: ok
  - transfer: { from: anna, to: ben, amount: 800 }
    expect: ok
  - transfer: { from: ben, to: chloe, amount: 100 }
    expect: ok
  - burn: { from: chloe, amount: 1 }
    expect: ok
```

All fields are listed in [Scenario format](../reference/simulator-host.md).

## 3. Run it

```bash
cargo run --locked -- simulate scenarios/fund.yaml \
  --host ../rulebook-modules/target/debug/rulebook-host \
  --wasm-dir ../rulebook-modules/target/wasm32v1-none/release
```

(On Windows the host is `rulebook-host.exe`.) The report for the scenario above:

| Step | Operation | Expected | Observed | Error code | Match |
| --- | --- | --- | --- | --- | --- |
| 1 | mint 1 to dan | country-filter | country-filter | 386 | yes |
| 2 | mint 1001 to anna | max-balance | max-balance | 393 | yes |
| 3 | mint 800 to anna | ok | ok | — | yes |
| 4 | mint 100 to ben | ok | ok | — | yes |
| 5 | mint 1 to chloe | max-holders | max-holders | 910 | yes |
| 6 | transfer 1 from anna to ben | lockup | lockup | 920 | yes |
| 7 | advance 30 day(s) | ok | ok | — | yes |
| 8 | transfer 800 from anna to ben | ok | ok | — | yes |
| 9 | transfer 100 from ben to chloe | ok | ok | — | yes |
| 10 | burn 1 from chloe | ok | ok | — | yes |

Final balances: anna 0, ben 800, chloe 99, dan 0.

Reading it:

- Step 5: chloe would be the third holder with a cap of two.
- Step 6: anna's 800 units are still in their 30-day lock.
- Step 9: chloe can now come in, because anna sold everything in step 8 and freed her slot.

The command exits with `0` when every step matched, `1` when any step differed, and `2` when the scenario
could not run. Add `--format json` for a machine-readable report.

## 4. Use it as evidence

- Keep the scenario file, the report, and the commit of `rulebook-modules` that produced the Wasm together.
- Check that the deployed configuration matches the scenario: the read calls `max_holders`,
  `get_max_balance`, `rule` and `mode` / `is_listed` return the live values. See
  [Contract interface](../reference/contracts.md).
- Remember the limits: authorizations are mocked, investors are synthetic, and the identity verifier in
  the test stack does not check claims.

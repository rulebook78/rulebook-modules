# Wave issues: rulebook-modules

Planned issues for the Stellar Wave. `scripts/create-issues.sh` turns every `## ` section below into one
GitHub issue: the heading becomes the title, the `Complexity:` and `Type:` lines become the labels
`complexity:<value>` and `type:<value>`, and the rest becomes the body.

Complexity maps to Wave points: `trivial` 100, `medium` 150, `high` 200. Unless an issue says otherwise,
run the full check before opening a pull request:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
stellar contract build
cargo test --workspace
```

Write `Closes #<issue>` in the pull request so the points are tracked.

## feat(reg-s-flowback): block US receivers during the distribution compliance period

Complexity: high
Type: feature

### Summary

Offshore (Regulation S) offerings restrict transfers to US persons during a distribution compliance period.
`country-filter` can block a country, but the block never ends. Add a module whose block expires.

### Context

- New crate `contracts/reg-s-flowback`, following `contracts/country-filter/src/lib.rs`.
- Country data comes from the token's identity registry: reuse `country_restrict::storage::can_receive` from
  `stellar-tokens` 0.8.0, or read `get_irs_country_data_entries` directly.
- Error codes from 930 in `contracts/shared/src/lib.rs` (`RulebookError`).

### Acceptance Criteria

- [ ] Per token: a period end (ledger timestamp, seconds) and a list of restricted country codes, default `[840]`.
- [ ] Standard and delegated transfers and mints to a restricted receiver are rejected before the period end and allowed after it.
- [ ] `Forced` and `Recovery` transfers are exempt, as in `country-filter`.
- [ ] An unconfigured token is rejected with `NotConfigured` (901).
- [ ] Tests cover the second before, at and after the period end, a forced transfer and an unconfigured token.
- [ ] `docs/modules/reg-s-flowback.md` with the rule, parameters, hooks, error codes and the not-legal-advice notice; linked from `docs/SUMMARY.md`.
- [ ] `simulator-host` accepts the module (see `docs/reference/simulator-host.md`).

### Tech Stack

Rust, soroban-sdk 28.0.0, stellar-tokens 0.8.0.

### Test

`cargo test -p rulebook-reg-s-flowback && stellar contract build && cargo test -p rulebook-integration-tests`

## feat(transfer-window): allow transfers only inside dealing windows

Complexity: medium
Type: feature

### Summary

Many funds allow secondary transfers only on dealing days. Add a module that rejects transfers outside
configured time windows.

### Context

- New crate `contracts/transfer-window`. Use `contracts/max-holders` as the template for admin, events and storage helpers (`rulebook_shared::read` / `write`).
- Hooks: `Transferred` (and `Created` when mints are restricted).

### Acceptance Criteria

- [ ] Per token, a bounded list (at most 50) of `(start, end)` timestamp windows; `start` inclusive, `end` exclusive, documented.
- [ ] Standard and delegated transfers outside every window are rejected with a new error code (940).
- [ ] A per-token flag decides whether mints are restricted too.
- [ ] `Forced` and `Recovery` transfers are exempt.
- [ ] Boundary tests at `start - 1`, `start`, `end - 1` and `end`; a test for the list bound.
- [ ] Docs page under `docs/modules/`, linked from `docs/SUMMARY.md`.

### Tech Stack

Rust, soroban-sdk 28.0.0, stellar-tokens 0.8.0.

### Test

`cargo test -p rulebook-transfer-window`

## feat(daily-volume): cap what one identity can send in a rolling 24 hours

Complexity: medium
Type: feature

### Summary

Limit how much one investor identity can sell per day, across all its wallets.

### Context

- OpenZeppelin `stellar-tokens` 0.8.0 ships `time_transfers_limits` (counted in ledgers). Read it first: if it fits, wrap it as `contracts/max-balance` wraps `max_balance`; if not, explain why in the module docs.
- Identities are resolved with `rulebook_shared::sender_identity`.

### Acceptance Criteria

- [ ] New crate `contracts/daily-volume` with a per-token maximum in base units.
- [ ] The sum of amounts sent by one identity over the previous 24 hours never exceeds the maximum; amounts drop out after 24 hours.
- [ ] Two wallets of one identity share one limit.
- [ ] The storage layout (for example hourly buckets) is bounded and the choice is explained in the docs page.
- [ ] Tests for rolling expiry, two wallets of one identity and forced transfers.

### Tech Stack

Rust, soroban-sdk 28.0.0, stellar-tokens 0.8.0.

### Test

`cargo test -p rulebook-daily-volume`

## test(costs): measure the cost of each module alone

Complexity: medium
Type: test

### Summary

Every transfer runs every registered module, so issuers need the cost of each one. Today only a combined
guard exists in `tests/tests/oz_token.rs` (`transfer_with_four_modules_stays_within_budget`).

### Context

- Register the compiled Wasm (`env.register(wasm, ...)`), not the native contract, so VM costs are counted.
- `env.cost_estimate().resources()` gives instructions, entries read and written, and bytes.
- The worst case for `lockup` is a wallet with `MAX_LOTS` (100) lots.

### Acceptance Criteria

- [ ] One test per module measuring a mint and a standard transfer with only that module registered.
- [ ] A `lockup` test with 100 lots on the sender.
- [ ] An assertion per module with a documented margin.
- [ ] `docs/guides/costs.md` with a table of the measured numbers and the command that produced them; linked from `docs/SUMMARY.md`.

### Tech Stack

Rust, soroban-sdk 28.0.0 testutils.

### Test

`stellar contract build && cargo test -p rulebook-integration-tests -- --nocapture`

## feat(max-balance): optional cap as a share of total supply

Complexity: medium
Type: feature

### Summary

Concentration limits are often relative ("no investor above 10% of the fund"). Add an optional basis-point
cap next to the absolute one.

### Context

- `contracts/max-balance/src/lib.rs` delegates to OpenZeppelin's `max_balance` storage.
- A module cannot call back into the token during the token's own invocation (Soroban forbids re-entry), so the module has to track supply itself from the `Created` and `Destroyed` hooks, with a preset for tokens that already have supply.

### Acceptance Criteria

- [ ] `set_max_balance_bps(token, bps, operator)`, with `bps` in `1..=10_000`; integer math only.
- [ ] The effective cap is the lower of the absolute and the relative cap.
- [ ] Supply tracking with a preset entry point closed by `mark_preset_completed`.
- [ ] Tests for a mint, a transfer and a burn that change the effective cap.
- [ ] `docs/modules/max-balance.md` updated.

### Tech Stack

Rust, soroban-sdk 28.0.0, stellar-tokens 0.8.0.

### Test

`cargo test -p rulebook-max-balance`

## feat(supply-cap): deployable supply cap module

Complexity: trivial
Type: feature

### Summary

Issuers cap total issuance. Wrap OpenZeppelin's `supply_limit` logic the same way `contracts/max-balance`
wraps `max_balance`, so it shares Rulebook's admin model and can be used in simulator scenarios.

### Acceptance Criteria

- [ ] New crate `contracts/supply-cap` registered on `Created` and `Destroyed`.
- [ ] Tests: a mint at the cap passes, above the cap fails with 394, a burn frees room.
- [ ] Docs page under `docs/modules/`, linked from `docs/SUMMARY.md`.

### Tech Stack

Rust, soroban-sdk 28.0.0, stellar-tokens 0.8.0.

### Test

`cargo test -p rulebook-supply-cap`

## docs(migration): worked example for binding a module to a live token

Complexity: trivial
Type: docs

### Summary

Binding a module to a token that already has holders needs presets in the right order. The steps are only
outlined in `docs/guides/issuer.md`.

### Acceptance Criteria

- [ ] `docs/guides/migration.md` walks through `max-holders` and `max-balance` presets and `mark_preset_completed`, with CLI commands.
- [ ] A test in `contracts/max-holders/src/test.rs` that presets two holders, completes the preset and transfers.
- [ ] A second test shows that omitting a preset makes the first outgoing transfer fail with `BalanceUnderflow` (904).

### Tech Stack

Rust, Markdown.

### Test

`cargo test -p rulebook-max-holders`

## feat(scripts): deploy a full SEP-57 token stack on testnet and bind all four modules

Complexity: high
Type: feature

### Summary

`scripts/deploy-testnet.sh` deploys and configures the four modules and was run on testnet with `BIND=0`
(see `docs/developer/deployment.md`). Nobody has yet bound them to a real SEP-57 token on testnet and run
a mint and a rejected transfer.

### Context

- OpenZeppelin's `examples/rwa` README (stellar-contracts v0.8.0) deploys the identity stack, compliance and token with the Stellar CLI.
- `testkit/` is for tests only and cannot be deployed.

### Acceptance Criteria

- [ ] `scripts/deploy-example-token.sh` deploys an OpenZeppelin RWA token stack on testnet from a pinned v0.8.0 build, and prints its contract ids.
- [ ] `scripts/deploy-testnet.sh` with `BIND=1` binds the four modules to it.
- [ ] A documented run: one allowed mint and one transfer rejected by each module, with transaction links.
- [ ] An opt-in CI workflow (`workflow_dispatch` only) that generates a Friendbot key at runtime. No secret is committed.

### Tech Stack

Bash, Stellar CLI, OpenZeppelin Stellar Contracts 0.8.0.

### Test

`bash scripts/deploy-example-token.sh && bash scripts/deploy-testnet.sh`

## fix(modules): extend the module instance TTL from the hooks

Complexity: trivial
Type: bug

### Summary

Module hooks extend the TTL of the persistent entries they touch, but only admin calls extend the
contract instance (`rulebook_shared::extend_instance`). A module that only runs hooks for 30 days can
have its instance archived; Protocol 23 restores it automatically, but the investor whose transfer
triggers the restore pays the fee.

### Acceptance Criteria

- [ ] Every hook of every module extends the instance TTL with the shared thresholds.
- [ ] A test advances the ledger past the threshold while only hooks run and asserts the instance TTL with `env.as_contract` and `e.storage().instance().get_ttl()` (or the testutils equivalent).
- [ ] The cost guard in `tests/tests/oz_token.rs` still passes.

### Tech Stack

Rust, soroban-sdk 28.0.0.

### Test

`stellar contract build && cargo test --workspace`

## feat(investor-class): admit only receivers with a required claim topic

Complexity: high
Type: feature

### Summary

Many offerings are limited to accredited or qualified investors. Add a module that admits a receiver only
when its identity holds a valid claim for a configured topic from a trusted issuer.

### Context

- In OpenZeppelin's RWA stack, claims live in per-investor identity contracts and are checked by the claim topics and issuers registry and the claim issuer.
- `testkit/src/verifier.rs` does not check claims; tests need a claim-aware stack.
- Coordinate with the rulebook-simulator issue for claim topics in scenarios.

### Acceptance Criteria

- [ ] New crate `contracts/investor-class` with a per-token required topic.
- [ ] Standard and delegated transfers and mints to an identity without a valid claim are rejected with a new error code.
- [ ] Tests with a valid claim, a missing claim and a claim from an untrusted issuer.
- [ ] Docs page with the not-legal-advice notice.

### Tech Stack

Rust, soroban-sdk 28.0.0, stellar-tokens 0.8.0 (identity and claims).

### Test

`cargo test -p rulebook-investor-class`

## feat(simulator-host): claim-aware identity verifier for scenarios

Complexity: high
Type: feature

### Summary

`rulebook-host` registers investors through `testkit`, whose verifier only checks that a wallet is
registered. Scenarios therefore cannot express "only investors with a KYC or accreditation claim may
hold the token". Add an identity stack with claim topics, trusted issuers and claims to the host.

### Context

- `simulator-host/src/main.rs` (scenario types, `simulate`), `testkit/src/verifier.rs`.
- OpenZeppelin `stellar-tokens` 0.8.0 has the claim topics and issuers registry, claim issuer and identity contracts; `examples/rwa` shows how they fit together.
- The rulebook-simulator issue "investor identities with claim topics" depends on this one and documents the YAML side.

### Acceptance Criteria

- [ ] Scenario JSON accepts `identity: { topics: [u32], issuers: [name] }` and per-investor `claims: [{ topic, issuer }]`; unknown fields stay rejected.
- [ ] A mint or transfer to an investor without a required claim is reported as `identity` with the verifier's error code.
- [ ] Scenarios without an `identity` block behave exactly as today (`simulator-host/tests/fund.json` report unchanged).
- [ ] The report `schema` stays 1 if the change is additive; otherwise bump it and update rulebook-simulator in the same Wave.
- [ ] `docs/reference/simulator-host.md` updated.

### Tech Stack

Rust, soroban-sdk 28.0.0 testutils, stellar-tokens 0.8.0.

### Test

`stellar contract build && cargo test --workspace` and the CI host check.

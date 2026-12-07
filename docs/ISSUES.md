# Starter Wave backlog

Issues to open on GitHub. Complexity: Trivial 100, Medium 150, High 200 points. Unless stated otherwise, the test command is:

```bash
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && stellar contract build && cargo test --workspace
```

## 1. `reg-s-flowback` module with a distribution compliance period (High)

**Context.** Offshore offerings restrict transfers to US persons during an initial period. `country-filter` can block a country but has no end date.
**Scope.** New crate `contracts/reg-s-flowback`: per token, a period end timestamp and the restricted country codes (default 840). Block receivers with a restricted country until the period ends.
**Hints.** Reuse `country_restrict::storage::can_receive`. Decide `Forced`/`Recovery` behaviour (exempt, as in `country-filter`). Add error codes from 930 in `contracts/shared`. Add `docs/modules/reg-s-flowback.md` with the not-legal-advice notice.
**Done.** Tests cover before and after the period end, forced transfers and unconfigured tokens.
**Test.** `cargo test -p rulebook-reg-s-flowback`

## 2. `transfer-window` module (Medium)

**Context.** Many funds allow transfers only on dealing days.
**Scope.** Per token, a bounded list of `(start, end)` timestamp windows. Standard and delegated transfers outside every window are rejected; mints are configurable.
**Hints.** Bound the list length. Define whether `end` is inclusive.
**Done.** Boundary tests at `start` and `end`, docs page, error code.
**Test.** `cargo test -p rulebook-transfer-window`

## 3. `daily-volume` module with a rolling window (Medium)

**Context.** Limits how much one identity can sell per day.
**Scope.** Per token maximum; sum the amounts sent by an identity over the previous 24 hours.
**Hints.** OpenZeppelin has `time_transfers_limits`; compare first and wrap it if it fits. Store hourly buckets in temporary or persistent storage and explain the choice.
**Done.** Tests for rolling expiry and for two wallets of one identity.
**Test.** `cargo test -p rulebook-daily-volume`

## 4. Cost tests per module (Medium)

**Context.** Every transfer runs every module. Only a combined guard exists in `tests/tests/oz_token.rs`.
**Scope.** Measure a transfer with each module alone as Wasm and record instructions, read and write entries and bytes.
**Hints.** `env.cost_estimate().resources()`. Include `lockup` with 100 lots, its worst case.
**Done.** A table in `docs/costs.md` and an assertion per module.
**Test.** `stellar contract build && cargo test -p rulebook-integration-tests -- --nocapture`

## 5. Percentage-of-supply cap for `max-balance` (Medium)

**Context.** Concentration limits are often relative.
**Scope.** Optional basis-points cap computed from the token's total supply.
**Hints.** Hooks see `AccountSnapshot` but not supply; read `total_supply` from the token and consider re-entrancy limits, since the token cannot be called back during its own invocation. Soroban forbids re-entry, so the module may need to track supply itself from `Created` and `Destroyed`.
**Done.** Tests for mint, transfer and burn changing the effective cap.
**Test.** `cargo test -p rulebook-max-balance`

## 6. `supply-cap` module (Trivial)

**Context.** Issuers cap total issuance.
**Scope.** Deployable wrapper over OpenZeppelin `supply_limit`, following `contracts/max-balance`.
**Done.** Tests for mint at and above the cap and burn freeing room; docs page.
**Test.** `cargo test -p rulebook-supply-cap`

## 7. Migration guide with a worked `max-holders` example (Trivial)

**Context.** Binding to a live token needs presets in the right order, described only briefly in the module page.
**Scope.** `docs/migration.md` plus a test that presets two holders and then transfers.
**Done.** The test fails with code 904 when a preset is omitted and passes when it is present.
**Test.** `cargo test -p rulebook-max-holders`

## 8. Run the testnet deploy script end to end (Medium)

**Context.** `scripts/deploy-testnet.sh` has not been run against a live network.
**Scope.** Add an example SEP-57 token deployment and extend the script to all four modules. Opt-in CI job only.
**Hints.** Check the CLI argument encoding for the `ComplianceHook` enum.
**Done.** Documented run with transaction links on testnet; no secrets committed.
**Test.** `bash scripts/deploy-testnet.sh`

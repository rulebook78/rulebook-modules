# Testing and CI

## Test suites

| Suite | Where | What it proves | Command |
|---|---|---|---|
| Unit tests | `contracts/*/src/test.rs` | Each rule, fail-closed behaviour, admin checks, forced and recovery transfers, presets, hook authentication | `cargo test -p rulebook-max-holders` (etc.) |
| Integration | `tests/tests/oz_token.rs` | The four **compiled** modules together on an OpenZeppelin SEP-57 token; each rejection has its own code; a cost guard | `stellar contract build && cargo test -p rulebook-integration-tests -- --nocapture` |
| Host check | CI step | `rulebook-host` runs `simulator-host/tests/fund.json` against the compiled Wasm and produces the expected report | see below |
| Simulator | `rulebook-simulator` CI | The `rulebook` CLI runs every scenario in `scenarios/` against this repository's host and Wasm | see the simulator README |

## CI jobs

GitHub Actions, `.github/workflows/ci.yml`, on every push to `main` and every pull request.

| Repository | Job | Steps |
|---|---|---|
| rulebook-modules | `check` | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; install Stellar CLI 27.1.0; `stellar contract build --locked --optimize=false`; `cargo test --workspace --locked`; run `rulebook-host` on `simulator-host/tests/fund.json` and check the report with `jq` |
| rulebook-simulator | `test` | `cargo fmt --all --check`; `cargo clippy --all-targets --locked -- -D warnings`; `cargo test --locked`; `cargo build --locked --release` |
| rulebook-simulator | `scenarios` | Checks out `rulebook78/rulebook-modules` (`MODULES_REF`, default `main`), builds the Wasm and `rulebook-host`, runs every `scenarios/*.yaml` and checks the `fund.yaml` JSON report |

Use these job names (`check`, `test`, `scenarios`) as required status checks in branch protection.

## Running the host check locally

```bash
stellar contract build --locked --optimize=false
cargo run --quiet --locked -p rulebook-host -- target/wasm32v1-none/release \
  < simulator-host/tests/fund.json > report.json
jq -e '.passed and (.steps | length == 10) and .balances == {anna:"0",ben:"800",chloe:"99",dan:"0"}' report.json
```

## What is not tested

- Behaviour on a live network with a real SEP-57 stack (see [Deploying to testnet](deployment.md)).
- Claim verification: the test identity verifier only checks registration.
- Per-module costs in isolation (only the four-module total has a guard; see [Costs and fees](../overview/costs.md)).

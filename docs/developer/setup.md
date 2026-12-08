# Setup

## Requirements

| Tool | Version | Notes |
|---|---|---|
| Rust | 1.91 or later (`rust-version` in `Cargo.toml`) | `rustup target add wasm32v1-none` |
| Stellar CLI | 27.1.0 (the version CI installs) | Builds Wasm, deploys, invokes |
| soroban-sdk | 28.0.0 (pinned) | Held at 28 because `stellar-tokens` 0.8.0 requires it |
| stellar-tokens, stellar-contract-utils | 0.8.0 (pinned) | OpenZeppelin Stellar Contracts |
| `jq` | any | Only for the CI check of the host report |

## Build and test

```bash
git clone https://github.com/rulebook78/rulebook-modules
cd rulebook-modules
rustup target add wasm32v1-none
stellar contract build            # writes target/wasm32v1-none/release/rulebook_*.wasm
cargo test --workspace            # unit tests + integration tests on the compiled Wasm
```

The four Wasm files are about 16-23 KB each when built with `--optimize=false`:
`rulebook_max_holders.wasm`, `rulebook_max_balance.wasm`, `rulebook_lockup.wasm`,
`rulebook_country_filter.wasm`.

If you set `CARGO_TARGET_DIR`, the integration tests and the deploy script read the Wasm from there.

## Run a scenario without the simulator CLI

```bash
cargo run --locked -p rulebook-host -- target/wasm32v1-none/release < simulator-host/tests/fund.json
```

The host prints a JSON report. See [Scenario format](../reference/simulator-host.md).

## Editor setup

`cargo clippy --workspace --all-targets -- -D warnings` is the lint CI runs; configure rust-analyzer to use
clippy for on-save checks to see the same warnings.

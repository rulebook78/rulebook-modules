# rulebook-modules

Ready-made, tested compliance modules for SEP-57 permissioned tokens on Stellar.

> **Not legal advice.** These modules are technical controls. They do not make an offering compliant. **They have not been audited.** Use testnet and local networks until you have had your own review.

## Why it matters for Stellar

SEP-57 (T-REX) tokens approve or block each transfer through compliance modules, which classic assets cannot do. Issuers of tokenized funds and securities need rules they can deploy and verify. These modules plug into the [OpenZeppelin Stellar Contracts](https://github.com/OpenZeppelin/stellar-contracts) RWA implementation.

## Modules

| Module | Rule | Rejects with | Built on |
|---|---|---|---|
| [`max-holders`](docs/modules/max-holders.md) | Cap on identities holding the token | 910 | Rulebook |
| [`max-balance`](docs/modules/max-balance.md) | Balance cap per identity | 393 | OpenZeppelin `max_balance` logic |
| [`lockup`](docs/modules/lockup.md) | Time lock on minted or received tokens, per class | 920, 921 | Rulebook |
| [`country-filter`](docs/modules/country-filter.md) | Allow or block by registered country | 386, 387 | OpenZeppelin `country_allow` / `country_restrict` logic |

OpenZeppelin already ships library logic for several rules. Where it does, Rulebook wraps it in a deployable contract rather than rewriting it.

One deployment of a module serves many tokens; all state is keyed by token. A module rejects an operation by panicking, which reverts the whole transaction. Reverted transactions emit no events, so each reason has its own error code.

## Install

Requires Rust 1.91 or later with the `wasm32v1-none` target, and the Stellar CLI.

```bash
git clone https://github.com/rulebook78/rulebook-modules
cd rulebook-modules
rustup target add wasm32v1-none
stellar contract build
```

The Wasm files are written to `target/wasm32v1-none/release/`. The crates are not published to crates.io.

## 5-minute quick start

Run the four modules together against an OpenZeppelin SEP-57 token, locally:

```bash
stellar contract build
cargo test -p rulebook-integration-tests -- --nocapture
```

To add a module to your own token:

1. Deploy it: `stellar contract deploy --wasm target/wasm32v1-none/release/rulebook_max_holders.wasm --source-account <key> --network testnet -- --admin <G...>`
2. `set_compliance_address(token, compliance, operator)`: only that compliance contract can then call the module's hooks for the token.
3. `set_identity_registry_storage(token, irs, operator)` (all modules except `lockup`).
4. Configure the rule (see the module's page).
5. On the compliance contract, `add_module_to(hook, module, operator)` for each hook the module lists.

Configure before registering: unconfigured modules reject operations. [`scripts/deploy-testnet.sh`](scripts/deploy-testnet.sh) does these steps for `max-holders`.

## Configuration

| Setting | Module | Meaning |
|---|---|---|
| `admin` (constructor) | all | May configure the module for any token |
| compliance address | all | Authorized hook caller per token |
| identity registry storage | all but `lockup` | Wallet to identity and country data |
| `set_max_holders` | max-holders | Cap |
| `set_max_balance` | max-balance | Cap in smallest units |
| `set_rule`, `set_class_duration`, `set_wallet_class` | lockup | Periods |
| `set_mode`, `add_countries` | country-filter | Mode and ISO 3166-1 numeric codes |

The deploy script reads the variables listed in [`.env.example`](.env.example) and in its header.

## Examples

See [`examples/`](examples/README.md).

## Compatibility

| Component | Version |
|---|---|
| soroban-sdk | 28.0.0 |
| stellar-tokens, stellar-contract-utils | 0.8.0 |
| Stellar CLI | 27.1.0 |
| SEP-57 hooks | v0.4 style: `Transferred`, `Created`, `Destroyed` |

soroban-sdk is held at 28 because `stellar-tokens` 0.8.0 requires it.

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
stellar contract build
cargo test --workspace
```

`testkit/` is a minimal SEP-57 stack (token, compliance, identity registry) built from OpenZeppelin parts, for tests only. Its identity verifier does not check claims. Do not deploy it.

## Security

- One admin key controls a module for every token that uses it. Deploy your own instance and use a multisig or smart account as admin.
- Register a module on every hook it lists, or its books drift.
- When binding to a token that already has holders, preset the books first.
- Persistent entries have TTLs. They are extended when used; archived entries must be restored.

Report vulnerabilities as described in [SECURITY.md](SECURITY.md).

## Contributing and license

See [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/ISSUES.md](docs/ISSUES.md). Licensed under [Apache-2.0](LICENSE).

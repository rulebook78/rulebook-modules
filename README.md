# Rulebook modules

[![CI](https://github.com/rulebook78/rulebook-modules/actions/workflows/ci.yml/badge.svg)](https://github.com/rulebook78/rulebook-modules/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Stellar Soroban](https://img.shields.io/badge/Stellar-Soroban-black.svg)](https://developers.stellar.org/docs/build/smart-contracts/overview)

**Documentation:** <https://joseph-6.gitbook.io/rulebook-documentation/>

Ready-made, tested compliance modules for SEP-57 permissioned tokens on Stellar: holder caps, balance
caps, lockups and country rules, built on OpenZeppelin Stellar Contracts.

> **Not legal advice. Not audited.** These modules are technical controls. They do not make an offering
> compliant, and they have not had a security audit. Use testnet and local networks until you have had
> your own review.

## Why it matters for Stellar

Real-world assets on Stellar passed $5 billion in November 2026, 12.7% of all tokenized RWAs
([Stellar Q3 2026](https://stellar.org/blog/foundation-news/q3-2026-the-rail-put-to-work)). Their issuers
must enforce rules on every transfer. Classic assets cannot run per-transfer logic;
[SEP-57](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0057.md) tokens can, through
compliance modules. OpenZeppelin ships the SEP-57 framework and several modules. Rulebook adds the rules it
does not have (a holder cap, a date- and class-based lockup), wraps the ones it has in deployable
contracts, and gives every rejection its own error code. The companion
[rulebook-simulator](https://github.com/rulebook78/rulebook-simulator) runs YAML scenarios against the
compiled modules so issuers and reviewers can check the rules before deployment.

## Modules

| Module | Rule | Rejects with | Hooks | Built on |
|---|---|---|---|---|
| [`max-holders`](docs/modules/max-holders.md) | Cap on identities holding the token | 910 | Transferred, Created, Destroyed | Rulebook |
| [`max-balance`](docs/modules/max-balance.md) | Balance cap per identity | 393 | Transferred, Created, Destroyed | OpenZeppelin `max_balance` logic |
| [`lockup`](docs/modules/lockup.md) | Time lock on minted or received tokens, per investor class | 920, 921 | Transferred, Created, Destroyed | Rulebook |
| [`country-filter`](docs/modules/country-filter.md) | Allow or block receivers by registered country | 386, 387 | Transferred, Created | OpenZeppelin `country_allow` / `country_restrict` logic |

One deployment of a module serves many tokens; all state is keyed by token. A module rejects an operation
by panicking, which reverts the whole transaction. Reverted transactions emit no events, so each reason
has its own [error code](docs/reference/error-codes.md).

## Architecture

```
investor ─▶ SEP-57 token ─▶ compliance ─▶ max-holders · max-balance · lockup · country-filter
                 │                                  │
                 └─▶ identity verifier ─▶ identity registry storage ◀─┘ (identity and country lookups)

reviewer ─▶ rulebook (simulator CLI) ─▶ rulebook-host ─▶ compiled module Wasm in a local Soroban env
```

| Path | What |
|---|---|
| `contracts/shared` | Error codes, admin, TTL and identity helpers |
| `contracts/{max-holders,max-balance,lockup,country-filter}` | The module contracts and their unit tests |
| `testkit/` | Test-only SEP-57 stack built from OpenZeppelin parts. Its verifier does not check claims. Never deploy it |
| `tests/` | All four compiled modules on one OpenZeppelin token, plus a cost guard |
| `simulator-host/` | `rulebook-host`, the scenario runner used by the simulator |
| `scripts/` | `deploy-testnet.sh`, `create-issues.sh` |
| `docs/` | Full documentation (GitBook-ready, see [`docs/SUMMARY.md`](docs/SUMMARY.md)) |

There is no server or hosted component. See [Architecture and where it runs](docs/overview/architecture.md).

## Quick start

Requires Rust 1.91 or later and Stellar CLI 27.1.0.

```bash
git clone https://github.com/rulebook78/rulebook-modules
cd rulebook-modules
rustup target add wasm32v1-none
stellar contract build                                   # target/wasm32v1-none/release/rulebook_*.wasm
cargo test -p rulebook-integration-tests -- --nocapture  # four modules on an OpenZeppelin SEP-57 token
cargo run --locked -p rulebook-host -- target/wasm32v1-none/release < simulator-host/tests/fund.json
```

The last command prints a JSON report of a ten-step fund scenario: each rule blocks the step it should,
with its own error code.

## Deploy to testnet

```bash
stellar keys generate admin --network testnet --fund
STELLAR_ACCOUNT=admin TOKEN_ID=C... COMPLIANCE_ID=C... IRS_ID=C... bash scripts/deploy-testnet.sh
```

The script deploys and configures the four modules and registers them on your token's compliance contract
(`BIND=0` skips that step). It refuses mainnet. Every variable is in
[Configuration](docs/developer/configuration.md); a recorded testnet run with contract links is in
[Deploying to testnet](docs/developer/deployment.md).

## Compatibility

| Component | Version |
|---|---|
| soroban-sdk | 28.0.0 (held at 28 because `stellar-tokens` 0.8.0 requires it) |
| stellar-tokens, stellar-contract-utils (OpenZeppelin) | 0.8.0 |
| Stellar CLI | 27.1.0 |
| Rust | 1.91 or later, target `wasm32v1-none` |
| SEP-57 hooks | `Transferred`, `Created`, `Destroyed` (no `can_transfer` / `can_create`) |

## Current limits

- Not yet bound to a real SEP-57 token on testnet (the deploy script was run with `BIND=0`).
- Hooks do not extend the contract instance TTL (Protocol 23 restores it automatically, at a fee).
- The crates are not published to crates.io.

## Documentation

The [`docs/`](docs/README.md) folder is the documentation site source: how it works, a guide per persona
(issuer, compliance reviewer, developer), the full contract interface, error codes, storage and events,
deployment and testing.

## Security

Read [SECURITY.md](SECURITY.md) before deploying. Report vulnerabilities privately through the repository's
Security tab.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the planned [Wave issues](docs/wave-issues.md).

## Maintainers

| Maintainer | GitHub |
|---|---|
| ndyugwu | [@ndyugwu](https://github.com/ndyugwu) |

## Contributors

[![Contributors](https://contrib.rocks/image?repo=rulebook78/rulebook-modules)](https://github.com/rulebook78/rulebook-modules/graphs/contributors)

## License

[Apache-2.0](LICENSE)

# Architecture and where it runs

Rulebook is a drop-in project. There is no Rulebook server, database, indexer or web app, and nothing is
hosted by the project. Each piece runs where its user already works.

| Piece | Runs on | Who runs it | Why there |
|---|---|---|---|
| Module contracts (`contracts/*`) | Stellar network (testnet now; mainnet only after your own audit) | The issuer or tokenization platform deploys its own instances | Rules must run inside the token's transaction to block it |
| `rulebook-host` (`simulator-host/`) | The reviewer's machine or CI | Anyone | Loads the compiled Wasm into a local Soroban environment; no network, no keys |
| `rulebook` CLI (`rulebook-simulator`) | The reviewer's machine or CI | Anyone | Turns YAML scenarios into a report |
| Deploy script (`scripts/deploy-testnet.sh`) | The issuer's machine | The module admin | Uses the Stellar CLI and a key from `stellar keys` |
| Docs | GitBook, from `docs/` in this repository | Maintainers | Plain Markdown, versioned with the code |

## Diagram

```
                 ┌──────────────────────── Stellar network ────────────────────────┐
issuer / agent ─▶│ RWA token ─▶ compliance ─▶ max-holders  max-balance             │
investor ───────▶│    │                        lockup       country-filter          │
                 │    └─▶ identity verifier ─▶ identity registry storage ◀─ modules │
                 └──────────────────────────────────────────────────────────────────┘
                        ▲ writes: Stellar RPC (sendTransaction), signed by the user's wallet

reviewer / CI:   scenario.yaml ─▶ rulebook (CLI) ─▶ rulebook-host ─▶ local Soroban env
                                     ▲                  loads target/wasm32v1-none/release/*.wasm
                                     └── Markdown or JSON report, exit code 0 / 1 / 2
```

Reads of module state (`holder_count`, `locked_amount`, `lots`, ...) are plain contract calls that you can
simulate through any Stellar RPC endpoint with `stellar contract invoke --send=no`. Bring your own RPC
endpoint: nothing in the repository hard-codes one; the Stellar CLI's network configuration decides.

## Repository split

| Repository | Language | Builds |
|---|---|---|
| `rulebook-modules` | Rust workspace: `contracts/shared`, four module crates, `testkit`, `tests`, `simulator-host` | `stellar contract build` (Wasm), `cargo build -p rulebook-host` |
| `rulebook-simulator` | Rust binary `rulebook` | `cargo build --release` |

The host lives in `rulebook-modules` because it links the module client types and the test token stack.
The simulator only speaks JSON to the host over stdin and stdout (report `schema: 1`), so the two
repositories can release separately as long as the schema number matches.

## Deploy order

1. Your SEP-57 stack: identity registry storage, identity verifier, compliance, token (for example from
   OpenZeppelin's `examples/rwa`).
2. Rulebook modules, in any order. They do not call each other.
3. Configure each module for the token, then register it on the compliance contract.

`scripts/deploy-testnet.sh` does steps 2 and 3 and prints one contract id per module.

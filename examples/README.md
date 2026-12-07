# Examples

| Example | What it shows | How to run |
|---|---|---|
| [`../tests/tests/oz_token.rs`](../tests/tests/oz_token.rs) | All four modules, compiled to Wasm, on an OpenZeppelin SEP-57 token in a local Soroban environment | `stellar contract build && cargo test -p rulebook-integration-tests` |
| [`../scripts/deploy-testnet.sh`](../scripts/deploy-testnet.sh) | Deploying `max-holders` to testnet and binding it to your token | set the variables in the script header, then `bash scripts/deploy-testnet.sh` |

For YAML scenarios against these modules, see the `rulebook-simulator` repository.

The testnet script has not been run against a live network yet.

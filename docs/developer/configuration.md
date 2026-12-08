# Configuration and environment

The contracts read no environment variables: all configuration is on chain, set by the module admin.
Environment variables are used only by the deploy script and the tools.

## Deploy script (`scripts/deploy-testnet.sh`)

| Variable | Required | Default | Meaning |
|---|---|---|---|
| `STELLAR_ACCOUNT` | yes | | Name of a `stellar keys` identity. Pays, becomes module admin, and registers hooks when `BIND=1` |
| `TOKEN_ID` | yes | | The SEP-57 token contract (`C...`) |
| `COMPLIANCE_ID` | yes | | The token's compliance contract |
| `IRS_ID` | yes | | The token's identity registry storage contract |
| `STELLAR_NETWORK` | no | `testnet` | `testnet`, `local` or `futurenet`. Anything else, including mainnet, is refused |
| `MODULES` | no | `max-holders max-balance lockup country-filter` | Which modules to deploy, in order |
| `MAX_HOLDERS` | no | `99` | Holder cap |
| `MAX_BALANCE` | no | `10000000000` | Cap per identity in base units (1,000 tokens at 7 decimals) |
| `LOCKUP_DAYS` | no | `365` | Lockup period |
| `LOCK_RECEIVED` | no | `false` | Also lock tokens received by transfer |
| `COUNTRY_MODE` | no | `Allow` | `Allow` or `Block` |
| `COUNTRIES` | no | `[840]` | JSON array of ISO 3166-1 numeric codes |
| `BIND` | no | `1` | `1` calls `add_module_to` on the compliance contract for each hook; `0` skips it |
| `BUILD` | no | `1` | `1` runs `stellar contract build` first |
| `CARGO_TARGET_DIR` | no | `target` | Where the Wasm is read from |

The script never reads a secret key: the Stellar CLI signs with the identity named in `STELLAR_ACCOUNT`.
`.env.example` lists the variable names; never commit a filled-in `.env`.

## Simulator

| Variable | Flag | Meaning |
|---|---|---|
| `RULEBOOK_HOST` | `--host` | Path to `rulebook-host` (default: `rulebook-host` on `PATH`) |
| `RULEBOOK_WASM_DIR` | `--wasm-dir` | Directory with the four `rulebook_*.wasm` files |

## On-chain configuration per token

| Setting | Module | Call |
|---|---|---|
| Admin | all | constructor, `transfer_admin` |
| Compliance contract | all | `set_compliance_address` |
| Identity registry storage | all but `lockup` | `set_identity_registry_storage` |
| Holder cap | max-holders | `set_max_holders` |
| Balance cap | max-balance | `set_max_balance` |
| Lockup rule, classes | lockup | `set_rule`, `set_class_duration`, `set_wallet_class` |
| Mode and countries | country-filter | `set_mode`, `add_countries`, `remove_countries` |

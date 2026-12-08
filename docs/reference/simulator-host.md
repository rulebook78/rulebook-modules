# Scenario format and simulator host

`rulebook-host` (crate `simulator-host/`) runs one scenario. It reads the scenario as JSON on stdin,
loads the compiled module Wasm from a directory, evaluates every step in a local Soroban test environment
with an OpenZeppelin SEP-57 token, and writes a JSON report on stdout.

The `rulebook` CLI in [rulebook-simulator](https://github.com/rulebook78/rulebook-simulator) converts YAML
to this JSON, starts the host and renders the report. Use the CLI unless you are building another front
end.

```bash
stellar contract build
cargo run --locked -p rulebook-host -- target/wasm32v1-none/release < simulator-host/tests/fund.json
```

Exit codes: `0` the report was written (whether or not expectations matched), `2` the scenario or the
Wasm directory could not be used; the reason is on stderr.

## Scenario

```yaml
name: Fund with a holder cap and lockup
token:
  modules:
    - max-holders: { max: 2 }
    - max-balance: { max: 1000 }
    - lockup: { days: 30 }                       # lock_received: false by default
    - country-filter: { mode: allow, countries: [250, 276] }
investors:
  anna: { country: 276 }
  dan: { country: 840 }
steps:
  - mint: { to: dan, amount: 1 }
    expect: { blocked_by: country-filter }
  - mint: { to: anna, amount: 800 }
    expect: ok
  - advance: { days: 30 }
    expect: ok
  - burn: { from: anna, amount: 1 }
    expect: ok
```

| Field | Type | Rules |
|---|---|---|
| `name` | string | Not empty |
| `token.modules` | list | Each module at most once, in registration order |
| `max-holders.max` | u32 | Holder cap |
| `max-balance.max` | u64 | Cap per identity, base units |
| `lockup.days` | u32 | Default duration; `release_at` is 0, no classes |
| `lockup.lock_received` | bool | Optional, default `false` |
| `country-filter.mode` | `allow` or `block` | |
| `country-filter.countries` | list of u32 | ISO 3166-1 numeric codes |
| `investors` | map name → `{ country }` | At least one; `country` in 1..=999. Each investor gets one wallet and one identity |
| `steps` | list | At least one. Each step has exactly one of `mint`, `burn`, `transfer`, `advance`, and an `expect` |
| `mint` / `burn` | `{ to / from, amount }` | `amount` positive integer, base units |
| `transfer` | `{ from, to, amount }` | A standard transfer signed by `from` |
| `advance` | `{ days }` | Moves the ledger timestamp forward |
| `expect` | `ok` or `{ blocked_by: <module> }` | `<module>` is one of the four module names |

Unknown fields are rejected, so a typo fails loudly instead of being ignored.

## How the host sets up a scenario

1. Creates a test environment with mocked authorizations and deploys the testkit token, compliance
   contract, identity registry storage and a verifier that only checks registration (it does not check
   claims).
2. For every module in `token.modules`, registers its **compiled Wasm** from the directory, configures it
   for the token, and registers it on its hooks (`Transferred`, `Created`, `Destroyed`; `country-filter`
   on `Transferred` and `Created` only).
3. Registers each investor with an identity and an individual residence country.
4. Runs the steps in order. A rejected step does not change state, and later steps continue.

## Report (schema 1)

```json
{
  "schema": 1,
  "name": "Fund with a holder cap and lockup",
  "passed": true,
  "steps": [
    { "number": 1, "operation": "mint 1 to dan", "expected": "country-filter",
      "actual": "country-filter", "matched": true, "error_code": 386 }
  ],
  "balances": { "anna": "799", "dan": "0" }
}
```

| Field | Meaning |
|---|---|
| `schema` | Report format version. The CLI refuses any other value |
| `passed` | Every step matched its expectation |
| `steps[].actual` | `ok`, a module name mapped from the error code, or `contract error <code>` for codes that belong to no rule (for example 901 when a module is unconfigured) |
| `steps[].error_code` | The contract error code, or `null` |
| `balances` | Final token balance per investor, base units, as strings |

The mapping from codes to modules is: 910 `max-holders`; 393 `max-balance`; 920 and 921 `lockup`; 386
and 387 `country-filter`.

## Limits

- Authorizations are mocked, so the simulator does not test who signs.
- One wallet per investor; no forced transfers, recoveries, investor classes, presets or `release_at`.
- Results are only as good as the match between the scenario and the real deployment's configuration and
  versions.

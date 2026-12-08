# Guide for issuers and tokenization platforms

You issue, or operate for an issuer, a SEP-57 token built on OpenZeppelin Stellar Contracts 0.8.0, and
you want to add transfer rules without writing contracts.

> **Not legal advice.** Decide the rules with counsel. Rulebook enforces the numbers you give it; it does
> not know which numbers your offering needs.

## 1. Choose the rules

| You need to... | Use | Configure |
|---|---|---|
| Keep the number of investors under a limit | `max-holders` | `set_max_holders(token, max)` |
| Stop any investor holding more than an amount | `max-balance` | `set_max_balance(token, max)` in base units |
| Stop newly issued units being sold for a period | `lockup` | `set_rule(token, { duration_secs, release_at, lock_received })` |
| Give some investor classes a different period | `lockup` | `set_class_duration`, `set_wallet_class` |
| Admit only some countries, or block some | `country-filter` | `set_mode(Allow | Block)`, `add_countries` |

Then write the rules down as a [scenario](compliance-reviewer.md) and run it. If the scenario report shows
a step you did not expect, change the configuration before you deploy anything.

## 2. Deploy on testnet

You need the Stellar CLI, a funded testnet identity (`stellar keys generate admin --network testnet --fund`),
and the contract ids of your token, its compliance contract and its identity registry storage.

```bash
git clone https://github.com/rulebook78/rulebook-modules
cd rulebook-modules
rustup target add wasm32v1-none
STELLAR_ACCOUNT=admin TOKEN_ID=C... COMPLIANCE_ID=C... IRS_ID=C... \
MAX_HOLDERS=99 MAX_BALANCE=10000000000 LOCKUP_DAYS=365 COUNTRY_MODE=Allow COUNTRIES='[276,250]' \
  bash scripts/deploy-testnet.sh
```

The script deploys each module, configures it and registers it on the compliance contract, and prints:

```
MAX_HOLDERS_ID=C...
MAX_BALANCE_ID=C...
LOCKUP_ID=C...
COUNTRY_FILTER_ID=C...
```

`STELLAR_ACCOUNT` must be allowed to call `add_module_to` on your compliance contract. If it is not, run
with `BIND=0` and have the compliance manager register the modules. See
[Configuration and environment](../developer/configuration.md) for every variable.

## 3. Tokens that already have holders

Configure first, preset, close the preset phase, and only then register the hooks:

```bash
# max-holders: one call per identity with a balance
stellar contract invoke --id $MAX_HOLDERS_ID --source-account admin --network testnet -- \
  preset_holder --token $TOKEN_ID --identity C...IDENTITY --balance 5000000 --operator $ADMIN
stellar contract invoke --id $MAX_HOLDERS_ID --source-account admin --network testnet -- \
  mark_preset_completed --token $TOKEN_ID --operator $ADMIN
```

Do the same with `preset_id_balance` (or `batch_preset_id_balances`) on `max-balance`, and with
`preset_lock` on `lockup` for locks that must survive. A holder you forget to preset makes their first
sale fail with 904 (`max-holders`) or 392 (`max-balance`).

## 4. Run it

- Check the configuration with read calls: `max_holders`, `holder_count`, `get_max_balance`, `rule`,
  `mode`, `is_listed`.
- Mint to an investor and try a transfer that should fail. The failed simulation shows
  `Error(Contract, #<code>)`; look the code up in [Error codes](../reference/error-codes.md).
- Change a rule at any time with the same admin calls. Lowering a holder cap removes nobody; it stops the
  count from growing.

## 5. Before mainnet

- Have the modules and your configuration audited. Rulebook has not been audited.
- Make the admin a multisig account or a smart account, not a single key. One admin controls the module
  for every token that uses that deployment, so deploy your own instances.
- Register every module on every hook it lists.
- Plan for TTLs: entries stay live while they are used; see [Events and storage](../reference/events-and-storage.md).

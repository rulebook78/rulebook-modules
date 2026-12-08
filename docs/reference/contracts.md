# Contract interface

Every function of the four module contracts. Types are Soroban types: `Address` is a `G...` account or a
`C...` contract, amounts are `i128` in the token's smallest unit, timestamps are ledger timestamps in
seconds (`u64`).

"Auth" says whose signature the call needs:

- **admin**: the `operator` argument must sign (`require_auth`) **and** equal the module admin.
- **compliance**: the compliance contract bound to `token` with `set_compliance_address` must be the
  caller (it authorizes the sub-invocation). Direct calls fail.
- **none**: anyone can call; the function only reads state, or (for `country-filter` hooks) only reads
  state and can at worst fail the caller's own transaction.

## Shared by all four modules

| Function | Parameters | Returns | Auth | Events |
|---|---|---|---|---|
| `__constructor` | `admin: Address` | | deploy | |
| `admin` | | `Address` | none | |
| `transfer_admin` | `new_admin: Address, operator: Address` | | admin **and** `new_admin` | `AdminTransferred { previous_admin, new_admin }` |
| `set_compliance_address` | `token: Address, compliance: Address, operator: Address` | | admin | |
| `get_compliance_address` | `token: Address` | `Address` | none (panics 398 if unset) | |
| `name` | | `String` (`"max-holders"`, `"max-balance"`, `"lockup"`, `"country-filter"`) | none | |
| `on_transfer` | `from: AccountSnapshot, to: AccountSnapshot, amount: i128, kind: TransferKind, token: Address` | | compliance (none for `country-filter`) | |
| `on_created` | `to: AccountSnapshot, amount: i128, token: Address` | | compliance (none for `country-filter`) | |
| `on_destroyed` | `from: AccountSnapshot, amount: i128, token: Address` | | compliance (none for `country-filter`) | |

`AccountSnapshot { address, balance, frozen }` holds the wallet's balances **before** the operation.
`TransferKind` is `Standard`, `Delegated(Address)`, `Forced` or `Recovery`.

## max-holders

Crate `rulebook-max-holders`, Wasm `rulebook_max_holders.wasm`. Hooks: `Transferred`, `Created`, `Destroyed`.

| Function | Parameters | Returns | Auth | Events |
|---|---|---|---|---|
| `set_identity_registry_storage` | `token, irs: Address, operator` | | admin | |
| `set_max_holders` | `token, max: u32, operator` | | admin | `MaxHoldersSet { token, max }` |
| `preset_holder` | `token, identity: Address, balance: i128, operator` | | admin; before `mark_preset_completed` | `HolderPreset { token, identity, balance }` |
| `mark_preset_completed` | `token, operator` | | admin | |
| `is_preset_completed` | `token` | `bool` | none | |
| `max_holders` | `token` | `Option<u32>` | none | |
| `holder_count` | `token` | `u32` | none | |
| `identity_balance` | `token, identity` | `i128` | none | |

## max-balance

Crate `rulebook-max-balance`, Wasm `rulebook_max_balance.wasm`, contract type `MaxBalanceModule`. Hooks:
`Transferred`, `Created`, `Destroyed`. Implements OpenZeppelin's `MaxBalance` trait; the storage and the
check are OpenZeppelin's.

| Function | Parameters | Returns | Auth | Events |
|---|---|---|---|---|
| `set_identity_registry_storage` | `token, irs, operator` | | admin | |
| `set_max_balance` | `token, max: i128, operator` | | admin | `MaxBalanceSet { token, max }` |
| `preset_id_balance` | `token, identity, balance: i128, operator` | | admin; before completion | `IdBalancePreset` |
| `batch_preset_id_balances` | `token, identities: Vec<Address>, balances: Vec<i128>, operator` | | admin; before completion | `IdBalancePreset` per entry |
| `mark_preset_completed` | `token, operator` | | admin | `PresetCompleted { token }` |
| `get_max_balance` | `token` | `i128` (0 when unset) | none | |
| `get_id_balance` | `token, identity` | `i128` | none | |
| `is_preset_completed` | `token` | `bool` | none | |

## lockup

Crate `rulebook-lockup`, Wasm `rulebook_lockup.wasm`. Hooks: `Transferred`, `Created`, `Destroyed`.

```rust
pub struct Rule { pub duration_secs: u64, pub release_at: u64, pub lock_received: bool }
pub struct Lot  { pub amount: i128, pub unlock_at: u64 }
pub const MAX_LOTS: u32 = 100;
```

| Function | Parameters | Returns | Auth | Events |
|---|---|---|---|---|
| `set_rule` | `token, rule: Rule, operator` | | admin | `RuleSet { token, duration_secs, release_at, lock_received }` |
| `set_class_duration` | `token, class: Symbol, duration_secs: u64, operator` | | admin | `ClassDurationSet { token, class, duration_secs }` |
| `set_wallet_class` | `token, wallet, class: Option<Symbol>, operator` | | admin | `WalletClassSet { token, wallet, class }` |
| `preset_lock` | `token, wallet, amount: i128, unlock_at: u64, operator` | | admin; before completion | `LockPreset { token, wallet, amount, unlock_at }` |
| `mark_preset_completed` | `token, operator` | | admin | |
| `is_preset_completed` | `token` | `bool` | none | |
| `rule` | `token` | `Option<Rule>` | none | |
| `class_duration` | `token, class` | `Option<u64>` | none | |
| `wallet_class` | `token, wallet` | `Option<Symbol>` | none | |
| `lots` | `token, wallet` | `Vec<Lot>` still locked now | none | |
| `locked_amount` | `token, wallet` | `i128` still locked now | none | |

`lockup` has no identity registry setting: locks are per wallet.

## country-filter

Crate `rulebook-country-filter`, Wasm `rulebook_country_filter.wasm`. Hooks: `Transferred`, `Created`.

```rust
pub enum Mode { Allow, Block }
```

| Function | Parameters | Returns | Auth | Events |
|---|---|---|---|---|
| `set_identity_registry_storage` | `token, irs, operator` | | admin | |
| `set_mode` | `token, mode: Mode, operator` | | admin | `ModeSet { token, mode }` |
| `add_countries` | `token, countries: Vec<u32>, operator` | | admin; needs a mode | `CountryAllowed` or `CountryRestricted` per code |
| `remove_countries` | `token, countries: Vec<u32>, operator` | | admin; needs a mode | `CountryUnallowed` or `CountryUnrestricted` per code |
| `mode` | `token` | `Option<Mode>` | none | |
| `is_listed` | `token, country: u32` | `bool` (on the current mode's list) | none | |

Countries are ISO 3166-1 numeric codes, for example 840 (United States), 276 (Germany), 250 (France).
The allow list and the block list are stored separately, so switching mode never reinterprets one as the
other.

## Calling from the Stellar CLI

Argument names are the parameter names above. Examples that were run on testnet:

```bash
stellar contract invoke --id $MAX_HOLDERS_ID --source-account admin --network testnet -- \
  set_max_holders --token $TOKEN_ID --max 99 --operator $ADMIN

stellar contract invoke --id $LOCKUP_ID --source-account admin --network testnet -- \
  set_rule --token $TOKEN_ID \
  --rule '{"duration_secs":31536000,"release_at":0,"lock_received":false}' --operator $ADMIN

stellar contract invoke --id $COUNTRY_FILTER_ID --source-account admin --network testnet -- \
  set_mode --token $TOKEN_ID --mode '"Allow"' --operator $ADMIN

stellar contract invoke --id $COUNTRY_FILTER_ID --source-account admin --network testnet -- \
  add_countries --token $TOKEN_ID --countries '[276,250]' --operator $ADMIN

# Read-only call, simulated only:
stellar contract invoke --id $LOCKUP_ID --source-account admin --network testnet --send=no -- \
  rule --token $TOKEN_ID
# {"duration_secs":31536000,"lock_received":false,"release_at":0}
```

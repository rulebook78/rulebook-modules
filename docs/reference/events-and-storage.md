# Events and storage

## Events

Events are published only by successful calls. A rejected mint or transfer reverts, so it leaves no
event; use the [error code](error-codes.md) instead.

| Event | Contract | Topics | Data |
|---|---|---|---|
| `AdminTransferred` | all | `previous_admin`, `new_admin` | |
| `MaxHoldersSet` | max-holders | `token` | `max: u32` |
| `HolderPreset` | max-holders | `token`, `identity` | `balance: i128` |
| `MaxBalanceSet` | max-balance (OpenZeppelin) | `token` | `max: i128` |
| `IdBalancePreset` | max-balance (OpenZeppelin) | `token`, `identity` | `balance: i128` |
| `PresetCompleted` | max-balance (OpenZeppelin) | `token` | |
| `RuleSet` | lockup | `token` | `duration_secs`, `release_at`, `lock_received` |
| `ClassDurationSet` | lockup | `token`, `class` | `duration_secs` |
| `WalletClassSet` | lockup | `token`, `wallet` | `class: Option<Symbol>` |
| `LockPreset` | lockup | `token`, `wallet` | `amount`, `unlock_at` |
| `ModeSet` | country-filter | `token` | `mode` |
| `CountryAllowed` / `CountryUnallowed` | country-filter (OpenZeppelin) | `token` | `country: u32` |
| `CountryRestricted` / `CountryUnrestricted` | country-filter (OpenZeppelin) | `token` | `country: u32` |

The hooks themselves publish no events; the token and compliance contracts publish the transfer events.

## Storage

| Data | Storage type | Key | Written by |
|---|---|---|---|
| Module admin | instance | `Admin` | constructor, `transfer_admin` |
| Compliance address per token | persistent | OpenZeppelin `Compliance(token)` | `set_compliance_address` |
| Identity registry per token | persistent | OpenZeppelin `Registry(token)` | `set_identity_registry_storage` |
| Holder cap | persistent | `Max(token)` | `set_max_holders` |
| Holder count | persistent | `Count(token)` | hooks, presets |
| Identity balance (max-holders) | persistent | `Balance(token, identity)`; removed at zero | hooks, presets |
| Balance cap and identity balances (max-balance) | persistent | OpenZeppelin `max_balance` keys | OpenZeppelin logic |
| Lockup rule | persistent | `Rule(token)` | `set_rule` |
| Class duration | persistent | `ClassDuration(token, class)` | `set_class_duration` |
| Wallet class | persistent | `WalletClass(token, wallet)` | `set_wallet_class`, recovery |
| Lock lots | persistent | `Lots(token, wallet)`; expired lots are dropped on the next write; removed when empty | hooks, `preset_lock` |
| Country mode | persistent | `Mode(token)` | `set_mode` |
| Country lists | persistent | OpenZeppelin `country_allow` / `country_restrict` keys | `add_countries`, `remove_countries` |
| Preset flag | persistent | `PresetCompleted(token)` | `mark_preset_completed` |

Only the admin lives in instance storage, and only admin calls write it. Hooks never write instance
storage, so two transfers of different tokens through the same module do not conflict on the instance
entry when Soroban applies transactions in parallel (CAP-0063). They can still conflict on per-token keys
such as `Count(token)`.

## TTL

Every persistent entry a module reads or writes is extended to 30 days (518,400 ledgers at 5 seconds)
when its TTL falls below 29 days, using OpenZeppelin's `MODULE_EXTEND_AMOUNT` and
`MODULE_TTL_THRESHOLD`. Admin calls extend the instance the same way. Hooks do not extend the instance
yet; see the Wave issue "extend the module instance TTL from the hooks". Since Protocol 23 an archived
entry is restored automatically when a transaction needs it, and the transaction pays the restore fee.

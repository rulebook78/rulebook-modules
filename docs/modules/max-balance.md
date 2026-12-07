# max-balance

Caps the balance that one identity may hold.

> **Not legal advice.** This module is a technical control. Whether it satisfies a law or an offering exemption depends on facts the contract cannot see. Have counsel review your configuration.

## Rule

- The cap is an absolute amount in the token's smallest unit, applied to the sum of all wallets of an identity.
- Mints and standard or delegated transfers that would exceed it are rejected.
- Forced transfers are exempt.
- With no cap configured the cap is zero, so mints are rejected.

The accounting and the check are OpenZeppelin's `max_balance` module logic from `stellar-tokens`. This crate packages it as a deployable contract with admin control. A cap expressed as a percentage of supply is **not** implemented.

## Hooks

`Transferred`, `Created`, `Destroyed`.

## Interface

| Function | Who |
|---|---|
| `__constructor(admin)`, `transfer_admin(new_admin, operator)` | admin |
| `set_compliance_address(token, compliance, operator)` | admin |
| `set_identity_registry_storage(token, irs, operator)` | admin |
| `set_max_balance(token, max, operator)` | admin |
| `preset_id_balance`, `batch_preset_id_balances`, `mark_preset_completed` | admin |
| `get_max_balance`, `get_id_balance`, `is_preset_completed` | anyone |

## Errors

| Code | Meaning |
|---|---|
| 390-392 | Invalid amount or arithmetic (OpenZeppelin) |
| 393 | Balance cap exceeded |
| 395 | Preset phase already closed |
| 396 | Identity registry not set |
| 398 | Compliance address not set |
| 900 | Operator is not the admin |

## Context

Concentration limits are common in fund documents and in some retail-investor rules.

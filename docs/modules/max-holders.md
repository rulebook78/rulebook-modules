# max-holders

Caps the number of identities that hold a token.

> **Not legal advice.** This module is a technical control. Whether it satisfies a law or an offering exemption depends on facts the contract cannot see. Have counsel review your configuration.

## Rule

- A holder is an **identity** in the token's identity registry with a non-zero balance. Several wallets of one identity count once.
- A mint or transfer is rejected when it **raises** the count above the cap. A transfer that empties the sender and adds a new receiver keeps the count and passes.
- Forced and recovery transfers are exempt from the cap but are still counted.
- With no cap configured, every mint and standard transfer is rejected (fail closed).

## Hooks

`Transferred`, `Created`, `Destroyed`. All three are required, or the books drift.

## Interface

| Function | Who | Purpose |
|---|---|---|
| `__constructor(admin)` | deploy | Sets the module admin |
| `set_compliance_address(token, compliance, operator)` | admin | Names the compliance contract allowed to call the hooks for `token` |
| `set_identity_registry_storage(token, irs, operator)` | admin | Registry used to resolve identities |
| `set_max_holders(token, max, operator)` | admin | Sets the cap. Lowering it removes nobody |
| `preset_holder(token, identity, balance, operator)` | admin | Records an existing holder |
| `mark_preset_completed(token, operator)` | admin | Closes the preset phase |
| `max_holders`, `holder_count`, `identity_balance`, `is_preset_completed` | anyone | Reads |
| `transfer_admin(new_admin, operator)` | admin and new admin | Hands over control |

## Errors

| Code | Meaning |
|---|---|
| 900 | Operator is not the admin |
| 901 | No cap configured |
| 902 | Negative preset balance |
| 903 | Preset phase already closed |
| 904 | Books lower than the amount leaving: holders were not preset |
| 910 | Holder cap exceeded |

## Binding to a token that already has holders

Preset every identity's total balance **before** registering the hooks, then call `mark_preset_completed`. A missed holder causes error 904 when they sell.

## Context

Holder limits appear in several regimes, for example the holder-of-record thresholds that private funds in the United States monitor. The right number depends on your structure.

## Limits

If the identity registry later maps a wallet to a different identity, the module's books are not migrated.

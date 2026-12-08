# Error codes

A module rejects an operation by panicking with a contract error. The transaction reverts and emits no
events, so the error code in the failed transaction result is the only record of which rule blocked it.
`rulebook-host` and the simulator map these codes back to rule names.

## Rulebook codes (900-999)

Defined in `contracts/shared/src/lib.rs` (`RulebookError`).

| Code | Name | Raised by | Meaning |
|---|---|---|---|
| 900 | `Unauthorized` | all modules | The `operator` of an admin call is not the module admin |
| 901 | `NotConfigured` | `max-holders`, `lockup`, `country-filter` | No rule set for this token; the module fails closed |
| 902 | `InvalidConfig` | `max-holders`, `lockup` | A preset argument is out of range (negative balance, zero amount, unlock time in the past) |
| 903 | `PresetAlreadyCompleted` | `max-holders`, `lockup` | A preset call after `mark_preset_completed` |
| 904 | `BalanceUnderflow` | `max-holders` | The module's books are lower than the amount leaving an identity: the token had holders that were not preset |
| 905 | `MathOverflow` | `max-holders`, `lockup` | Checked arithmetic overflowed |
| 910 | `MaxHoldersExceeded` | `max-holders` | The operation would raise the holder count above the cap |
| 920 | `TokensLocked` | `lockup` | The amount sent or burned is larger than the wallet's unlocked balance |
| 921 | `TooManyLots` | `lockup` | The receiving wallet already has 100 distinct unlock times |

Codes 930 and up are reserved for new modules (see [Wave issues](../wave-issues.md)).

## OpenZeppelin codes raised through Rulebook modules

`max-balance` and `country-filter` call OpenZeppelin `stellar-tokens` 0.8.0 logic, which raises
`ComplianceModuleError` codes. All module hooks that write state read the compliance address through the
same library.

| Code | Name | Raised by | Meaning |
|---|---|---|---|
| 386 | `CountryNotAllowed` | `country-filter` (Allow mode) | No registered country of the receiver is on the allow list |
| 387 | `CountryRestricted` | `country-filter` (Block mode) | A registered country of the receiver is on the block list |
| 390 | `InvalidAmount` | `max-balance` | Negative amount or cap |
| 391 | `MathOverflow` | `max-balance` | Checked arithmetic overflowed |
| 392 | `MathUnderflow` | `max-balance` | Books lower than the amount leaving: holders were not preset |
| 393 | `MaxBalanceExceeded` | `max-balance` | The receiving identity would hold more than the cap |
| 395 | `PresetAlreadyCompleted` | `max-balance` | A preset call after `mark_preset_completed` |
| 396 | `IdentityRegistryNotSet` | `max-holders`, `max-balance`, `country-filter` | `set_identity_registry_storage` was not called for this token |
| 397 | `BatchSizeMismatch` | `max-balance` | `batch_preset_id_balances` got lists of different lengths |
| 398 | `ComplianceNotSet` | all modules | `set_compliance_address` was not called for this token |

## Other codes you may see

| Code | Where | Meaning |
|---|---|---|
| 321 | identity registry storage | `IdentityNotFound`: a wallet in the operation is not registered |
| Host auth error | Soroban host | A hook that writes state was called by something other than the bound compliance contract, or an admin call lacks the operator's signature |

## Reading a code from a failed transaction

With the Stellar CLI, a simulated call that panics prints `Error(Contract, #910)`. In a transaction
result, the same value appears as the `InvokeHostFunction` failure's contract error.

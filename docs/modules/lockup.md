# lockup

Holding periods on minted and, optionally, received tokens.

> **Not legal advice.** This module is a technical control. Whether it satisfies a law or an offering exemption depends on facts the contract cannot see. Have counsel review your configuration.

## Rule

- Each mint creates a lot on the receiving wallet that unlocks at `max(now + duration, release_at)` (ledger timestamp, seconds).
- With `lock_received`, standard and delegated transfers create lots on the receiver too.
- A wallet can send or have burned only `balance - locked`.
- An investor class assigned to a wallet replaces the default duration.
- Forced transfers take unlocked tokens first, then consume lots. Locks do not follow seized tokens.
- Recovery moves lots and the class to the new wallet.
- A wallet holds at most 100 distinct unlock times. Lots with the same time merge.

OpenZeppelin ships `initial_lockup_period`, which counts ledgers and locks mints only. Use it if that is all you need.

## Hooks

`Transferred`, `Created`, `Destroyed`.

## Interface

| Function | Who | Purpose |
|---|---|---|
| `__constructor(admin)`, `transfer_admin(new_admin, operator)` | admin | Control |
| `set_compliance_address(token, compliance, operator)` | admin | Binding |
| `set_rule(token, Rule { duration_secs, release_at, lock_received }, operator)` | admin | The rule. Existing lots are unchanged |
| `set_class_duration(token, class, duration_secs, operator)` | admin | Class period |
| `set_wallet_class(token, wallet, class, operator)` | admin | Assigns or clears a class |
| `preset_lock(token, wallet, amount, unlock_at, operator)` | admin | Migrates an existing lock |
| `mark_preset_completed(token, operator)` | admin | Closes presets |
| `rule`, `class_duration`, `wallet_class`, `lots`, `locked_amount`, `is_preset_completed` | anyone | Reads |

Investor classes are assigned by the module admin. They are not read from identity claims.

## Errors

| Code | Meaning |
|---|---|
| 900 | Operator is not the admin |
| 901 | No rule configured |
| 902 | Invalid preset |
| 903 | Preset phase already closed |
| 920 | Tokens are still locked |
| 921 | Too many lots on the receiving wallet |

## Context

Holding periods appear in resale restrictions such as those for restricted securities. Periods and exceptions vary; confirm them with counsel.

## Limits

With `lock_received`, anyone who may send tokens to a wallet can use up its lot slots with dust at different timestamps. The holder's existing tokens are unaffected, but further receipts fail with 921 until lots expire.

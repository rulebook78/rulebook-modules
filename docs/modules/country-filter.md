# country-filter

Allows or blocks receivers by the country data in the token's identity registry.

> **Not legal advice.** This module is a technical control. Whether it satisfies a law or an offering exemption depends on facts the contract cannot see. Have counsel review your configuration.

## Rule

- `Allow` mode: the receiver needs **at least one** registered country on the list.
- `Block` mode: **no** registered country of the receiver may be on the list.
- Every country relation counts (residence, citizenship, incorporation, and so on).
- The sender is not checked. Forced and recovery transfers are exempt.
- With no mode configured, mints and standard transfers are rejected.

Countries are ISO 3166-1 numeric codes (for example 840 US, 276 DE, 250 FR). The list logic is OpenZeppelin's `country_allow` and `country_restrict`.

## Hooks

`Transferred`, `Created`. The module keeps no books, so `Destroyed` is unnecessary. Its hooks only read state and therefore accept any caller.

## Interface

| Function | Who |
|---|---|
| `__constructor(admin)`, `transfer_admin(new_admin, operator)` | admin |
| `set_compliance_address(token, compliance, operator)` | admin |
| `set_identity_registry_storage(token, irs, operator)` | admin |
| `set_mode(token, Allow or Block, operator)` | admin |
| `add_countries`, `remove_countries` (current mode's list) | admin |
| `mode`, `is_listed` | anyone |

## Errors

| Code | Meaning |
|---|---|
| 386 | Receiver has no allowed country |
| 387 | Receiver has a restricted country |
| 396 | Identity registry not set |
| 900 | Operator is not the admin |
| 901 | No mode configured |

## Context

Used for offering restrictions and sanctions-driven exclusions. It is not a sanctions screening system: it trusts the registry data.

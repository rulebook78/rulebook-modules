# Costs and fees

Every registered module runs inside every mint, transfer or burn of the token, so the investor (or the
agent) who sends the transaction pays for all of them. Rulebook modules charge no fees of their own; the
only costs are Stellar network fees.

## What drives the cost

| Driver | Where it comes from |
|---|---|
| CPU instructions | Running each module's Wasm and its cross-contract calls to the identity registry |
| Ledger entries read | Per module: its compliance address, its rule, the identities' books, the registry entries it reads |
| Ledger entries written | `max-holders` and `max-balance` update two identity balances and sometimes the holder count; `lockup` writes the receiver's lots when it locks |
| Rent | Each entry a module touches is extended to 30 days when its TTL drops below 29 days |
| Restore fee | Only if an entry was archived (Protocol 23 restores it automatically, and the transaction pays) |

`country-filter` only reads. `lockup` cost grows with the number of live lots on the sender, up to 100.

## Measured: one transfer through all four modules

From `tests/tests/oz_token.rs`, test `transfer_with_four_modules_stays_within_budget`, run on 2026-12-08:
the four modules are loaded as **compiled Wasm** (`stellar contract build --optimize=false`), the token,
compliance contract, identity registry and verifier run **natively** (so their own VM cost is not
counted), the sender holds 500 units minted 31 days earlier and sends 10 to a second investor.

| Resource | Value |
|---|---|
| CPU instructions | 3,651,243 |
| Memory | 1,849,858 bytes |
| Ledger entries read | 42 (all in memory in the test) |
| Ledger entries written | 8 |
| Bytes written | 1,236 |
| Contract events | 168 bytes |
| Persistent entries whose rent was extended | 8 |

Reproduce it:

```bash
stellar contract build --optimize=false
cargo test -p rulebook-integration-tests transfer_with_four_modules -- --nocapture
```

The test fails if the instruction count goes above 60,000,000, as a guard against regressions in the
modules. It is not a fee estimate.

## Turning resources into a fee

The fee of a real transaction is the inclusion fee plus a resource fee computed from the resources above
and the network's current fee settings. Do not hard-code a number: simulate the transaction against your
RPC endpoint (`simulateTransaction` returns `minResourceFee`), or let the Stellar CLI do it, which it does
for every `stellar contract invoke`. The numbers above omit the token stack's own cost, so a real transfer
costs more.

## Worked example: how the books grow

A token with 50 holders, each with one wallet, using all four modules and `lock_received: false`:

| Module | Persistent entries for this token |
|---|---|
| max-holders | 1 cap + 1 count + 50 identity balances = 52 |
| max-balance | 1 cap + 50 identity balances (OpenZeppelin layout) + preset flag if used |
| lockup | 1 rule + at most 50 lot lists (one per wallet with live locks; removed when empty) |
| country-filter | 1 mode + one entry per listed country |
| all | 1 compliance address (+ 1 registry address, except lockup) |

Each entry only pays rent while it exists. Lot lists disappear when all their locks expire and the wallet
next sends or receives, and identity balances disappear when they reach zero in `max-holders`.

## Open work

Per-module measurements, the `lockup` worst case with 100 lots, and a measurement with the whole token
stack as Wasm are planned in the Wave issue "measure the cost of each module alone".

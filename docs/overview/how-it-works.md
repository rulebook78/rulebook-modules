# How Rulebook works

## The SEP-57 stack

A SEP-57 token is not one contract. In the OpenZeppelin implementation it is a small set of contracts:

| Contract | Role |
|---|---|
| RWA token | Holds balances. Calls the identity verifier and the compliance contract on every operation |
| Identity verifier | Confirms that the sender and receiver are registered and hold the required claims |
| Identity registry storage | Maps each wallet to an investor **identity** and stores the identity's country data |
| Compliance | Keeps a list of modules per hook and calls each one |
| Compliance modules | One rule each. Rulebook's four contracts are modules |

There are three hooks: `Created` (mint), `Transferred` (transfer) and `Destroyed` (burn). A module is
registered per hook with `add_module_to(hook, module, operator)` on the compliance contract.

## One transfer, step by step

```
investor ── transfer(from, to, 100) ──▶ RWA token
                                         │ 1. identity verifier: both wallets registered?
                                         │ 2. balances move
                                         │ 3. compliance.transferred(from, to, 100, kind)
                                         ▼
                                     Compliance ──▶ max-holders.on_transfer   (may panic 910)
                                                ──▶ max-balance.on_transfer   (may panic 393)
                                                ──▶ lockup.on_transfer        (may panic 920)
                                                ──▶ country-filter.on_transfer(may panic 386/387)
```

Each module receives:

- an `AccountSnapshot` for the sender and the receiver: the wallet address, its balance **before** the
  operation, and the frozen part of that balance;
- the amount;
- a `TransferKind`: `Standard` (the holder signed), `Delegated` (a spender with an allowance), `Forced`
  (an agent moved tokens, for example a court-ordered seizure) or `Recovery` (an agent moved a lost
  wallet's balance to a new wallet);
- the token address.

If any module panics, the whole transaction reverts: balances do not move and no event is kept. Every
Rulebook rejection uses its own error code, so the failed transaction tells you which rule blocked it.
See [Error codes](../reference/error-codes.md).

## Identities, not wallets

An investor can have several wallets. The identity registry maps each wallet to one identity contract.
`max-holders` and `max-balance` keep their books per identity, so two wallets of the same investor count
as one holder and share one balance cap. `lockup` keeps its lots per wallet, because a lock belongs to
the tokens a wallet received. `country-filter` reads the country data of the receiving wallet's identity.

## One deployment, many tokens

Every piece of module state is keyed by token address. One deployed `max-holders` contract can serve any
number of tokens, each with its own cap, compliance contract and identity registry. The module admin
configures each token separately.

## Fail closed

A module that has not been configured for a token rejects every operation it sees for that token with
`NotConfigured` (901), or with OpenZeppelin's default (a `max-balance` cap of zero rejects every mint).
Configure a module fully **before** registering it on the token's hooks.

## Privileged transfers

| Module | `Forced` | `Recovery` |
|---|---|---|
| `max-holders` | Not blocked, still counted | Not blocked, still counted |
| `max-balance` | Not blocked, still counted (OpenZeppelin logic) | Not blocked, still counted |
| `lockup` | Not blocked; locks on the seized amount are consumed | Not blocked; locks and the investor class move to the new wallet |
| `country-filter` | Not checked | Not checked |

Burns are never blocked by `max-holders`, `max-balance` or `country-filter`. `lockup` blocks burning
locked tokens.

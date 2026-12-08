# Rulebook

Rulebook is a set of ready-made compliance modules for SEP-57 permissioned tokens on Stellar, plus a
simulator that runs plain YAML scenarios against the compiled modules before anything is deployed.

> **Not legal advice. Not audited.** The modules are technical controls. They do not make an offering
> compliant, and they have not had an independent security review. Use testnet and local networks until
> you have had your own legal and security review.

## The problem

Real-world assets on Stellar passed **$5 billion in early November 2026**, and Stellar held **12.7% of all
tokenized real-world assets**, up from 4.9% a year earlier ([Stellar Q3 2026 update](https://stellar.org/blog/foundation-news/q3-2026-the-rail-put-to-work)).
Most of those assets are regulated securities and fund shares. Their issuers must enforce rules on every
transfer: who may hold the token, how many holders there may be, how much one investor may own, and when
newly issued units may be sold.

Classic Stellar assets enforce issuer controls at the account level (authorization, freeze, clawback).
They cannot run custom logic on each transfer. [SEP-57](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0057.md)
brings the T-REX (ERC-3643) model to Soroban: a token consults a **compliance contract** on every mint,
transfer and burn, and the compliance contract calls **compliance modules**. A module rejects an operation
by panicking, which reverts the whole transaction.

OpenZeppelin's Stellar Contracts library implements SEP-57 and, since v0.8.0, ships seven module ports
from T-REX ([release notes](https://github.com/OpenZeppelin/stellar-contracts/releases/tag/v0.8.0)).
Rulebook builds on that library. It adds:

| What | Why it is not in OpenZeppelin 0.8.0 |
|---|---|
| `max-holders` | No holder-count module exists. Rulebook counts holders per identity, not per wallet |
| `lockup` with dates, investor classes and locks on received tokens | OpenZeppelin's `initial_lockup_period` counts ledgers and locks mints only |
| `country-filter` with an allow or block mode in one contract | OpenZeppelin ships separate allow and restrict modules |
| One error code per rejection reason | Reverted transactions emit no events, so the error code is the only signal |
| A scenario simulator | Lets an issuer or reviewer see, step by step, which rule blocks which operation |

Where OpenZeppelin already has the logic (`max_balance`, `country_allow`, `country_restrict`), Rulebook
wraps it in a deployable contract instead of rewriting it.

## What is in the box

| Repository | Contents |
|---|---|
| [`rulebook-modules`](https://github.com/rulebook78/rulebook-modules) | Four Soroban module contracts, integration tests against an OpenZeppelin SEP-57 token, the `rulebook-host` scenario runner, a testnet deploy script, and these docs |
| [`rulebook-simulator`](https://github.com/rulebook78/rulebook-simulator) | The `rulebook` CLI: reads YAML scenarios, runs them through `rulebook-host`, prints a Markdown or JSON report |

## What works today

- Four modules: [`max-holders`](modules/max-holders.md), [`max-balance`](modules/max-balance.md),
  [`lockup`](modules/lockup.md) and [`country-filter`](modules/country-filter.md).
- Integration tests that load the compiled Wasm of all four modules into a local Soroban environment with
  an OpenZeppelin SEP-57 token, compliance contract and identity registry.
- A scenario simulator with Markdown and JSON reports and CI-friendly exit codes.
- A deploy script that deploys and configures all four modules on testnet. It was run on testnet on
  2026-12-08 with `BIND=0`; see [Deploying to testnet](developer/deployment.md).

## Current limits

- No module has been bound to a real SEP-57 token on testnet yet. That run is a planned Wave issue.
- The test token stack (`testkit/`) uses an identity verifier that does not check claims.
- The simulator mocks all authorizations and uses synthetic investors. It shows what the configured rules
  do, not whether a deployment is configured the same way.
- No release has been tagged and the crates are not published.

## Where to go next

- Issuing a token: [Issuers and tokenization platforms](guides/issuer.md)
- Reviewing a rule set: [Compliance reviewers](guides/compliance-reviewer.md)
- Writing or changing a module: [Contract developers](guides/developer.md)
- Everything callable: [Contract interface](reference/contracts.md)

# Security policy

## Status

These contracts are **pre-1.0 and have not been audited**. Do not use them to control real assets without
an independent security review and your own legal review. Only testnet and local deployments exist.

## Reporting a vulnerability

Report privately through GitHub: open the repository's **Security** tab and choose **Report a
vulnerability**. Do not open a public issue or pull request for a vulnerability.

Include:

- the affected module and commit;
- what an attacker can do, and under which configuration;
- a failing test or the steps to reproduce, if you have them.

The maintainers acknowledge reports on the private advisory and coordinate a fix and disclosure there.

## In scope

- The module contracts in `contracts/` and the shared helpers in `contracts/shared`.
- Authorization of admin calls and hooks; bookkeeping that can drift; ways to block or bypass a rule;
  storage growth or TTL problems that make a module unusable.
- `scripts/deploy-testnet.sh` when it could deploy to the wrong network or leak a key.

## Out of scope

- `testkit/`, `tests/` and `simulator-host/`: test-only code that is never deployed (its identity verifier
  deliberately does not check claims).
- OpenZeppelin Stellar Contracts itself: report to OpenZeppelin. Rulebook pins `stellar-tokens` 0.8.0.
- Whether a configuration satisfies a law or an offering exemption.

## Supported versions

Only the latest `main`. No release has been tagged yet.

## Known design limits

- One admin controls a module deployment for every token that uses it. Deploy your own instances and use
  a multisig or smart account as admin.
- A module registered on only some of its hooks keeps wrong books.
- With `lock_received`, a sender can use up a receiver's 100 lock slots with dust at different times;
  the receiver's existing tokens are not affected.

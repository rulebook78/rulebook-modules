# Deploying to testnet

> Testnet and local networks only. The script refuses any other network. Rulebook has not been audited.

## Prerequisites

- Stellar CLI 27.1.0 and the Wasm built (`stellar contract build`), or let the script build it.
- A funded testnet identity: `stellar keys generate admin --network testnet --fund`.
- A SEP-57 token stack on the same network: token, compliance contract, identity registry storage. The
  OpenZeppelin `examples/rwa` README in stellar-contracts v0.8.0 deploys one with the Stellar CLI.

## Run

```bash
STELLAR_ACCOUNT=admin \
TOKEN_ID=C...TOKEN COMPLIANCE_ID=C...COMPLIANCE IRS_ID=C...REGISTRY \
  bash scripts/deploy-testnet.sh > rulebook.env
source rulebook.env
echo "$MAX_HOLDERS_ID $MAX_BALANCE_ID $LOCKUP_ID $COUNTRY_FILTER_ID"
```

For each module in `MODULES` the script:

1. deploys the Wasm with `--admin` set to the address of `STELLAR_ACCOUNT`;
2. calls `set_compliance_address`, then `set_identity_registry_storage` (all but `lockup`);
3. sets the rule from the environment ([Configuration](configuration.md));
4. with `BIND=1`, calls `add_module_to` on the compliance contract for each hook the module lists.

Progress and transaction links go to stderr; the `NAME_ID=C...` lines go to stdout.

## Verify

```bash
stellar contract invoke --id $MAX_HOLDERS_ID --source-account admin --network testnet --send=no -- \
  max_holders --token $TOKEN_ID
stellar contract invoke --id $COMPLIANCE_ID --source-account admin --network testnet --send=no -- \
  get_modules_for_hook --hook '"Transferred"'
```

## Recorded run (2026-12-08)

The script was run on testnet with Stellar CLI 27.1.0, a Friendbot-funded key generated for the run and
deleted afterwards, `BIND=0`, `BUILD=0` (Wasm built with `stellar contract build --optimize=false`) and
`COUNTRIES='[276,250]'`. No SEP-57 stack was deployed, so `TOKEN_ID` was the testnet native asset
contract and `COMPLIANCE_ID` and `IRS_ID` were the admin's account address. The run therefore proves
deployment, constructor arguments and the CLI encoding of every configuration call (`Rule` struct,
`Mode` enum, `Vec<u32>`, `i128`); it does not prove hook registration or enforcement on a live token.

| Module | Contract | Configuration transaction |
|---|---|---|
| max-holders | [`CAOPTODZWMX7ZGH2V4GUG5QBSO3IQIXGG2IYVUZBRCKX7XJ25RGXS56P`](https://stellar.expert/explorer/testnet/contract/CAOPTODZWMX7ZGH2V4GUG5QBSO3IQIXGG2IYVUZBRCKX7XJ25RGXS56P) | [`set_max_holders` 99](https://stellar.expert/explorer/testnet/tx/b649e200ff8a243a27edd1483f5dcb2a8640d9f45dd7e597467a09231f124312) |
| max-balance | [`CAF6BPKSBXILR4PNWSM3CUBDY6UP7IPKI3QM3YPP4A7VXHKMNYUV55TQ`](https://stellar.expert/explorer/testnet/contract/CAF6BPKSBXILR4PNWSM3CUBDY6UP7IPKI3QM3YPP4A7VXHKMNYUV55TQ) | [`set_max_balance` 10000000000](https://stellar.expert/explorer/testnet/tx/eb3adaf963d3b4c859b3c3affd9f193d19d289daf0bf0ce972c1e846bce08998) |
| lockup | [`CBPPEMK5H22CAUEFJ747GEVMMVEXQDXS6K6LWA5ATMFXSP5IWUGZYIJL`](https://stellar.expert/explorer/testnet/contract/CBPPEMK5H22CAUEFJ747GEVMMVEXQDXS6K6LWA5ATMFXSP5IWUGZYIJL) | [`set_rule` 365 days](https://stellar.expert/explorer/testnet/tx/b248ffaa64728c98b8a00cfe496fef7881c6eb27a4d85fe65e1c03e13775f50a) |
| country-filter | [`CDLPBZ3S66RVDIOOOER4OMGRQV22MYB722NQCQSLGYSXKW6WQGZJPIFK`](https://stellar.expert/explorer/testnet/contract/CDLPBZ3S66RVDIOOOER4OMGRQV22MYB722NQCQSLGYSXKW6WQGZJPIFK) | [`set_mode` Allow](https://stellar.expert/explorer/testnet/tx/c6dfd5ce92ac1f1b4e2b59a559a787f1c32fda25cd9aa2e3043c1ca45cb0e936), [`add_countries` 276, 250](https://stellar.expert/explorer/testnet/tx/0c2236a980931ed6d9faee5a32fad339f4f0a77132dc1a91bd56abe03a266fa5) |

Read-back after the run: `max_holders` returned `99`; `rule` returned
`{"duration_secs":31536000,"lock_received":false,"release_at":0}`.

These contracts are configured for a placeholder token and are not usable for a real token. Testnet is
reset periodically, so the links may stop working. Binding the modules to a real SEP-57 token on testnet
is tracked as a Wave issue.

## Mainnet

There is no mainnet deployment and the script will not create one. Before any mainnet use: an independent
audit, a multisig or smart-account admin, and your own review of every configuration value.

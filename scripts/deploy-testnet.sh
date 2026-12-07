#!/usr/bin/env bash
# Builds the modules, deploys them to Stellar testnet and binds them to an
# existing SEP-57 token. Testnet only.
#
# Required environment:
#   STELLAR_ACCOUNT    identity known to `stellar keys` that pays and administers
#   TOKEN_ID           your RWA token contract (C...)
#   COMPLIANCE_ID      the token's compliance contract (C...)
#   IRS_ID             the token's identity registry storage contract (C...)
#
# STELLAR_ACCOUNT must also be allowed to call add_module_to on the compliance
# contract. The argument names of that call follow OpenZeppelin's trait.
set -euo pipefail

: "${STELLAR_ACCOUNT:?}" "${TOKEN_ID:?}" "${COMPLIANCE_ID:?}" "${IRS_ID:?}"
MAX_HOLDERS="${MAX_HOLDERS:-99}"
NETWORK=testnet

cd "$(dirname "$0")/.."
stellar contract build

ADMIN="$(stellar keys address "$STELLAR_ACCOUNT")"
WASM=target/wasm32v1-none/release

invoke() {
  local id="$1"
  shift
  stellar contract invoke --id "$id" --source-account "$STELLAR_ACCOUNT" \
    --network "$NETWORK" -- "$@"
}

MODULE="$(stellar contract deploy --wasm "$WASM/rulebook_max_holders.wasm" \
  --source-account "$STELLAR_ACCOUNT" --network "$NETWORK" -- --admin "$ADMIN")"
echo "max-holders: $MODULE"

invoke "$MODULE" set_compliance_address --token "$TOKEN_ID" \
  --compliance "$COMPLIANCE_ID" --operator "$ADMIN"
invoke "$MODULE" set_identity_registry_storage --token "$TOKEN_ID" \
  --irs "$IRS_ID" --operator "$ADMIN"
invoke "$MODULE" set_max_holders --token "$TOKEN_ID" --max "$MAX_HOLDERS" \
  --operator "$ADMIN"

for hook in Transferred Created Destroyed; do
  invoke "$COMPLIANCE_ID" add_module_to --hook "\"$hook\"" \
    --module "$MODULE" --operator "$ADMIN"
done
echo "bound max-holders to $TOKEN_ID"

#!/usr/bin/env bash
# Deploys the Rulebook modules to Stellar testnet (or a local network),
# configures each one for an existing SEP-57 token and, unless BIND=0,
# registers it on the token's compliance contract.
#
# Required environment:
#   STELLAR_ACCOUNT  identity known to `stellar keys`; it pays, becomes the
#                    module admin and, when BIND=1, must be allowed to call
#                    add_module_to on the compliance contract
#   TOKEN_ID         your RWA token contract (C...)
#   COMPLIANCE_ID    the token's compliance contract (C...)
#   IRS_ID           the token's identity registry storage contract (C...)
#
# Optional environment (defaults in brackets):
#   STELLAR_NETWORK  testnet | local | futurenet [testnet]; mainnet is refused
#   MODULES          modules to deploy, in order
#                    [max-holders max-balance lockup country-filter]
#   MAX_HOLDERS      holder cap [99]
#   MAX_BALANCE      balance cap per identity, in base units [10000000000]
#   LOCKUP_DAYS      lockup period in days [365]
#   LOCK_RECEIVED    also lock tokens received by transfer: true | false [false]
#   COUNTRY_MODE     Allow | Block [Allow]
#   COUNTRIES        JSON array of ISO 3166-1 numeric codes [[840]]
#   BIND             1 registers each module on its hooks, 0 skips it [1]
#   BUILD            1 runs `stellar contract build` first, 0 skips it [1]
#
# Prints one `NAME_ID=C...` line per module, so the output can be sourced.
set -euo pipefail

: "${STELLAR_ACCOUNT:?set STELLAR_ACCOUNT}" "${TOKEN_ID:?set TOKEN_ID}"
: "${COMPLIANCE_ID:?set COMPLIANCE_ID}" "${IRS_ID:?set IRS_ID}"
NETWORK="${STELLAR_NETWORK:-testnet}"
MODULES="${MODULES:-max-holders max-balance lockup country-filter}"
MAX_HOLDERS="${MAX_HOLDERS:-99}"
MAX_BALANCE="${MAX_BALANCE:-10000000000}"
LOCKUP_DAYS="${LOCKUP_DAYS:-365}"
LOCK_RECEIVED="${LOCK_RECEIVED:-false}"
COUNTRY_MODE="${COUNTRY_MODE:-Allow}"
COUNTRIES="${COUNTRIES:-[840]}"
BIND="${BIND:-1}"
BUILD="${BUILD:-1}"

case "$NETWORK" in
  testnet | local | futurenet) ;;
  *)
    echo "refusing to deploy to '$NETWORK': testnet, local or futurenet only" >&2
    exit 2
    ;;
esac

cd "$(dirname "$0")/.."
if [ "$BUILD" = 1 ]; then
  stellar contract build >&2
fi
WASM="${CARGO_TARGET_DIR:-target}/wasm32v1-none/release"
ADMIN="$(stellar keys address "$STELLAR_ACCOUNT")"

invoke() {
  local id="$1"
  shift
  stellar contract invoke --id "$id" --source-account "$STELLAR_ACCOUNT" \
    --network "$NETWORK" -- "$@" >&2
}

deploy() {
  stellar contract deploy --wasm "$WASM/$1.wasm" \
    --source-account "$STELLAR_ACCOUNT" --network "$NETWORK" -- --admin "$ADMIN"
}

bind() {
  local module="$1"
  shift
  [ "$BIND" = 1 ] || return 0
  for hook in "$@"; do
    invoke "$COMPLIANCE_ID" add_module_to --hook "\"$hook\"" \
      --module "$module" --operator "$ADMIN"
  done
}

for name in $MODULES; do
  crate="rulebook_${name//-/_}"
  id="$(deploy "$crate")"
  invoke "$id" set_compliance_address --token "$TOKEN_ID" \
    --compliance "$COMPLIANCE_ID" --operator "$ADMIN"
  case "$name" in
    max-holders)
      invoke "$id" set_identity_registry_storage --token "$TOKEN_ID" --irs "$IRS_ID" --operator "$ADMIN"
      invoke "$id" set_max_holders --token "$TOKEN_ID" --max "$MAX_HOLDERS" --operator "$ADMIN"
      bind "$id" Transferred Created Destroyed
      ;;
    max-balance)
      invoke "$id" set_identity_registry_storage --token "$TOKEN_ID" --irs "$IRS_ID" --operator "$ADMIN"
      invoke "$id" set_max_balance --token "$TOKEN_ID" --max "$MAX_BALANCE" --operator "$ADMIN"
      bind "$id" Transferred Created Destroyed
      ;;
    lockup)
      rule="{\"duration_secs\":$((LOCKUP_DAYS * 86400)),\"release_at\":0,\"lock_received\":$LOCK_RECEIVED}"
      invoke "$id" set_rule --token "$TOKEN_ID" --rule "$rule" --operator "$ADMIN"
      bind "$id" Transferred Created Destroyed
      ;;
    country-filter)
      invoke "$id" set_identity_registry_storage --token "$TOKEN_ID" --irs "$IRS_ID" --operator "$ADMIN"
      invoke "$id" set_mode --token "$TOKEN_ID" --mode "\"$COUNTRY_MODE\"" --operator "$ADMIN"
      invoke "$id" add_countries --token "$TOKEN_ID" --countries "$COUNTRIES" --operator "$ADMIN"
      bind "$id" Transferred Created
      ;;
    *)
      echo "unknown module '$name'" >&2
      exit 2
      ;;
  esac
  var="$(echo "${name//-/_}" | tr '[:lower:]' '[:upper:]')_ID"
  echo "$var=$id"
done
[ "$BIND" = 1 ] && echo "bound to compliance $COMPLIANCE_ID for token $TOKEN_ID" >&2
exit 0

#!/usr/bin/env bash
# Helpers to drive the regtest node started by docker compose.
#
#   ./scripts/regtest.sh setup        create a wallet and mine 101 blocks (coinbase maturity)
#   ./scripts/regtest.sh mine [N]     mine N blocks (default 1)
#   ./scripts/regtest.sh send [N]     create N transactions to fresh addresses, then mine a block
#   ./scripts/regtest.sh reorg [N]    replace the last N blocks with N+1 new ones (default 2)
#   ./scripts/regtest.sh cli ...      any bitcoin-cli command
set -euo pipefail

cli() {
  docker compose exec -T bitcoind bitcoin-cli -regtest -rpcuser=blockbatch -rpcpassword=blockbatch "$@"
}

mine() {
  local address
  address=$(cli getnewaddress)
  cli generatetoaddress "${1:-1}" "$address" > /dev/null
  echo "tip: $(cli getblockcount)"
}

case "${1:-}" in
  setup)
    cli createwallet dev > /dev/null 2>&1 || cli loadwallet dev > /dev/null 2>&1 || true
    mine 101
    ;;
  mine)
    mine "${2:-1}"
    ;;
  send)
    for _ in $(seq 1 "${2:-5}"); do
      cli sendtoaddress "$(cli getnewaddress)" 0.1 > /dev/null
    done
    mine 1
    ;;
  reorg)
    depth="${2:-2}"
    height=$(cli getblockcount)
    fork=$((height - depth + 1))
    echo "invalidating blocks from height $fork (tip was $height)"
    cli invalidateblock "$(cli getblockhash "$fork")"
    mine $((depth + 1))
    ;;
  cli)
    shift
    cli "$@"
    ;;
  *)
    sed -n '2,9p' "$0"
    exit 1
    ;;
esac

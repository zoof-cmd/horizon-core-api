#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="net" HCA_DEFAULT_TEST_DIR="/tmp/hca-net"
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" wait 80 >/dev/null
messages="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: pong=42' <<< "$messages" || { echo "FAIL: client did not receive pong=42: $messages"; exit 1; }
echo 'PASS: typed ping=41 received typed pong=42 on client'
echo "PASS: network test ($version)"

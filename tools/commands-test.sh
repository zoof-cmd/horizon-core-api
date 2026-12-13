#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=commands HCA_DEFAULT_TEST_DIR=/tmp/hca-commands
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

out="$("$ctl" command 'hca_ping 5' 2>&1 || true)"
grep -Fq 'pong 6' <<< "$out" || fail "expected pong 6, got: $out"
echo 'PASS: hca_ping 5 returned pong 6'
bad="$("$ctl" command 'hca_ping not_an_integer' 2>&1 || true)"
grep -Ei -q 'error|invalid|incorrect|expected' <<< "$bad" || fail "expected integer argument error, got: $bad"
echo 'PASS: non-integer argument rejected'
echo "PASS: commands test ($version)"

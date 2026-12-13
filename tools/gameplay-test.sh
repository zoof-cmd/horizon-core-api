#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=gameplay HCA_DEFAULT_TEST_DIR=/tmp/hca-gameplay
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" wait 30 >/dev/null
first="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: saveddata visits=1' <<< "$first" || fail "expected saveddata visits=1, got: $first"
echo 'PASS: saveddata initialized'
rule="$("$ctl" command 'gamerule hca_consumer:game_test_enabled' 2>&1 || true)"
grep -Fq 'true' <<< "$rule" || fail "expected custom gamerule true, got: $rule"
echo 'PASS: custom gamerule default is true'
"$ctl" quit >/dev/null
pid="$(jq -r '.launch.pid' "$t/launch.json")"
for _ in {1..60}; do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
kill -0 "$pid" 2>/dev/null && fail "expected process $pid to exit after quit"
hca_launch --world HcaTest --wait --offscreen --no-pause
"$ctl" wait 30 >/dev/null
second="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: saveddata visits=2' <<< "$second" || fail "expected restored saveddata visits=2, got: $second"
echo 'PASS: saveddata persisted across restart'
echo "PASS: gameplay test ($version)"

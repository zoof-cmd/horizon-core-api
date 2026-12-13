#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=lifecycle HCA_DEFAULT_TEST_DIR=/tmp/hca-lifecycle
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

for event in starting started; do
    grep -Fq "hca_lifecycle: $event" "$t/ctl.log" || fail "$event event missing"
    echo "PASS: server $event"
done
"$ctl" quit >/dev/null
pid="$(jq -r '.launch.pid' "$t/launch.json")"
for _ in {1..60}; do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
kill -0 "$pid" 2>/dev/null && fail 'game did not exit after quit'
for event in stopping stopped; do
    grep -Fq "hca_lifecycle: $event" "$t/ctl.log" || fail "$event event missing"
    echo "PASS: server $event"
done
echo "PASS: lifecycle test ($version)"

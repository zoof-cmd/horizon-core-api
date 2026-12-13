#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="reload" HCA_DEFAULT_TEST_DIR="/tmp/hca-reload"
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" wait 40 >/dev/null
before="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: reload=1 greeting=Hello from the data pack' <<< "$before" || {
    echo "FAIL: initial greeting not loaded: $before"; exit 1;
}
echo 'PASS: greeting loaded from packaged data on join'
"$ctl" command 'reload' >/dev/null
"$ctl" wait 100 >/dev/null
after="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: reload=2 greeting=Hello from the data pack' <<< "$after" || {
    echo "FAIL: reload listener did not publish greeting again: $after"; exit 1;
}
echo 'PASS: reload listener read and published the greeting again'
echo "PASS: reload test ($version)"

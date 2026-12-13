#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="attach" HCA_DEFAULT_TEST_DIR="/tmp/hca-attach"
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" wait 30 >/dev/null
first="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: saved logins=1' <<< "$first" || fail "first login not reported: $first"
echo 'PASS: first login saved as 1'
"$ctl" quit >/dev/null
pid="$(jq -r ".launch.pid" "$t/launch.json")"
for _ in {1..60}; do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
kill -0 "$pid" 2>/dev/null && fail "game did not exit after quit"
"$ctl" launch --world HcaTest --wait --offscreen --no-pause \
    --resources "$launcher/resources/$version" > "$t/relaunch.json"
"$ctl" wait 30 >/dev/null
second="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: saved logins=2' <<< "$second" || fail "relogin did not load count: $second"
echo 'PASS: saved count restored and incremented to 2'
echo "PASS: attachment test ($version)"

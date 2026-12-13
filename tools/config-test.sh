#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=config HCA_DEFAULT_TEST_DIR=/tmp/hca-config
hca_setup "${1:-}"
hca_build
mkdir -p "$t/home/config"
printf 'probe = 17\n' > "$t/home/config/hca_consumer-server.toml"
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" wait 60 >/dev/null
out="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: config client server_probe=17' <<< "$out" || fail "expected client server_probe=17, got: $out"
echo 'PASS: integrated client reads server config'
printf 'probe = 29\n' > "$t/home/config/hca_consumer-server.toml"
"$ctl" wait 100 >/dev/null
out="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: config client server_probe=29' <<< "$out" || fail "expected reloaded client server_probe=29, got: $out"
echo 'PASS: integrated client sees reloaded server config'
echo "PASS: integrated config test ($version); remote synchronization not exercised"

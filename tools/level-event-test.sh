#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=level-event HCA_DEFAULT_TEST_DIR=/tmp/hca-level-event
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'tp @p 160.5 150 160.5' >/dev/null
"$ctl" command 'setblock 160 150 160 minecraft:stone' >/dev/null
"$ctl" command 'execute if block 160 150 160 minecraft:stone run say hca_event_stone_before' >/dev/null
"$ctl" command 'tag @p add hca_level_event_test' >/dev/null
"$ctl" wait 200 >/dev/null
out="$("$ctl" messages 200)"
grep -Fq 'hca_event_stone_before' <<< "$out" || fail 'vanilla stone setup control failed'
grep -Fq 'hca_consumer: level_event id=2000 all=true except=true none=true effect=true invalid=false invalid_except=false' <<< "$out" || fail "event return contract failed: $out"
"$ctl" command 'tag @p remove hca_level_event_test' >/dev/null
"$ctl" command 'execute if block 160 150 160 minecraft:stone run say hca_event_stone_after' >/dev/null
"$ctl" command 'setblock 160 150 160 minecraft:air' >/dev/null
"$ctl" command 'execute if block 160 150 160 minecraft:air run say hca_event_air_control' >/dev/null
"$ctl" wait 10 >/dev/null
out="$("$ctl" messages 200)"
grep -Fq 'hca_event_stone_after' <<< "$out" || fail 'level event unexpectedly removed the block'
grep -Fq 'hca_event_air_control' <<< "$out" || fail 'vanilla air control failed'
echo 'PASS: event acceptance and invalid state rejection; vanilla block controls'
echo 'NOTE: client receipt and player exclusion are not observed by this test'
echo "PASS: level event test ($version)"

#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=interact HCA_DEFAULT_TEST_DIR=/tmp/hca-interact
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'setblock 169 150 165 minecraft:emerald_block' >/dev/null
"$ctl" command 'setblock 169 150 166 minecraft:stone' >/dev/null
"$ctl" command 'setblock 169 150 167 minecraft:chest' >/dev/null
"$ctl" wait 10 >/dev/null
"$ctl" look-at-block 169 150 165 >/dev/null
"$ctl" mouse left click >/dev/null
"$ctl" wait 10 >/dev/null
"$ctl" block 169 150 165 | grep -Fq 'minecraft:emerald_block' || fail 'protected emerald block was destroyed'
echo 'PASS: protected emerald block remains'
"$ctl" break 169 150 166 >/dev/null || fail 'stone break action failed'
"$ctl" block 169 150 166 | grep -Fq 'minecraft:air' || fail 'stone block remains'
echo 'PASS: ordinary stone was broken'
"$ctl" interact 169 150 167 >/dev/null
"$ctl" wait 10 >/dev/null
"$ctl" screen | jq -e '.screen == "playing"' >/dev/null || fail "chest opened: $("$ctl" screen)"
echo 'PASS: SUCCESS prevented chest opening'
echo "PASS: interaction test ($version)"

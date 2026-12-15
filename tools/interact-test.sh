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
"$ctl" command 'summon minecraft:pig 169.5 150 164.5 {NoAI:1b,Tags:["hca_vanilla_control"]}' >/dev/null
"$ctl" wait 10 >/dev/null
pig="$("$ctl" entities 8 pig | jq -r '[.entities[] | select(.health > 0)][0].id // empty')"
[[ "$pig" =~ ^[0-9]+$ ]] || fail 'control pig missing'
"$ctl" interact-entity "$pig" >/dev/null
"$ctl" wait 10 >/dev/null
if "$ctl" messages 200 | grep -Fq 'hca_entity_click:'; then fail 'pig triggered sheep listener'; fi
"$ctl" command 'kill @e[tag=hca_vanilla_control]' >/dev/null
"$ctl" command 'summon minecraft:sheep 169.5 150 164.5 {NoAI:1b,Tags:["hca_click_target"]}' >/dev/null
"$ctl" wait 10 >/dev/null
sheep="$("$ctl" entities 8 sheep | jq -r '[.entities[] | select(.health > 0)][0].id // empty')"
[[ "$sheep" =~ ^[0-9]+$ ]] || fail 'target sheep missing'
"$ctl" interact-entity "$sheep" >/dev/null
hca_wait_message 'hca_entity_click: sheep player=unknown' || fail 'optional player callback did not fire'
echo 'PASS: sheep callback reports unknown player; pig is unaffected'
echo "PASS: interaction test ($version)"

#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=damage HCA_DEFAULT_TEST_DIR=/tmp/hca-damage
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

for mob in pig cow; do
    "$ctl" command "summon minecraft:$mob ~ ~ ~2 {NoAI:1b,Tags:[\"hca_damage_$mob\"]}" >/dev/null
    "$ctl" command "damage @e[tag=hca_damage_$mob,limit=1] 4 minecraft:generic" >/dev/null
done
"$ctl" wait 10 >/dev/null
pig="$("$ctl" command 'data get entity @e[tag=hca_damage_pig,limit=1] Health')"
cow="$("$ctl" command 'data get entity @e[tag=hca_damage_cow,limit=1] Health')"
grep -Fq 'data: 9.0f' <<< "$pig" || fail "pig damage was not capped: $pig"
echo 'PASS: pre listener capped pig damage to 1'
grep -Fq 'data: 6.0f' <<< "$cow" || fail "control cow took unexpected damage: $cow"
echo 'PASS: cow took the full 4 damage'
grep -Fq 'hca_damage: pig pre capped=1' "$t/ctl.log" || fail 'pig pre event missing'
grep -Fq 'hca_damage: pig post health_damage=1' "$t/ctl.log" || fail 'pig post event missing or incorrect'
echo 'PASS: pre and post damage events observed'
echo "PASS: damage test ($version)"

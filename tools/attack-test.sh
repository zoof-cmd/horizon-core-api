#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="attack" HCA_DEFAULT_TEST_DIR="/tmp/hca-attack"
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'summon minecraft:armor_stand 169.5 150 165.5 {NoGravity:1b,Tags:["hca_protected"]}' >/dev/null
"$ctl" wait 10 >/dev/null
"$ctl" look-at 169.5 150.9 165.5 >/dev/null
for _ in 1 2 3; do "$ctl" attack >/dev/null; "$ctl" wait 12 >/dev/null; done
stand="$("$ctl" command 'data get entity @e[tag=hca_protected,limit=1]')"
grep -q 'data:' <<< "$stand" || fail "protected armor stand missing: $stand"
echo 'PASS: protected armor stand survived repeated attacks'
"$ctl" command 'kill @e[tag=hca_protected]' >/dev/null
"$ctl" wait 30 >/dev/null
"$ctl" command 'summon minecraft:pig 169.5 150 165.5 {NoAI:1b,Tags:["hca_pig_target"]}' >/dev/null
"$ctl" wait 10 >/dev/null
id="$("$ctl" entities 6 pig | jq -r '[.entities[] | select(.health > 0)][0].id // empty')"
[[ "$id" =~ ^[0-9]+$ ]] || fail 'pig missing'
"$ctl" look-at-entity "$id" >/dev/null
"$ctl" attack "$id" >/dev/null
"$ctl" wait 5 >/dev/null
pig="$("$ctl" command 'data get entity @e[tag=hca_pig_target,limit=1] Health')"
grep -Fq 'data: 9.0f' <<< "$pig" || fail "pig health did not fall: $pig"
echo 'PASS: pig took damage'
"$ctl" command 'kill @e[tag=hca_pig_target]' >/dev/null
"$ctl" wait 40 >/dev/null
"$ctl" command 'summon minecraft:armor_stand 169.5 150 165.5 {NoGravity:1b,Tags:["hca_allow"]}' >/dev/null
"$ctl" wait 10 >/dev/null
allowed_before="$("$ctl" command "data get entity @e[tag=hca_allow,limit=1]")"
grep -q "data:" <<< "$allowed_before" || fail "allowed armor stand was not spawned: $allowed_before"
"$ctl" wait 10 >/dev/null
"$ctl" look-at 169.5 150.9 165.5 >/dev/null
for _ in 1 2 3; do "$ctl" attack >/dev/null; "$ctl" wait 12 >/dev/null; done
stand="$("$ctl" command 'data get entity @e[tag=hca_allow,limit=1]' || true)"
if grep -q 'data:' <<< "$stand"; then fail "allowed armor stand survived: $stand"; fi
echo 'PASS: receiving-cancelled listener allowed tagged stand to break'
echo "PASS: attack test ($version)"

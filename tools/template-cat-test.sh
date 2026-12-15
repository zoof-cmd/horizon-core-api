#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=template-cat HCA_DEFAULT_TEST_DIR=/tmp/hca-template-cat
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'summon hca_consumer:probe_cat 169.5 150 165.5 {Tags:["hca_template_cat"]}' >/dev/null
"$ctl" command 'summon minecraft:cat 169.5 150 167.5 {NoAI:1b,Tags:["hca_vanilla_cat"]}' >/dev/null
"$ctl" wait 160 >/dev/null
cats="$("$ctl" entities 20 hca_consumer:probe_cat)"
echo "DIAG: template cats: $cats"
echo "DIAG: cat NoAI: $("$ctl" command 'data get entity @e[tag=hca_template_cat,limit=1] NoAI' 2>&1 || true)"
echo "DIAG: goal and other messages: $("$ctl" messages 200 2>&1 || true)"
jq -e 'any(.entities[]; .pos[0] > 172.0)' <<< "$cats" >/dev/null || fail "custom goal did not move cat toward target: $cats"
control="$("$ctl" entities 20 minecraft:cat)"
echo "DIAG: vanilla cats: $control"
jq -e 'any(.entities[]; (.pos[0] - 169.5 | fabs) < 0.1)' <<< "$control" >/dev/null || fail "vanilla NoAI control moved: $control"
cat_health="$("$ctl" command 'data get entity @e[tag=hca_template_cat,limit=1] Health')"
echo "DIAG: custom health: $cat_health"
grep -Fq '30.0f' <<< "$cat_health" || fail "custom cat health: $cat_health"
vanilla_health="$("$ctl" command 'data get entity @e[tag=hca_vanilla_cat,limit=1] Health')"
echo "DIAG: control health: $vanilla_health"
grep -Fq '10.0f' <<< "$vanilla_health" || fail "vanilla cat health: $vanilla_health"
"$ctl" command 'save-all' >/dev/null
"$ctl" quit >/dev/null
for ((i=0; i<60; i++)); do
    pgrep -f -- "$built/horizon-client" >/dev/null || break
    sleep 1
done
if pgrep -f -- "$built/horizon-client" >/dev/null; then fail 'game did not exit'; fi
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" wait 40 >/dev/null
cats="$("$ctl" entities 20 hca_consumer:probe_cat)"
echo "DIAG: template cats after reload: $cats"
jq -e 'any(.entities[]; .health == 30 and .pos[0] > 172.0)' <<< "$cats" >/dev/null || fail "custom type, health or position missing after reload: $cats"
control="$("$ctl" command 'data get entity @e[tag=hca_vanilla_cat,limit=1] Health')"
echo "DIAG: control health after reload: $control"
grep -Fq '10.0f' <<< "$control" || fail "vanilla control missing after reload: $control"
echo 'PASS: custom goal moved; custom type and vanilla control survived world reload'
echo 'Natural spawning has no template override in this SDK and requires separate investigation.'

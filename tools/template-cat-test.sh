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
"$ctl" wait 30 >/dev/null
cat_health="$("$ctl" command 'data get entity @e[tag=hca_template_cat,limit=1] Health')"
grep -Fq '30.0f' <<< "$cat_health" || fail "custom cat health: $cat_health"
vanilla_health="$("$ctl" command 'data get entity @e[tag=hca_vanilla_cat,limit=1] Health')"
grep -Fq '10.0f' <<< "$vanilla_health" || fail "vanilla cat health: $vanilla_health"
"$ctl" command 'save-all' >/dev/null
echo 'PASS: custom cat and vanilla control spawned; verify movement and world reload manually'
echo 'After re-entering HcaTest check @e[tag=hca_template_cat] type, health and position; verify natural spawning separately.'

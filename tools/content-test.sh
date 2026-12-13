#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=content HCA_DEFAULT_TEST_DIR=/tmp/hca-content
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'setblock 169 150 165 minecraft:furnace' >/dev/null
"$ctl" command 'item replace block 169 150 165 container.0 with minecraft:raw_iron' >/dev/null
"$ctl" command 'item replace block 169 150 165 container.1 with hca_consumer:probe' >/dev/null
"$ctl" wait 40 >/dev/null
furnace="$("$ctl" command 'data get block 169 150 165')"
grep -Eq 'BurnTime: *[1-9][0-9]*' <<< "$furnace" || fail "expected positive furnace BurnTime from probe fuel, got: $furnace"
echo 'PASS: probe burns as fuel'
"$ctl" command 'setblock 169 150 166 minecraft:composter[level=1]' >/dev/null
"$ctl" command 'item replace entity @p weapon.mainhand with hca_consumer:probe' >/dev/null
"$ctl" interact 169 150 166 >/dev/null
"$ctl" wait 10 >/dev/null
block="$("$ctl" block 169 150 166)"
grep -Fq 'level=2' <<< "$block" || fail "expected compost level=2 from guaranteed probe, got: $block"
echo 'PASS: probe composted with probability one'
echo "PASS: content fuel and compost test ($version)"

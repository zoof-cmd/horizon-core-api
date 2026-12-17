#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=max-air HCA_DEFAULT_TEST_DIR=/tmp/hca-max-air
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'tp @p 160.5 150 160.5' >/dev/null
"$ctl" command 'fill 158 149 158 172 149 162 minecraft:stone' >/dev/null
"$ctl" command 'fill 158 150 158 172 152 162 minecraft:air' >/dev/null
"$ctl" command 'summon minecraft:pig 160.5 150 160.5 {NoAI:1b,Tags:["hca_air_vanilla"]}' >/dev/null
"$ctl" command 'hca_max_air' >/dev/null
"$ctl" wait 30 >/dev/null
out="$("$ctl" messages 200)"
grep -Eq 'hca_consumer: max_air entity=[0-9]+ max=600 ok=true air_ok=true' <<< "$out" || fail "mob override report missing: $out"
grep -Fq 'hca_consumer: max_air player max=600 ok=false' <<< "$out" || fail "player override did not fail: $out"
"$ctl" command 'tag @e[type=minecraft:pig,x=170,y=150,z=160,distance=..5,limit=1,sort=nearest] add hca_air_override' >/dev/null

vanilla="$("$ctl" command 'data get entity @e[tag=hca_air_vanilla,limit=1] Air')"
override="$("$ctl" command 'data get entity @e[tag=hca_air_override,limit=1] Air')"
maximum="$("$ctl" command 'data get entity @e[tag=hca_air_override,limit=1] MaxAirSupply')"
# Allow a two-tick breathing difference, but never accept a vanilla value above 300.
grep -Eq 'data: (298|299|300)s' <<< "$vanilla" || fail "vanilla Air is not 298..300: $vanilla"
grep -Eq 'data: (598|599|600)s' <<< "$override" || fail "override Air is not 598..600: $override"
grep -Eq 'data: 600([^0-9]|$)' <<< "$maximum" || fail "override MaxAirSupply is not 600: $maximum"
echo 'PASS: vanilla pig Air 298..300; overridden pig Air 598..600 and MaxAirSupply=600'
echo 'PASS: player maximum override rejected'
echo "PASS: max air test ($version)"

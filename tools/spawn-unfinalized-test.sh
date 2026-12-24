#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=spawn-unfinalized HCA_DEFAULT_TEST_DIR=/tmp/hca-spawn-unfinalized
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'tp @p 164.5 155 160.5' >/dev/null
"$ctl" command 'fill 159 149 159 169 152 161 minecraft:stone' >/dev/null
for x in 160 164 168; do
    "$ctl" command "fill $x 150 160 $x 151 160 minecraft:air" >/dev/null
done
"$ctl" command 'hca_spawn_count' >/dev/null
"$ctl" wait 10 >/dev/null
out="$("$ctl" messages 200)"
grep -Fq 'hca_consumer: spawn_count finalized=0' <<< "$out" || fail 'initial counter is not zero'

"$ctl" command 'summon minecraft:pig 160.5 150 160.5' >/dev/null
"$ctl" command 'hca_spawn_count' >/dev/null
"$ctl" wait 10 >/dev/null
out="$("$ctl" messages 200)"
grep -Fq 'hca_consumer: spawn_count finalized=1' <<< "$out" || fail 'vanilla summon did not finalize exactly one pig'
echo 'PASS: vanilla summon invokes finalize_spawn'

"$ctl" command 'hca_spawn_raw' >/dev/null
"$ctl" command 'hca_spawn_count' >/dev/null
"$ctl" wait 10 >/dev/null
out="$("$ctl" messages 200)"
grep -Eq 'hca_consumer: spawn_unfinalized kind=minecraft:pig finalized=0 entity=[0-9]+' <<< "$out" || fail 'unfinalized spawn failed or ran finalization'
# The control API returns messages newest first.
[[ "$(grep -o 'hca_consumer: spawn_count finalized=[0-9]*' <<< "$out" | sed -n '1p')" == *'finalized=1' ]] || fail 'counter changed after unfinalized spawn'
"$ctl" command 'execute if entity @e[type=minecraft:pig,x=164,y=150,z=160,dx=0,dy=1,dz=0] run say hca_raw_pig_present' >/dev/null
"$ctl" wait 10 >/dev/null
out="$("$ctl" messages 200)"
grep -Fq 'hca_raw_pig_present' <<< "$out" || fail 'vanilla entity selector did not find raw pig'
echo 'PASS: raw pig exists and does not invoke finalize_spawn'

"$ctl" command 'hca_spawn_normal' >/dev/null
"$ctl" command 'hca_spawn_count' >/dev/null
"$ctl" wait 10 >/dev/null
out="$("$ctl" messages 200)"
grep -Eq 'hca_consumer: spawn_normal kind=minecraft:pig finalized=1 entity=[0-9]+' <<< "$out" || fail 'normal library spawn did not finalize'
[[ "$(grep -o 'hca_consumer: spawn_count finalized=[0-9]*' <<< "$out" | sed -n '1p')" == *'finalized=2' ]] || fail 'normal spawn did not increment counter'
"$ctl" command 'execute if entity @e[type=minecraft:pig,x=168,y=150,z=160,dx=0,dy=1,dz=0] run say hca_normal_pig_present' >/dev/null
"$ctl" wait 10 >/dev/null
out="$("$ctl" messages 200)"
grep -Fq 'hca_normal_pig_present' <<< "$out" || fail 'vanilla entity selector did not find normal pig'
echo 'PASS: normal library pig exists and invokes finalize_spawn'
echo "PASS: spawn-unfinalized test ($version)"

#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=level-reads HCA_DEFAULT_TEST_DIR=/tmp/hca-level-reads
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'tp @p 160.5 150 160.5' >/dev/null
"$ctl" command 'fill 159 150 159 161 200 161 minecraft:air' >/dev/null
"$ctl" command 'weather clear' >/dev/null
"$ctl" wait 200 >/dev/null
report() {
    local out
    out="$("$ctl" messages 200)"
    # The control API returns messages newest first.
    # Consume the entire grep output: head can close the pipe early, making
    # grep fail with SIGPIPE under pipefail as the chat history grows.
    grep -oE 'hca_consumer: level_reads biome=[a-z0-9_:/.-]+ rain=(true|false) sky=(true|false) before=(true|false) ticket=(true|false) removed=(true|false) after=(true|false)' <<< "$out" | sed -n '1p'
}
line="$(report)" || fail 'no environment report'
biome="$(sed -n 's/.*biome=\([^ ]*\).*/\1/p' <<< "$line")"
other=minecraft:desert
[[ "$biome" != "$other" ]] || other=minecraft:plains
"$ctl" command "execute if biome 160 150 160 $biome run say hca_level_biome_positive" >/dev/null
"$ctl" command "execute if biome 160 150 160 $other run say hca_level_biome_negative" >/dev/null
"$ctl" wait 10 >/dev/null
out="$("$ctl" messages 200)"
grep -Fq 'hca_level_biome_positive' <<< "$out" || fail "biome positive control failed: $line"
! grep -Fq 'hca_level_biome_negative' <<< "$out" || fail "biome negative control failed: $other"
echo "PASS: biome $biome matches vanilla execute; $other does not"
[[ "$line" == *'rain=false sky=true before=false ticket=true removed=true after=false'* ]] || fail "clear/open/ticket report: $line"
echo 'PASS: open sky, clear weather and ticket create/read/remove/read'
echo 'PASS: ticket lifecycle returns to its original state'

"$ctl" command 'gamerule minecraft:random_tick_speed 1000' >/dev/null
"$ctl" command 'fill 169 149 159 191 149 161 minecraft:stone' >/dev/null
"$ctl" command 'fill 169 150 159 191 152 161 minecraft:air' >/dev/null
for x in 170 180 190; do
    "$ctl" command "setblock $x 150 160 minecraft:farmland[moisture=0]" >/dev/null
    "$ctl" command "setblock $x 151 160 minecraft:wheat" >/dev/null
done
"$ctl" command 'setblock 181 150 160 minecraft:water' >/dev/null
"$ctl" wait 400 >/dev/null
"$ctl" command 'execute if block 170 150 160 minecraft:farmland[moisture=7] run say hca_level_ticket_moist' >/dev/null
"$ctl" command 'execute if block 180 150 160 minecraft:farmland[moisture=7] run say hca_level_water_moist' >/dev/null
"$ctl" command 'execute if block 190 150 160 minecraft:farmland[moisture=0] run say hca_level_dry' >/dev/null
"$ctl" wait 10 >/dev/null
out="$("$ctl" messages 200)"
for marker in hca_level_ticket_moist hca_level_water_moist hca_level_dry; do
    grep -Fq "$marker" <<< "$out" || fail "farmland hydration control missing $marker: $out"
done
"$ctl" command 'gamerule minecraft:random_tick_speed 3' >/dev/null
echo 'PASS: ticketed and water-adjacent farmland hydrate; distant farmland stays dry'

"$ctl" command 'setblock 160 151 160 minecraft:stone' >/dev/null
"$ctl" command 'execute if block 160 151 160 minecraft:stone run say hca_level_roof_present' >/dev/null
"$ctl" wait 120 >/dev/null
out="$("$ctl" messages 200)"
grep -Fq 'hca_level_roof_present' <<< "$out" || fail 'vanilla block control failed'
line="$(report)" || fail 'no covered-sky report'
[[ "$line" == *'sky=false'* ]] || fail "covered sky report: $line"
echo 'PASS: vanilla-confirmed block above position hides sky'

"$ctl" command 'weather rain' >/dev/null
"$ctl" wait 200 >/dev/null
line="$(report)" || fail 'no rainy report'
[[ "$line" == *'rain=true'* ]] || fail "rain report: $line"
"$ctl" command 'weather clear' >/dev/null
"$ctl" wait 200 >/dev/null
line="$(report)" || fail 'no clear report'
[[ "$line" == *'rain=false'* ]] || fail "clear report: $line"
echo 'PASS: vanilla weather rain and clear match level rain'
echo "PASS: level reads test ($version)"

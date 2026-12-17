#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=navigation HCA_DEFAULT_TEST_DIR=/tmp/hca-navigation
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'tp @p 158.5 150 158.5' >/dev/null
"$ctl" command 'fill 157 149 157 169 149 168 minecraft:stone' >/dev/null
"$ctl" command 'fill 157 150 157 169 153 168 minecraft:air' >/dev/null
"$ctl" command 'setblock 165 150 164 minecraft:stone' >/dev/null
"$ctl" command 'hca_navigation' >/dev/null
"$ctl" wait 2 >/dev/null
"$ctl" command 'tag @e[type=minecraft:pig,x=160,y=150,z=160,distance=..3,limit=1,sort=nearest] add hca_nav_open' >/dev/null
"$ctl" command 'tag @e[type=minecraft:pig,x=160,y=150,z=164,distance=..3,limit=1,sort=nearest] add hca_nav_blocked' >/dev/null
for ((i=0; i<200; i++)); do
    "$ctl" wait 1 >/dev/null
    out="$("$ctl" messages 200)"
    grep -Fq 'hca_consumer: navigation open status=Arrived' <<< "$out" && break
done
open="$("$ctl" command 'data get entity @e[tag=hca_nav_open,limit=1] Pos')"
"$ctl" wait 205 >/dev/null
out="$("$ctl" messages 200)"
grep -Eq 'hca_consumer: navigation open status=Arrived distance=[0-9.]+ attempts=[0-9]+' <<< "$out" || fail "open arrival report missing: $out"
grep -Eq 'hca_consumer: navigation blocked status=(Moving|Failed) distance=[0-9.]+ attempts=[0-9]+' <<< "$out" || fail "blocked report missing: $out"
if grep -Fq 'hca_consumer: navigation blocked status=Arrived' <<< "$out"; then fail "blocked target reported arrived: $out"; fi

blocked="$("$ctl" command 'data get entity @e[tag=hca_nav_blocked,limit=1] Pos')"
# Vanilla NBT position, independent of the mod's report. The open probe uses
# tolerance 1.0; the obstructed probe uses 0.4 so standing next to stone is not arrival.
python3 - "$open" "$blocked" <<'PY' || fail "vanilla position check failed: open=$open blocked=$blocked"
import math, re, sys
def position(s):
    m = re.search(r'\[\s*(-?[\d.eE+]+)d?\s*,\s*(-?[\d.eE+]+)d?\s*,\s*(-?[\d.eE+]+)d?\s*\]', s)
    if not m:
        raise ValueError(f"missing Pos list: {s}")
    return tuple(map(float, m.groups()))
open_pos, blocked_pos = map(position, sys.argv[1:])
open_distance = math.dist(open_pos, (165.5, 150, 160.5))
blocked_distance = math.dist(blocked_pos, (165.5, 150, 164.5))
assert open_distance <= 1.0, (open_pos, open_distance)
assert blocked_distance > 0.4, (blocked_pos, blocked_distance)
assert not (165 <= blocked_pos[0] < 166 and 150 <= blocked_pos[1] < 151 and 164 <= blocked_pos[2] < 165), blocked_pos
print(f"PASS: vanilla Pos open={open_pos} distance={open_distance:.3f}; blocked={blocked_pos} distance={blocked_distance:.3f}")
PY
echo "PASS: navigation test ($version)"

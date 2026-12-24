#!/usr/bin/env bash
# The library's navigation task must confirm the real position of the mob:
# the open target is reached, the blocked one is not.
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=navigation HCA_DEFAULT_TEST_DIR=/tmp/hca-navigation
hca_setup "${1:-}"
navigation_cleanup() {
    local rc="$1"
    if (( rc != 0 )); then
        echo "DIAG: last 40 messages:"
        if [[ -n "${ctl:-}" ]]; then "$ctl" messages 40 2>&1 || true; fi
        echo "DIAG: last 40 server log lines:"
        sed -e :a -e '$!{N;41,$D;ba;}' "$t/ctl.log" 2>/dev/null || true
    fi
    hca_cleanup "$rc"
}
trap 'navigation_cleanup $?' EXIT
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

OPEN_X=165.5; OPEN_Y=150; OPEN_Z=160.5
BLOCK_X=165.5; BLOCK_Y=150; BLOCK_Z=164.5

"$ctl" command 'tp @p 158.5 150 158.5' >/dev/null
"$ctl" command 'fill 157 149 157 169 149 168 minecraft:stone' >/dev/null
"$ctl" command 'fill 157 150 157 169 153 168 minecraft:air' >/dev/null
"$ctl" command 'setblock 165 150 164 minecraft:stone' >/dev/null
"$ctl" command 'hca_navigation' >/dev/null
"$ctl" wait 2 >/dev/null
"$ctl" command 'tag @e[type=minecraft:pig,x=160,y=150,z=160,distance=..3,limit=1,sort=nearest] add hca_nav_open' >/dev/null
"$ctl" command 'tag @e[type=minecraft:pig,x=160,y=150,z=164,distance=..3,limit=1,sort=nearest] add hca_nav_blocked' >/dev/null

hca_wait_message 'hca_consumer: navigation open status=Arrived' 30 \
    || fail "the mob never reported arrival at the open target"
"$ctl" wait 205 >/dev/null
out="$("$ctl" messages 200)"
grep -Eq 'hca_consumer: navigation open status=Arrived distance=[0-9.]+ attempts=[0-9]+' <<< "$out" \
    || fail "open arrival report missing: $out"
grep -Eq 'hca_consumer: navigation blocked status=(Moving|Failed) distance=[0-9.]+ attempts=[0-9]+' <<< "$out" \
    || fail "blocked report missing: $out"
if grep -Fq 'hca_consumer: navigation blocked status=Arrived' <<< "$out"; then
    fail "blocked target reported arrived: $out"
fi

# The position of an entity, as three numbers, read from vanilla NBT.
read_pos() {
    local out list
    out="$("$ctl" command "data get entity $1 Pos" 2>&1)" || return 1
    # The response is JSON whose chat array also starts with '['. Match the
    # numeric NBT vector itself, not that surrounding array.
    list="$(grep -oE '\[-?[0-9]+(\.[0-9]+)?d?, *-?[0-9]+(\.[0-9]+)?d?, *-?[0-9]+(\.[0-9]+)?d?\]' <<< "$out")" || true
    [[ -n "$list" ]] || return 1
    tr -d '[]' <<< "$list" | tr ',' ' ' | tr -d 'd'
}

# A decimal coordinate as thousandths, so the checks need no floating point.
milli() {
    local v="$1" sign=1 int frac
    if [[ "$v" == -* ]]; then sign=-1; v="${v#-}"; fi
    int="${v%%.*}"
    if [[ "$v" == *.* ]]; then frac="${v#*.}"; else frac=""; fi
    frac="${frac}000"
    frac="${frac:0:3}"
    int="${int:-0}"
    while [[ ${#int} -gt 1 && "${int:0:1}" == "0" ]]; do int="${int:1}"; done
    while [[ ${#frac} -lt 3 ]]; do frac="${frac}0"; done
    echo $(( sign * (10#$int * 1000 + 10#$frac) ))
}

# The squared distance from a position to a target, in thousandths of a block.
distance2() {
    local pos="$1" px py pz dx dy dz
    read -r px py pz <<< "$pos"
    [[ -n "${px:-}" && -n "${py:-}" && -n "${pz:-}" ]] || return 1
    dx=$(( $(milli "$px") - $(milli "$2") ))
    dy=$(( $(milli "$py") - $(milli "$3") ))
    dz=$(( $(milli "$pz") - $(milli "$4") ))
    echo $(( dx * dx + dy * dy + dz * dz ))
}

open_pos="$(read_pos '@e[tag=hca_nav_open,limit=1]')" || fail "the open mob has no position"
blocked_pos="$(read_pos '@e[tag=hca_nav_blocked,limit=1]')" || fail "the blocked mob has no position"

open_distance2="$(distance2 "$open_pos" $OPEN_X $OPEN_Y $OPEN_Z)" || fail "the open position is unreadable: $open_pos"
blocked_distance2="$(distance2 "$blocked_pos" $BLOCK_X $BLOCK_Y $BLOCK_Z)" || fail "the blocked position is unreadable: $blocked_pos"

# Reach=1 plus 0.5 for the position around the endpoint (fork nav.rs:533-541,
# path.rs:1778). This also verifies clear progress from the initial distance 5.
if ! (( open_distance2 <= 2250000 )); then
    fail "the mob stopped at $open_pos, more than 1.5 blocks from the open target"
fi
# The blocked target is inside the stone block: the mob must stay out of it and
# must not be reported as arrived, so it stays farther than 0.4 blocks away.
if ! (( blocked_distance2 > 160000 )); then
    fail "the mob reported the blocked target as reached, at $blocked_pos"
fi
read -r bx by bz <<< "$blocked_pos"
if (( $(milli "$bx") >= 165000 && $(milli "$bx") < 166000 \
      && $(milli "$by") >= 150000 && $(milli "$by") < 151000 \
      && $(milli "$bz") >= 164000 && $(milli "$bz") < 165000 )); then
    fail "the mob stands inside the stone block at $blocked_pos"
fi

echo "PASS: vanilla Pos open=$open_pos squared distance=$open_distance2"
echo "PASS: vanilla Pos blocked=$blocked_pos squared distance=$blocked_distance2"
echo "PASS: navigation test ($version)"

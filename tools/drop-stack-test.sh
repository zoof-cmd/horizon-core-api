#!/usr/bin/env bash
# The library's stack drop must behave like the engine's own container spill:
# the same split into pieces of 10..30 items, dropped near the block.
# The vanilla control is a chest with 64 cobblestone, destroyed with
# `/setblock ... destroy`: the engine spills its contents through the same
# `Containers.dropItemStack` path a vanilla chest uses.
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=drop-stack HCA_DEFAULT_TEST_DIR=/tmp/hca-drop-stack
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

VAN_X=164; VAN_Y=150; VAN_Z=160
LIB_X=170; LIB_Y=150; LIB_Z=160

"$ctl" command 'tp @p 156.5 150 156.5' >/dev/null
"$ctl" command 'fill 160 149 156 176 149 164 minecraft:stone' >/dev/null
"$ctl" command 'fill 160 150 156 176 152 164 minecraft:air' >/dev/null

# Read every item entity around a point, collect the count of each cobblestone
# stack in COUNTS, and remove the entity so the next read sees the next one.
COUNTS=()
FIRST_POS=''
read_counts() {
    local x=$1 y=$2 z=$3 sel id count n
    COUNTS=()
    sel="@e[type=minecraft:item,x=$x,y=$y,z=$z,distance=..3,limit=1]"
    while :; do
        id="$("$ctl" command "data get entity $sel Item.id" 2>&1)" || break
        grep -Eq 'minecraft:[a-z0-9_]+' <<< "$id" || break
        count="$("$ctl" command "data get entity $sel Item.count" 2>&1)" || break
        if grep -Fq cobblestone <<< "$id"; then
            n="$(grep -oE '[0-9]+' <<< "$count" | tail -1)"
            [[ -n "$n" ]] || break
            COUNTS+=("$n")
            if [[ -z "$FIRST_POS" ]]; then
                FIRST_POS="$(read_pos "$x" "$y" "$z")"
            fi
        fi
        "$ctl" command "kill $sel" >/dev/null
        "$ctl" wait 2 >/dev/null
    done
}

# The position of one item entity near a point, as three numbers.
read_pos() {
    local x=$1 y=$2 z=$3 out list
    out="$("$ctl" command "data get entity @e[type=minecraft:item,x=$x,y=$y,z=$z,distance=..3,limit=1] Pos" 2>&1)" || return 0
    list="$(sed -n 's/.*\[\([^]]*\)\].*/\1/p' <<< "$out")"
    [[ -n "$list" ]] || return 0
    tr ',' '\n' <<< "$list" | sed -E 's/[^0-9.\-]//g' | tr '\n' ' '
}

# Every piece is 10..30 items and the pieces add up to the whole stack.
check_profile() {
    local label=$1 total=$2 counts=$3 sum=0 pieces=0 n
    for n in $counts; do
        [[ "$n" =~ ^[0-9]+$ ]] || fail "$label invalid piece count: $n"
        pieces=$((pieces + 1))
        sum=$((sum + n))
        (( n >= 10 && n <= 30 )) || fail "$label piece of $n is outside 10..30"
    done
    (( pieces >= 2 )) || fail "$label made $pieces pieces, expected a split"
    (( sum == total )) || fail "$label dropped $sum items, expected $total"
    echo "PASS: $label split $total into $pieces pieces of 10..30 (sum $sum)"
}

# The spot the library drew is inside the block: a quarter block around its
# middle, and the lower three quarters of that block, as Java draws it.
milli() {
    local v=$1 sign=1 int frac
    [[ "$v" =~ ^-?[0-9]+([.][0-9]+)?$ ]] || return 1
    if [[ "$v" == -* ]]; then sign=-1; v=${v#-}; fi
    int=${v%%.*}
    if [[ "$v" == *.* ]]; then frac=${v#*.}; else frac=''; fi
    frac="${frac}000"
    echo $((sign * (10#$int * 1000 + 10#${frac:0:3})))
}

check_drawn_spot() {
    local label=$1 x=$2 y=$3 z=$4 pos="$5"
    local px py pz
    read -r px py pz <<< "${pos//,/ }"
    [[ -n "${px:-}" && -n "${py:-}" && -n "${pz:-}" ]] || fail "$label position is unreadable: '$pos'"
    px=$(milli "$px") && py=$(milli "$py") && pz=$(milli "$pz") || fail "$label position is unreadable: '$pos'"
    (( px >= x * 1000 + 125 && px <= x * 1000 + 875 )) \
        || fail "$label x $px is outside the block $x"
    (( py >= y * 1000 && py <= y * 1000 + 750 )) \
        || fail "$label y $py is outside the block $y"
    (( pz >= z * 1000 + 125 && pz <= z * 1000 + 875 )) \
        || fail "$label z $pz is outside the block $z"
    echo "PASS: $label drew its spot inside the block at $pos"
}

# A dropped item is near its block: the motion it was given can carry it a
# block or two before it settles.
check_near() {
    local label=$1 x=$2 y=$3 z=$4 pos="$5"
    local px py pz
    read -r px py pz <<< "${pos//,/ }"
    [[ -n "${px:-}" && -n "${py:-}" && -n "${pz:-}" ]] || fail "$label position is unreadable: '$pos'"
    px=$(milli "$px") && py=$(milli "$py") && pz=$(milli "$pz") || fail "$label position is unreadable: '$pos'"
    (( px >= (x - 2) * 1000 && px <= (x + 3) * 1000 )) \
        || fail "$label x $px is not near the block $x"
    (( py >= (y - 2) * 1000 && py <= (y + 2) * 1000 )) \
        || fail "$label y $py is not near the block $y"
    (( pz >= (z - 2) * 1000 && pz <= (z + 3) * 1000 )) \
        || fail "$label z $pz is not near the block $z"
    echo "PASS: $label landed near the block at $pos"
}

# --- vanilla control: the engine's own container spill ---
"$ctl" command "setblock $VAN_X $VAN_Y $VAN_Z minecraft:chest" >/dev/null
"$ctl" command "item replace block $VAN_X $VAN_Y $VAN_Z container.0 with minecraft:cobblestone 64" >/dev/null
"$ctl" command "setblock $VAN_X $VAN_Y $VAN_Z minecraft:air destroy" >/dev/null
"$ctl" wait 30 >/dev/null
read_counts $VAN_X $VAN_Y $VAN_Z
vanilla_counts="${COUNTS[*]}"
vanilla_spot="$FIRST_POS"
check_profile 'vanilla chest spill' 64 "$vanilla_counts"
check_near 'vanilla chest spill' $VAN_X $VAN_Y $VAN_Z "$vanilla_spot"

# --- the library's drop ---
FIRST_POS=''
"$ctl" command 'hca_drop_stack' >/dev/null
"$ctl" wait 30 >/dev/null
out="$("$ctl" messages 200)"
line="$(grep -oE 'hca_consumer: drop_stack pieces=[0-9]+ counts=[0-9,]+ total=64 entities=[0-9]+ failed=false pos=[0-9.,]+ motion=[0-9.,-]+' <<< "$out" | tail -1)"
[[ -n "$line" ]] || fail "library drop report missing: $out"
reported="$(sed -n 's/.*counts=\([0-9,]*\).*/\1/p' <<< "$line" | tr ',' ' ')"
reported_pieces="$(sed -n 's/.*pieces=\([0-9]*\).*/\1/p' <<< "$line")"
reported_entities="$(sed -n 's/.*entities=\([0-9]*\).*/\1/p' <<< "$line")"
reported_pos="$(sed -n 's/.*pos=\([0-9.,]*\).*/\1/p' <<< "$line")"
check_profile 'library drop' 64 "$reported"
check_drawn_spot 'library drop' $LIB_X $LIB_Y $LIB_Z "$reported_pos"

# The entities the game really has must carry the counts the library reported.
FIRST_POS=''
read_counts $LIB_X $LIB_Y $LIB_Z
seen_counts="${COUNTS[*]}"
seen_spot="$FIRST_POS"
seen_sorted="$(tr ' ' '\n' <<< "$seen_counts" | grep -E '^[0-9]+$' | sort -n | tr '\n' ' ')"
reported_sorted="$(tr ' ' '\n' <<< "$reported" | grep -E '^[0-9]+$' | sort -n | tr '\n' ' ')"
[[ "$seen_sorted" == "$reported_sorted" ]] \
    || fail "the world's item counts ($seen_sorted) differ from the reported ($reported_sorted)"
seen_pieces="$(wc -w <<< "$seen_sorted")"
(( seen_pieces == reported_pieces )) \
    || fail "the world has $seen_pieces items, the library reported $reported_pieces"
(( seen_pieces == reported_entities )) \
    || fail "the world has $seen_pieces entities, the library reported $reported_entities"
check_near 'library drop' $LIB_X $LIB_Y $LIB_Z "$seen_spot"
echo "PASS: the library's drop matches the engine's own container spill"
echo "PASS: drop stack test ($version)"

#!/usr/bin/env bash
# The library must read the engine's own food component: the parsed values
# match the raw component the engine reports, the derived Java modifier follows
# from them, and the engine's own FoodData applies the same saturation.
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=food HCA_DEFAULT_TEST_DIR=/tmp/hca-food
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'hca_food' >/dev/null
"$ctl" wait 5 >/dev/null
out="$("$ctl" messages 200)"

raw="$(grep -oE 'hca_consumer: food_raw item=minecraft:bread nutrition=[0-9]+ saturation=[0-9.]+ can_always_eat=(true|false)' <<< "$out" | sed -n '$p')" || true
parsed="$(grep -oE 'hca_consumer: food item=minecraft:bread nutrition=[0-9]+ saturation=[0-9.]+ can_always_eat=(true|false) modifier=[0-9.]+ portions=[0-9]+ nutrition_total=[0-9]+' <<< "$out" | sed -n '$p')" || true
[[ -n "$raw" ]] || fail "the engine's own food component is missing: $out"
[[ -n "$parsed" ]] || fail "the library's food report is missing: $out"

# One field of a report line.
field() { sed -n "s/.*$2=\([^ ]*\).*/\1/p" <<< "$1"; }

# A decimal number as thousandths, so the checks need no floating point.
milli() {
    local v="$1" sign=1 int frac
    if [[ "$v" == -* ]]; then sign=-1; v="${v#-}"; fi
    int="${v%%.*}"
    if [[ "$v" == *.* ]]; then frac="${v#*.}"; else frac=""; fi
    frac="${frac}000"; frac="${frac:0:3}"
    int="${int:-0}"
    while [[ ${#int} -gt 1 && "${int:0:1}" == "0" ]]; do int="${int:1}"; done
    while [[ ${#frac} -lt 3 ]]; do frac="${frac}0"; done
    echo $(( sign * (10#$int * 1000 + 10#$frac) ))
}

raw_nutrition="$(field "$raw" nutrition)"
raw_saturation="$(field "$raw" saturation)"
raw_always="$(field "$raw" can_always_eat)"
nutrition="$(field "$parsed" nutrition)"
saturation="$(field "$parsed" saturation)"
always="$(field "$parsed" can_always_eat)"
modifier="$(field "$parsed" modifier)"
portions="$(field "$parsed" portions)"
total="$(field "$parsed" nutrition_total)"

# The parsed values are the engine's own numbers.
[[ "$nutrition" == "$raw_nutrition" ]] || fail "the parsed nutrition $nutrition differs from the engine's $raw_nutrition"
[[ "$always" == "$raw_always" ]] || fail "the parsed can_always_eat $always differs from the engine's $raw_always"
sat_milli="$(milli "$raw_saturation")"
parsed_milli="$(milli "$saturation")"
if (( parsed_milli < sat_milli - 1 || parsed_milli > sat_milli + 1 )); then
    fail "the parsed saturation $saturation differs from the engine's $raw_saturation"
fi
# Bread's nutrition is five in vanilla.
[[ "$nutrition" == "5" ]] || fail "bread's nutrition is $nutrition, expected 5"
# One item is one portion: three items give three portions and fifteen nutrition.
[[ "$portions" == "3" ]] || fail "three items are $portions portions"
[[ "$total" == "15" ]] || fail "three items give $total nutrition"

# The Java modifier is the absolute saturation of one portion: saturation / (2 * nutrition).
mod_milli="$(milli "$modifier")"
expected_milli=$(( sat_milli / (nutrition * 2) ))
if (( mod_milli < expected_milli - 1 || mod_milli > expected_milli + 1 )); then
    fail "the modifier $modifier does not follow from the saturation $raw_saturation"
fi

# The engine's own FoodData: the level rose by the nutrition, and the
# saturation it added is the component's absolute saturation.
feed="$(grep -oE 'hca_consumer: food_feed set_level=true set_sat=true fed=true level=[0-9]+ saturation=[0-9.]+' <<< "$out" | sed -n '$p')" || true
[[ -n "$feed" ]] || fail "the FoodData control is missing: $out"
level="$(field "$feed" level)"
feed_saturation="$(field "$feed" saturation)"
[[ "$level" == "15" ]] || fail "the food level is $level, expected 15"
feed_milli="$(milli "$feed_saturation")"
limit_milli=$(( sat_milli > 15000 ? 15000 : sat_milli ))
if (( feed_milli < limit_milli - 1 || feed_milli > limit_milli + 1 )); then
    fail "the engine added the saturation $feed_saturation, the component says $raw_saturation"
fi

grep -Fq 'hca_consumer: food item=minecraft:stone none' <<< "$out" || fail "stone unexpectedly edible: $out"
echo "PASS: the library reads the engine's food component (nutrition=$nutrition saturation=$raw_saturation modifier=$modifier)"
echo "PASS: FoodData control: level=$level saturation=$feed_saturation"
echo "PASS: food test ($version)"

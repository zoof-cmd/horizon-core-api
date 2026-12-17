#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=food HCA_DEFAULT_TEST_DIR=/tmp/hca-food
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'hca_food' >/dev/null
"$ctl" wait 5 >/dev/null
out="$("$ctl" messages 200)"
grep -Fq 'hca_consumer: food item=minecraft:bread nutrition=5 saturation=0.600 can_always_eat=false modifier=0.060 portions=3 nutrition_total=15' <<< "$out" || fail "bread food differs: $out"
grep -Fq 'hca_consumer: food_raw item=minecraft:bread nutrition=5 saturation=0.600 can_always_eat=false' <<< "$out" || fail "raw registry bread differs: $out"
grep -Fq 'hca_consumer: food item=minecraft:stone none' <<< "$out" || fail "stone unexpectedly edible: $out"
grep -Fq 'hca_consumer: food_feed set_level=true set_sat=true fed=true level=15 saturation=0.600' <<< "$out" || fail "FoodData control differs: $out"
echo "PASS: bread registry, parsed food and FoodData agree; stone has no food ($version)"

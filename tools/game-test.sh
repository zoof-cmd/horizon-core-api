#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="game" HCA_DEFAULT_TEST_DIR="/tmp/hca-test"
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

# Both mobs start with ten health. The consumer caps only the pig's damage.
for row in 'pig 9' 'cow 6'; do
    read -r mob remaining <<< "$row"
    tag=hca_combat_$mob
    "$ctl" command "summon minecraft:$mob ~ ~ ~2 {NoAI:1b,Tags:[\"$tag\"]}" >/dev/null
    "$ctl" command "damage @e[tag=$tag,limit=1] 4 minecraft:generic" >/dev/null
    "$ctl" command "data get entity @e[tag=$tag,limit=1] Health" | grep -F "data: $remaining.0f" >/dev/null || {
        echo "FAIL: expected $mob health $remaining after 4 damage"; exit 1;
    }
done
sleep 35   # past the 600th server tick, the consumer's second report
"$ctl" screenshot "$t/shot.png" >/dev/null
report="$("$ctl" messages 20 | grep -o 'hca_consumer: server ticks fabric=600[^"]*' | sed -n '1p')"
echo "${report:-no 600-tick report}"
[[ "$report" =~ fabric=([0-9]+)\ forge=([0-9]+)\;\ client\ ticks\ fabric=([0-9]+)\ forge=([0-9]+)\;\ joins\ fabric=1\ forge=1 ]] \
    && [[ "${BASH_REMATCH[1]}" == "${BASH_REMATCH[2]}" && "${BASH_REMATCH[3]}" == "${BASH_REMATCH[4]}" ]] \
    && echo "PASS ($version, screenshot $t/shot.png)" || { echo FAIL; exit 1; }

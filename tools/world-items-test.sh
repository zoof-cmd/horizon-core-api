#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=world-items HCA_DEFAULT_TEST_DIR=/tmp/hca-world-items
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'item replace entity @p weapon.mainhand with hca_consumer:probe 3' >/dev/null
"$ctl" wait 30 >/dev/null
out="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: world-items probe inventory_tick' <<< "$out" || fail "expected probe inventory tick, got: $out"
echo 'PASS: custom item behavior ticked in inventory'
grep -Fq 'hca_consumer: world-items facade level=ok creative=true count=3' <<< "$out" || fail "expected level, player and stack facade reads, got: $out"
echo 'PASS: level, player and item stack facade reads'
"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
placed="$("$ctl" command 'setblock 169 150 165 hca_consumer:test_fluid' 2>&1 || true)"
"$ctl" command 'execute if block 169 150 165 hca_consumer:test_fluid run say hca_consumer: fluid server_present' >/dev/null
"$ctl" wait 10 >/dev/null
block="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: fluid server_present' <<< "$block" || fail "expected server fluid at 169 150 165; setblock: $placed; messages: $block; client: $("$ctl" block 169 150 165)"
echo 'PASS: custom fluid block placed'
if hca_wait_client 5 block 169 150 165 'hca_consumer:test_fluid'; then
    echo 'PASS: client sees modded fluid block'
else
    fail "client does not see modded fluid block after 5s: $("$ctl" block 169 150 165)"
fi
"$ctl" command 'give @p hca_consumer:test_fluid_bucket 1' >/dev/null
bucket="$("$ctl" command 'data get entity @p Inventory' 2>&1 || true)"
grep -Fq 'hca_consumer:test_fluid_bucket' <<< "$bucket" || fail "expected custom fluid bucket in inventory, got: $bucket"
echo 'PASS: custom bucket registered'
recipe="$("$ctl" command 'recipe give @p hca_consumer:probe' 2>&1 || true)"
grep -Eiq 'Unlocked [1-9][0-9]* recipe' <<< "$recipe" || fail "expected recipe unlock success, got: $recipe"
echo 'PASS: custom recipe granted'
echo "PASS: world-items test ($version)"

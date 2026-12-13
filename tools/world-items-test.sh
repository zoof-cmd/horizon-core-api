#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=world-items HCA_DEFAULT_TEST_DIR=/tmp/hca-world-items
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'give @p hca_consumer:probe 1' >/dev/null
"$ctl" wait 30 >/dev/null
out="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: world-items probe inventory_tick' <<< "$out" || fail "expected probe inventory tick, got: $out"
echo 'PASS: custom item behavior ticked in inventory'
"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'setblock 169 150 165 hca_consumer:test_fluid' >/dev/null
block="$("$ctl" block 169 150 165)"
grep -Fq 'hca_consumer:test_fluid' <<< "$block" || fail "expected custom fluid block, got: $block"
echo 'PASS: custom fluid block placed'
bucket="$("$ctl" command 'give @p hca_consumer:test_fluid_bucket 1' 2>&1 || true)"
grep -Fq 'test_fluid_bucket' <<< "$bucket" || fail "expected custom fluid bucket in give result, got: $bucket"
echo 'PASS: custom bucket registered'
recipe="$("$ctl" command 'recipe give @p hca_consumer:probe' 2>&1 || true)"
grep -Eiq 'gave 1 recipe' <<< "$recipe" || fail "expected recipe-give success for one recipe, got: $recipe"
echo 'PASS: custom recipe granted'
echo "PASS: world-items test ($version)"

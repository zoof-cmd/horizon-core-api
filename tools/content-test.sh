#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=content HCA_DEFAULT_TEST_DIR=/tmp/hca-content
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" wait 30 >/dev/null
out="$("$ctl" messages 100)"
grep -Eq 'hca_consumer: content loot_loads=[1-9][0-9]*' <<< "$out" || fail "expected at least one loot load callback, got: $out"
echo 'PASS: loot table load callback fired'
grep -Fq 'hca_consumer: content data_map=Ok(Some(Int(42)))' <<< "$out" || fail "expected probe data map value 42, got: $out"
echo 'PASS: custom data map value loaded'
"$ctl" command 'give @p minecraft:diamond 1' >/dev/null
vanilla="$("$ctl" command 'data get entity @p Inventory' 2>&1 || true)"
grep -Fq 'minecraft:diamond' <<< "$vanilla" || fail "expected vanilla diamond in server inventory, got: $vanilla"
echo 'PASS: vanilla item visible in server inventory'
echo "DIAG: client inventory after vanilla give: $("$ctl" inventory)"
"$ctl" command 'give @p hca_consumer:probe 1' >/dev/null
inventory="$("$ctl" command 'data get entity @p Inventory' 2>&1 || true)"
grep -Fq 'hca_consumer:probe' <<< "$inventory" || fail "expected probe in server inventory, got: $inventory; client: $("$ctl" inventory)"
echo 'PASS: creative-tab fixture item is registered and giveable'
if hca_wait_client 5 inventory 'hca_consumer:probe'; then
    echo 'PASS: client sees modded item'
else
    fail "client does not see modded item after 5s: $("$ctl" inventory)"
fi
"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'setblock 169 150 165 minecraft:furnace' >/dev/null
"$ctl" command 'item replace block 169 150 165 container.0 with minecraft:raw_iron' >/dev/null
"$ctl" command 'item replace block 169 150 165 container.1 with hca_consumer:probe' >/dev/null
"$ctl" wait 40 >/dev/null
furnace="$("$ctl" command 'data get block 169 150 165')"
grep -Eq 'lit_time_remaining: *[1-9][0-9]*' <<< "$furnace" || fail "expected positive furnace lit_time_remaining from probe fuel, got: $furnace"
echo 'PASS: probe burns as fuel'
"$ctl" command 'setblock 169 150 166 minecraft:composter[level=1]' >/dev/null
"$ctl" command 'item replace entity @p weapon.mainhand with hca_consumer:probe' >/dev/null
"$ctl" interact 169 150 166 >/dev/null
"$ctl" wait 10 >/dev/null
block="$("$ctl" block 169 150 166)"
grep -Fq 'level=2' <<< "$block" || fail "expected compost level=2 from guaranteed probe, got: $block"
echo 'PASS: probe composted with probability one'
"$ctl" command 'setblock 169 150 166 minecraft:air' >/dev/null
"$ctl" command 'setblock 169 150 165 minecraft:oak_log[axis=x]' >/dev/null
"$ctl" command 'item replace entity @p weapon.mainhand with minecraft:iron_axe' >/dev/null
hca_wait_client 5 inventory '"held":\{[^}]*"item":"minecraft:iron_axe"' || fail "expected client holding iron axe: $("$ctl" inventory)"
hca_wait_client 5 block 169 150 165 'minecraft:oak_log\[axis=x\]' || fail "expected client oak log: $("$ctl" block 169 150 165)"
action="$("$ctl" interact 169 150 165 2>&1)" || fail "vanilla axe interaction failed: $action"
hca_wait_client 5 block 169 150 165 'minecraft:stripped_oak_log\[axis=x\]' || fail "vanilla oak control did not strip: $("$ctl" block 169 150 165); action: $action; held: $("$ctl" inventory)"
echo 'PASS: vanilla oak log strips preserving axis'
"$ctl" command 'setblock 169 150 165 hca_consumer:test_log[axis=x]' >/dev/null
hca_wait_client 5 block 169 150 165 'hca_consumer:test_log\[axis=x\]' || fail "expected client test log: $("$ctl" block 169 150 165)"
action="$("$ctl" interact 169 150 165 2>&1)" || fail "custom axe interaction failed: $action"
hca_wait_client 5 block 169 150 165 'hca_consumer:test_stripped_log\[axis=x\]' || fail "custom log did not strip: $("$ctl" block 169 150 165); action: $action; held: $("$ctl" inventory)"
echo 'PASS: custom log strips preserving axis'
echo "PASS: content fuel, compost, stripping and loot test ($version)"

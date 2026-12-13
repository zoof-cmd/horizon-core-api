#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="kapibara" HCA_DEFAULT_TEST_DIR="/tmp/hca-kapibara" HCA_MOD_DIR="examples/ports/kapibaramod"
hca_setup "${1:-}"

hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" wait 20 >/dev/null
"$ctl" command 'fill 158 149 160 178 149 168 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 164.5' >/dev/null

check_item() {
    local id="$1" out
    "$ctl" command 'clear @p' >/dev/null
    "$ctl" command "give @p $id 1" >/dev/null
    out="$("$ctl" command 'data get entity @p Inventory')"
    grep -Fq "$id" <<< "$out" || fail "ожидалось $id в Inventory; получено: $out"
    echo "PASS: item $id"
}

# 7 проверок: отдельный предмет и block items всех шести блоков.
check_item kapibaramod:orange_fruit
check_item kapibaramod:orangewood_wood
check_item kapibaramod:orangewood_log
check_item kapibaramod:stripped_orangewood_wood
check_item kapibaramod:stripped_orangewood_log
check_item kapibaramod:orangewood_planks
check_item kapibaramod:orangewood_leaves

check_block() {
    local x="$1" y="$2" z="$3" id="$4" state="${5:-}" pos marker
    pos="$x $y $z"
    marker="kapibara_block_${x}_${y}_${z}"
    "$ctl" command "setblock $pos $id$state" >/dev/null
    "$ctl" command "execute if block $pos $id$state run say $marker" >/dev/null
    hca_wait_message "$marker" || fail "ожидалось $id$state в $pos"
    echo "PASS: block $id$state at $pos"
}

# 12 проверок: каждый PillarBlock на всех трёх осях.
check_block 160 150 163 kapibaramod:orangewood_wood '[axis=x]'
check_block 160 151 163 kapibaramod:orangewood_wood '[axis=y]'
check_block 160 152 163 kapibaramod:orangewood_wood '[axis=z]'
check_block 163 150 163 kapibaramod:orangewood_log '[axis=x]'
check_block 163 151 163 kapibaramod:orangewood_log '[axis=y]'
check_block 163 152 163 kapibaramod:orangewood_log '[axis=z]'
check_block 166 150 163 kapibaramod:stripped_orangewood_wood '[axis=x]'
check_block 166 151 163 kapibaramod:stripped_orangewood_wood '[axis=y]'
check_block 166 152 163 kapibaramod:stripped_orangewood_wood '[axis=z]'
check_block 169 150 163 kapibaramod:stripped_orangewood_log '[axis=x]'
check_block 169 151 163 kapibaramod:stripped_orangewood_log '[axis=y]'
check_block 169 152 163 kapibaramod:stripped_orangewood_log '[axis=z]'

# 2 проверки: planks и leaves.
check_block 172 150 163 kapibaramod:orangewood_planks
check_block 175 150 163 kapibaramod:orangewood_leaves

check_loot_value() {
    local x="$1" y="$2" z="$3" id="$4" out loot_out
    "$ctl" command 'clear @p' >/dev/null
    loot_out="$("$ctl" command "loot give @p mine $x $y $z mainhand")" ||
        fail "loot give @p mine $x $y $z mainhand завершилась с ошибкой; ответ: $loot_out"
    out="$("$ctl" command 'data get entity @p Inventory')"
    grep -Fq "$id" <<< "$out" || fail "ожидалось $id из loot table блока $x $y $z; loot: $loot_out; Inventory: $out"
    echo "PASS: loot $id"
}

check_loot() {
    if [[ "${loot_control_checked:-0}" == 0 ]]; then
        "$ctl" command 'setblock 157 151 163 minecraft:oak_log' >/dev/null
        check_loot_value 157 151 163 minecraft:oak_log
        "$ctl" command 'clear @p' >/dev/null
        local direct direct_status=0 direct_inventory
        direct="$("$ctl" command 'loot give @p loot kapibaramod:blocks/orangewood_wood')" || direct_status=$?
        direct_inventory="$("$ctl" command 'data get entity @p Inventory')"
        echo "DIAG: direct loot kapibaramod:blocks/orangewood_wood: exit=$direct_status; loot: $direct; Inventory: $direct_inventory"
        loot_control_checked=1
    fi
    check_loot_value "$@"
}

# Compare direct inline rolls without depending on a loaded loot table.
for item in kapibaramod:orangewood_wood minecraft:oak_log; do
    "$ctl" command 'clear @p' >/dev/null
    inline_status=0
    inline_out="$("$ctl" command "loot give @p loot {pools:[{rolls:1,entries:[{type:\"minecraft:item\",name:\"$item\"}]}]}")" || inline_status=$?
    inline_inventory="$("$ctl" command 'data get entity @p Inventory')"
    echo "DIAG: inline loot $item: exit=$inline_status; loot: $inline_out; Inventory: $inline_inventory"
done

# 5 проверок: детерминированные loot tables; у leaves отдельной таблицы в порте нет.
check_loot 160 151 163 kapibaramod:orangewood_wood
check_loot 163 151 163 kapibaramod:orangewood_log
check_loot 166 151 163 kapibaramod:stripped_orangewood_wood
check_loot 169 151 163 kapibaramod:stripped_orangewood_log
check_loot 172 150 163 kapibaramod:orangewood_planks

# Вне этого command/messages-черновика: для двух custom и трёх vanilla tabs нужны UI-шаги,
# для craft — размещение ингредиентов в crafting grid, а для orange_fruit — удержание right
# click до завершения еды и последующая проверка четырёх effects через data get entity @p.

echo "PASS: kapibara test (27 checks; $version)"

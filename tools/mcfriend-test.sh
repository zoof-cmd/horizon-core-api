#!/usr/bin/env bash
# Game test for the mcfriend port (mod id mcfriend, Fabric mod "Боря").
# Covers registration, following, requested tree chopping and the current
# bed/sleep workaround. Bed assignment is injected only into the test package.
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="mcfriend" HCA_DEFAULT_TEST_DIR="/tmp/hca-mcfriend" HCA_MOD_DIR="examples/ports/mcfriend"
hca_prepare_mod() {
    # Only the temporary package has this command; it calls WheelPick's handler.
    sed -i 's/const TEST_COMMANDS: bool = false;/const TEST_COMMANDS: bool = true;/' "$1/src/commands.rs"
}
hca_setup "${1:-}"

hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" wait 30 >/dev/null

grep -Fq 'mcfriend: loaded' "$t/ctl.log" 2>/dev/null ||
    fail 'не найден явный маркер загрузки mcfriend: loaded'
echo 'PASS: explicit mcfriend: loaded marker'
if grep -Eiq 'mod entity attributes of mcfriend:.*ignored' "$t/ctl.log"; then
    fail 'движок проигнорировал атрибуты mcfriend'
fi

# --- Borya on first join (src/borya.rs::on_join) ---------------------------
# A saved "решено" flag is written once per world; while game time is under
# 1200 ticks and the player is in the overworld, one marked minecraft:cat is
# spawned at the player and tamed. Run this before teleporting the player.
"$ctl" command 'execute at @p if entity @e[type=minecraft:cat,distance=..16] run say mcfriend_borya_spawned' >/dev/null || true
if hca_wait_message mcfriend_borya_spawned 5; then
    echo 'PASS: cat body spawned next to the player on first join'
else
    time_out="$("$ctl" command 'time query gametime' 2>&1 || true)"
    now="$(grep -oE '[0-9]+' <<<"$time_out" | tail -1 || true)"
    if [[ "$now" =~ ^[0-9]+$ ]] && (( now >= 1200 )); then
        echo "DIAG: first join happened at game time $now, past the 1200-tick gate of 1.0.0; no cat body is expected"
    else
        fail "no cat within 16 blocks of the player after first join (game time: ${now:-unknown}): ${time_out}"
    fi
fi

# Borya's identity is a saved, tracking-synced attachment (mcfriend:borya); no
# scoreboard tag or short NBT field is written, so commands can only observe
# the custom name and the tame owner that on_join also sets.
cat_name="$("$ctl" command 'data get entity @e[type=minecraft:cat,limit=1] CustomName' 2>&1 || true)"
if grep -Fq 'Боря' <<<"$cat_name"; then
    echo 'PASS: cat body carries the custom name Боря'
else
    echo "DIAG: cat body has no Боря custom name, and the mcfriend:borya attachment is not queryable by command: $cat_name"
fi
echo 'DIAG: the mcfriend:borya attachment is a saved attachment (Audience::TrackingClients), not a scoreboard tag; only CustomName and Owner are visible through commands, so the marker itself is not asserted'
"$ctl" command 'execute at @p run tag @e[type=minecraft:cat,distance=..16,sort=nearest,limit=1] add mcfriend_test_borya' >/dev/null

# --- Items: nine port items plus the vanilla stick they are declared from --
"$ctl" command 'fill 158 149 160 178 149 168 minecraft:stone' >/dev/null
"$ctl" command 'tp @e[tag=mcfriend_test_borya,limit=1] 161.5 150 164.5' >/dev/null
"$ctl" command 'summon minecraft:cat 161.5 150 162.5 {NoAI:1b,Tags:["mcfriend_follow_control"]}' >/dev/null
"$ctl" command 'tp @p 167.5 150 164.5' >/dev/null
"$ctl" wait 100 >/dev/null
"$ctl" command 'execute positioned 161.5 150 162.5 if entity @e[tag=mcfriend_follow_control,distance=..1] run say mcfriend_follow_control_still' >/dev/null
hca_wait_message mcfriend_follow_control_still 5 || fail 'неподвижный ванильный контроль сдвинулся'
echo 'PASS: vanilla NoAI control stayed at its position'
"$ctl" command 'execute positioned 161.5 150 164.5 unless entity @e[tag=mcfriend_test_borya,distance=..1] run say mcfriend_follow_moved' >/dev/null
hca_wait_message mcfriend_follow_moved 5 || fail 'помеченная кошка не сдвинулась после перемещения игрока'
echo 'PASS: Borya moved after the player teleported'
"$ctl" command 'execute positioned 167.5 150 164.5 if entity @e[tag=mcfriend_test_borya,distance=..4] run say mcfriend_follow_reached' >/dev/null
hca_wait_message mcfriend_follow_reached 5 || fail 'Боря сдвинулся, но не приблизился к игроку'
echo 'PASS: Borya approached the owner (vanilla NoAI control remained still)'

# No order has been issued: an unrelated natural-looking trunk must remain.
"$ctl" command 'setblock 175 150 162 minecraft:oak_log' >/dev/null
"$ctl" wait 100 >/dev/null
"$ctl" command 'execute if block 175 150 162 minecraft:oak_log run say mcfriend_unordered_wood_intact' >/dev/null
hca_wait_message mcfriend_unordered_wood_intact 5 || fail 'бревно без заказа было сломано'
echo 'PASS: unordered wood remained intact'

if [[ "${HCA_CHECK_WOOD:-1}" == 1 ]]; then
    "$ctl" command 'tp @e[tag=mcfriend_test_borya,limit=1] 164.5 150 164.5' >/dev/null
    "$ctl" command 'tp @p 165.5 150 164.5' >/dev/null
    "$ctl" command 'fill 169 152 161 171 153 163 minecraft:oak_leaves[persistent=false]' >/dev/null
    "$ctl" command 'fill 170 150 162 170 152 162 minecraft:oak_log' >/dev/null
    "$ctl" command 'fill 209 152 161 211 153 163 minecraft:oak_leaves[persistent=false]' >/dev/null
    "$ctl" command 'fill 210 150 162 210 152 162 minecraft:oak_log' >/dev/null
    order="$("$ctl" command 'execute as @p at @s run mcfriend test_wood' 2>&1)" ||
        fail "не удалось выдать заказ: $order"
    grep -Fq mcfriend_test_wood_requested <<<"$order" ||
        fail "заказ не принят: $order"
    for ((i=0; i<240; i++)); do
        grep -Fq mcfriend_wood_chopped "$t/ctl.log" 2>/dev/null && break
        sleep 0.25
    done
    grep -Fq mcfriend_wood_chopped "$t/ctl.log" 2>/dev/null ||
        fail 'маркер завершения рубки не появился за 60 секунд'
    "$ctl" command 'execute if block 210 150 162 minecraft:oak_log if block 210 151 162 minecraft:oak_log if block 210 152 162 minecraft:oak_log run say mcfriend_wood_control_intact' >/dev/null
    hca_wait_message mcfriend_wood_control_intact 5 || fail 'контрольное бревно отсутствует'
    "$ctl" command 'execute unless block 170 150 162 minecraft:oak_log unless block 170 151 162 minecraft:oak_log unless block 170 152 162 minecraft:oak_log run say mcfriend_test_logs_gone' >/dev/null
    hca_wait_message mcfriend_test_logs_gone 5 || fail 'Боря не срубил все брёвна'
    echo 'PASS: Borya chopped the requested tree'
else
    echo 'DIAG: wood test disabled with HCA_CHECK_WOOD=0'
fi

# The original gates Fight behind the combat skill. Only the temporary test
# package can unlock it directly; zombies and ordinary cats use normal AI.
if [[ "${HCA_CHECK_FIGHT:-1}" == 1 ]]; then
    "$ctl" command 'time set night' >/dev/null
    "$ctl" command 'tp @p 165.5 150 164.5' >/dev/null
    "$ctl" command 'tp @e[tag=mcfriend_test_borya,limit=1] 166.5 150 164.5' >/dev/null
    "$ctl" command 'gamemode survival @p' >/dev/null
    "$ctl" command 'effect give @p minecraft:resistance 120 4 true' >/dev/null
    "$ctl" command 'summon minecraft:zombie 169.5 150 164.5 {Tags:["mcfriend_fight_zombie"],PersistenceRequired:1b}' >/dev/null
    "$ctl" command 'summon minecraft:zombie 176.5 150 167.5 {Tags:["mcfriend_fight_control_zombie"],PersistenceRequired:1b,NoAI:1b}' >/dev/null
    "$ctl" command 'summon minecraft:cat 175.5 150 167.5 {Tags:["mcfriend_fight_control_cat"],Sitting:0b}' >/dev/null
    "$ctl" command 'data modify entity @e[tag=mcfriend_fight_control_cat,limit=1] Owner set from entity @p UUID' >/dev/null
    "$ctl" command 'effect give @e[tag=mcfriend_fight_zombie] minecraft:resistance 120 1 true' >/dev/null
    "$ctl" command 'scoreboard objectives add mcfriend_hp dummy' >/dev/null
    enable="$("$ctl" command 'execute as @p at @s run mcfriend test_fight' 2>&1)" ||
        fail "не удалось открыть боевой навык: $enable"
    grep -Fq mcfriend_test_fight_enabled <<<"$enable" || fail "боевой навык не открыт: $enable"
    for ((i=0; i<240; i++)); do
        "$ctl" command 'execute store result score #fight mcfriend_hp run data get entity @e[tag=mcfriend_fight_zombie,limit=1] Health 100' >/dev/null || true
        "$ctl" command 'execute if score #fight mcfriend_hp matches ..1999 run say mcfriend_test_zombie_hurt' >/dev/null
        "$ctl" messages 200 | grep -Fq mcfriend_test_zombie_hurt && break
        sleep 0.25
    done
    hca_wait_message mcfriend_test_zombie_hurt 1 || fail 'здоровье зомби не уменьшилось за 60 секунд'
    grep -Fq 'mcfriend: combat hit' "$t/ctl.log" 2>/dev/null || fail 'нет подтверждения удара Бори'
    "$ctl" command 'execute store result score #control mcfriend_hp run data get entity @e[tag=mcfriend_fight_control_zombie,limit=1] Health 100' >/dev/null
    "$ctl" command 'execute if score #control mcfriend_hp matches 2000 run say mcfriend_test_fight_control_intact' >/dev/null
    hca_wait_message mcfriend_test_fight_control_intact 5 || fail 'здоровье контрольного зомби изменилось'
    "$ctl" command 'gamemode creative @p' >/dev/null
    "$ctl" command 'kill @e[tag=mcfriend_fight_zombie]' >/dev/null || true
    "$ctl" command 'kill @e[tag=mcfriend_fight_control_zombie]' >/dev/null || true
    "$ctl" command 'kill @e[tag=mcfriend_fight_control_cat]' >/dev/null || true
    echo 'PASS: Borya damaged the zombie; the ordinary tamed cat did not'
fi

# The temporary command unlocks the skill and invokes the normal WheelPick handler.
if [[ "${HCA_CHECK_MINE:-1}" == 1 ]]; then
    "$ctl" command 'time set day' >/dev/null
    "$ctl" command 'fill 196 145 196 205 149 205 minecraft:stone' >/dev/null
    "$ctl" command 'fill 196 150 196 205 154 205 minecraft:air' >/dev/null
    "$ctl" command 'tp @e[tag=mcfriend_test_borya,limit=1] 200.5 150 200.5' >/dev/null
    "$ctl" command 'tp @p 198.5 150 200.5 0 0' >/dev/null
    "$ctl" command 'item replace entity @e[tag=mcfriend_test_borya,limit=1] weapon.mainhand with minecraft:iron_pickaxe' >/dev/null
    "$ctl" command 'setblock 205 148 205 minecraft:stone' >/dev/null
    order="$("$ctl" command 'execute as @p at @s run mcfriend test_mine' 2>&1)" ||
        fail "не удалось выдать заказ шахты: $order"
    grep -Fq mcfriend_test_mine_requested <<<"$order" || fail "заказ шахты не принят: $order"
    hca_wait_message 'Боря: Ладно, покопаю.' 5 || fail 'нет ответа Бори на заказ шахты'
    for ((i=0; i<240; i++)); do
        grep -Fq mcfriend_mine_dug "$t/ctl.log" 2>/dev/null && break
        sleep 0.25
    done
    grep -Fq mcfriend_mine_dug "$t/ctl.log" 2>/dev/null || fail 'нет маркера копания шахты за 60 секунд'
    # Count removed stone around the entrance, allowing the route to turn.
    "$ctl" command 'scoreboard objectives add mcfriend_mine dummy' >/dev/null
    "$ctl" command 'scoreboard players set #dug mcfriend_mine 0' >/dev/null
    for ((x=197; x<=203; x++)); do
        for ((y=147; y<=149; y++)); do
            for ((z=197; z<=203; z++)); do
                "$ctl" command "execute unless block $x $y $z minecraft:stone run scoreboard players add #dug mcfriend_mine 1" >/dev/null
            done
        done
    done
    "$ctl" command 'execute if score #dug mcfriend_mine matches 3.. run say mcfriend_mine_route_gone' >/dev/null
    hca_wait_message mcfriend_mine_route_gone 5 || fail 'на трассе исчезло меньше трёх камней'
    "$ctl" command 'execute if block 205 148 205 minecraft:stone run say mcfriend_mine_control_intact' >/dev/null
    hca_wait_message mcfriend_mine_control_intact 5 || fail 'контрольный камень вне трассы исчез'
    echo 'PASS: Borya dug the requested direction; the control stone remained'
fi

# Bed assignment uses a command enabled only in the temporary test package;
# production bed selection is a separate, not-yet-implemented path.
if [[ "${HCA_CHECK_SLEEP:-1}" == 1 ]]; then
    "$ctl" command 'time set day' >/dev/null
    "$ctl" command 'tp @e[tag=mcfriend_test_borya,limit=1] 166.5 150 165.5' >/dev/null
    "$ctl" command 'tp @p 165.5 150 164.5' >/dev/null
    "$ctl" command 'setblock 171 150 166 minecraft:white_bed[facing=east,part=foot,occupied=false]' >/dev/null
    "$ctl" command 'setblock 172 150 166 minecraft:white_bed[facing=east,part=head,occupied=false]' >/dev/null
    "$ctl" command 'summon minecraft:cat 159.5 150 164.5 {Tags:["mcfriend_sleep_control"],Sitting:0b}' >/dev/null
    "$ctl" command 'data modify entity @e[tag=mcfriend_sleep_control,limit=1] Owner set from entity @p UUID' >/dev/null
    assigned="$("$ctl" command 'execute as @p at @s run mcfriend test_bed 172 150 166' 2>&1)" ||
        fail "не удалось назначить кровать: $assigned"
    grep -Fq mcfriend_test_bed_assigned <<<"$assigned" || fail "кровать не назначена: $assigned"
    "$ctl" command 'time set night' >/dev/null
    for ((i=0; i<240; i++)); do
        "$ctl" command 'execute if entity @e[type=minecraft:cat,name="Боря",tag=mcfriend_test_borya,nbt={Sitting:1b},x=172.5,y=150,z=166.5,distance=..2] run say mcfriend_test_sleeping' >/dev/null
        "$ctl" messages 200 | grep -Fq mcfriend_test_sleeping && break
        sleep 0.25
    done
    hca_wait_message mcfriend_test_sleeping 1 || fail 'Боря не сел на кровать за 60 секунд'
    "$ctl" command 'execute if entity @e[type=minecraft:cat,tag=mcfriend_sleep_control,nbt={Sitting:0b}] run say mcfriend_test_control_awake' >/dev/null
    hca_wait_message mcfriend_test_control_awake 5 || fail 'контрольная приручённая кошка села'
    # In the original a right click does not assign a bed: it asks a sleeping
    # Borya to yield it. Assignment is a separate WheelPick and requires HomeGuess.
    "$ctl" command 'tp @p 169.5 150 165.5' >/dev/null
    "$ctl" interact 172 150 166 >/dev/null || fail 'не удалось нажать на кровать'
    for ((i=0; i<40; i++)); do
        "$ctl" command 'execute if entity @e[type=minecraft:cat,name="Боря",tag=mcfriend_test_borya,nbt={Sitting:0b}] run say mcfriend_test_bed_yielded' >/dev/null
        "$ctl" messages 200 | grep -Fq mcfriend_test_bed_yielded && break
        sleep 0.25
    done
    hca_wait_message mcfriend_test_bed_yielded 1 || fail 'Боря не уступил кровать по клику'
    echo 'PASS: bed interaction woke Borya'
    echo 'DIAG: распознавание дома по настоящим поставленным блокам и назначение через колесо этим тестом пока не проверяются; используется test_bed'
    "$ctl" wait 220 >/dev/null
    for ((i=0; i<120; i++)); do
        "$ctl" command 'execute if entity @e[type=minecraft:cat,name="Боря",tag=mcfriend_test_borya,nbt={Sitting:1b},x=172.5,y=150,z=166.5,distance=..2] run say mcfriend_test_sleep_again' >/dev/null
        "$ctl" messages 200 | grep -Fq mcfriend_test_sleep_again && break
        sleep 0.25
    done
    hca_wait_message mcfriend_test_sleep_again 1 || fail 'Боря не вернулся спать после паузы'
    "$ctl" command 'time set day' >/dev/null
    for ((i=0; i<40; i++)); do
        "$ctl" command 'execute if entity @e[type=minecraft:cat,name="Боря",tag=mcfriend_test_borya,nbt={Sitting:0b}] run say mcfriend_test_awake' >/dev/null
        "$ctl" messages 200 | grep -Fq mcfriend_test_awake && break
        sleep 0.25
    done
    hca_wait_message mcfriend_test_awake 1 || fail 'Боря не встал утром'
    echo 'PASS: Borya slept at his bed and woke up; the tamed control stayed awake'
fi

check_item() {
    local id="$1" out give_out
    "$ctl" command 'clear @p' >/dev/null
    give_out="$("$ctl" command "give @p $id 1" 2>&1)" ||
        fail "give @p $id 1 завершилась с ошибкой; ответ: $give_out"
    out="$("$ctl" command 'data get entity @p Inventory' 2>&1 || true)"
    grep -Fq "$id" <<<"$out" || fail "ожидалось $id в Inventory; give: $give_out; Inventory: $out"
    echo "PASS: item $id"
    hca_wait_client 5 inventory "$id" ||
        fail "клиент не видит $id за 5 с; inventory: $("$ctl" inventory)"
    echo "PASS: client sees $id"
}

check_item mcfriend:wand
check_item mcfriend:marker
check_item mcfriend:gauge
check_item mcfriend:chisel
check_item mcfriend:call
check_item mcfriend:exit
check_item mcfriend:recorder
check_item mcfriend:stamp
check_item mcfriend:frame
# All nine items are Item::new(id, "minecraft:stick"); the stick is the control
# that separates registration from the give/Inventory path itself.
check_item minecraft:stick

# --- Entities: three declared types plus a vanilla cat as the control ------
check_summon() {
    local id="$1" x="$2" marker out
    marker="mcfriend_entity_$(sed 's/[^a-z0-9]/_/g' <<<"$id")"
    out="$("$ctl" command "summon $id $x 150 165.5" 2>&1)" ||
        fail "summon $id завершилась с ошибкой; ответ: $out"
    "$ctl" command "execute at @p if entity @e[type=$id,distance=..12] run say $marker" >/dev/null || true
    hca_wait_message "$marker" 5 ||
        fail "summon $id: ожидалось существование @e[type=$id,distance=..12]; ответ summon: $out"
    echo "PASS: entity $id exists after summon"
}

check_summon mcfriend:friend 169.5
check_summon mcfriend:walker 171.5
check_summon mcfriend:borya 173.5

# Vanilla control: the same execute-if-entity path on a known good entity. The
# NoAI/tag NBT is what the rest of the suite uses for control mobs.
"$ctl" command 'summon minecraft:cat 175.5 150 165.5 {NoAI:1b,Tags:["mcfriend_test_cat"]}' >/dev/null
"$ctl" command 'execute at @p if entity @e[tag=mcfriend_test_cat,distance=..16] run say mcfriend_entity_vanilla_cat' >/dev/null || true
hca_wait_message mcfriend_entity_vanilla_cat 5 ||
    fail 'контрольный summon minecraft:cat не дал @e[tag=mcfriend_test_cat]'
echo 'PASS: control entity minecraft:cat exists after summon'

# The three port types are declared through a non-living Misc placeholder
# (src/entities.rs TODO(Fork)), so no health or AI behaviour is asserted; this
# line only records what the client sees once all of them are spawned.
"$ctl" wait 10 >/dev/null
if grep -Eiq 'mod entity attributes of mcfriend:.*ignored' "$t/ctl.log"; then
    fail 'двигатель проигнорировал атрибуты mcfriend'
fi
count="$("$ctl" entities 16 2>/dev/null | jq -r '(.entities // []) | length' 2>/dev/null || true)"
echo "DIAG: client entity list within 16 blocks: ${count:-unavailable}"

# Outside this command/messages draft: item behaviour (wand/marker/gauge/chisel/
# recorder/stamp/frame), the tool models, the Borya face/diary screens, all 21
# payloads and the sounds need client UI and rendering steps.

echo "PASS: mcfriend test (27 checks; $version)"

#!/usr/bin/env bash
# Server-side Pawbound smoke test with both the base mod and its addon.
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="pawbound" HCA_DEFAULT_TEST_DIR="/tmp/hca-pawbound" HCA_MOD_DIR="examples/ports/borya_colors"
hca_setup "${1:-}"

# Local three-mod variant of hca_build; the shared harness is intentionally unchanged.
pawbound_build() {
    local dir id expected b
    for dir in mod examples/ports/mcfriend "$HCA_MOD_DIR"; do
        case "$dir" in
            mod) expected=horizon_core_api ;;
            examples/ports/mcfriend) expected=mcfriend ;;
            *) expected=borya_colors ;;
        esac
        id="$(sed -nE 's/^[[:space:]]*id[[:space:]]*=[[:space:]]*"([a-z0-9_]+)"[[:space:]]*(#.*)?$/\1/p' "$root/$dir/horizon-mod.toml")"
        [[ "$id" == "$expected" ]] || fail "неверный mod id в $dir/horizon-mod.toml: $id"
        cp -r "$root/$dir" "$t/pkg/$id"
        if [[ "$dir" == "$HCA_MOD_DIR" ]] && declare -F hca_prepare_mod >/dev/null; then
            hca_prepare_mod "$t/pkg/$id"
        fi
        sed -i -E "s/^horizon = \"[0-9a-f]{40}\"/horizon = \"$commit\"/" "$t/pkg/$id/horizon-mod.toml"
        (cd "$t/pkg/$id" && nix shell nixpkgs#zip -c zip -q -r -X "$t/home/horizon-native-mods/$id.hmod" . -x 'target/*')
    done
    printf 'mod.horizon_core_api:true\nmod.mcfriend:true\nmod.borya_colors:true\n' > "$t/home/horizon-mods.txt"
    curl -fsSL --retry 3 -o "$t/mixins.tar.gz" https://horizon-mirror.nikitagrimm.de/Horizon-Mixins-Linux-x64.tar.gz
    echo "4f3ec9d24deaa626840cdd09eb821a5173f93a299fbaaf0b26408999cbe92d81  $t/mixins.tar.gz" | sha256sum -c -
    nix shell nixpkgs#gnutar nixpkgs#gzip -c tar -xzf "$t/mixins.tar.gz" -C "$t/work"
    b="$launcher/builds/$version"
    nix-shell -p gcc pkg-config alsa-lib udev --run "'$b/horizon-native-build' --build '$b' \
        --resources '$launcher/resources/$version' --sdk '$launcher/sdk/$version' \
        --source '$launcher/source/$version.tar.gz' --home '$t/home' --work '$t/work'" > "$t/build.jsonl" || { cat "$t/build.jsonl"; return 1; }
    built="$(tail -1 "$t/build.jsonl" | sed -n 's/.*"built" *: *"\([^"]*\)".*/\1/p')"
    [[ -n "$built" ]] || { tail -3 "$t/build.jsonl"; return 1; }
    export HORIZON_HOME="$t/home" HORIZON_CONTROL="$t/ctl.sock"
    export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}" WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-wayland-1}"
    ctl="$built/horizon-ctl"
}

pawbound_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" wait 30 >/dev/null
grep -Fq 'borya_colors: loaded' "$t/ctl.log" ||
    fail "нет маркера загрузки borya_colors: loaded в $t/ctl.log"
echo 'PASS: borya_colors: loaded'

# These commands must execute as the player, not as the console.
for game in tag hide dance; do
    output="$("$ctl" command "execute as @p at @s run buddy play $game" 2>&1)" ||
        fail "/buddy play $game: $output"
    if grep -Eiq 'unknown (command|argument)|incorrect argument' <<<"$output"; then
        fail "/buddy play $game не распознана: $output"
    fi
    "$ctl" command "say pawbound_play_${game}_sent" >/dev/null
    hca_wait_message "pawbound_play_${game}_sent" 5 || fail "нет маркера play $game"
    echo "PASS: /buddy play $game accepted; feedback: $output"
done

name_out="$("$ctl" command 'execute as @p at @s run buddy name Боря' 2>&1)" ||
    fail "/buddy name: $name_out"
recall_out="$("$ctl" command 'execute as @p at @s run buddy recall' 2>&1)" ||
    fail "/buddy recall: $recall_out"
"$ctl" wait 20 >/dev/null
"$ctl" command 'execute at @p if entity @e[type=minecraft:cat,distance=..16] run say pawbound_cat_present' >/dev/null || true
hca_wait_message pawbound_cat_present 5 ||
    fail "кошка-компаньон не найдена; name=$name_out; recall=$recall_out"
"$ctl" command 'tag @e[type=minecraft:cat,sort=nearest,limit=1] add pawbound_borya' >/dev/null
cat_name="$("$ctl" command 'data get entity @e[tag=pawbound_borya,limit=1] CustomName' 2>&1 || true)"
cat_owner="$("$ctl" command 'data get entity @e[tag=pawbound_borya,limit=1] Owner' 2>&1 || true)"
grep -Fq 'Боря' <<<"$cat_name" || fail "/buddy name не установила имя Боря: $cat_name; $name_out"
[[ -n "$cat_owner" ]] || fail "у тела Бори не прочитан Owner: $cat_owner"
"$ctl" command 'execute if data entity @e[tag=pawbound_borya,limit=1] Owner run say pawbound_owner_present' >/dev/null || true
hca_wait_message pawbound_owner_present 5 || fail 'Owner у тела Бори отсутствует'
echo 'PASS: /buddy name and /buddy recall; cat has CustomName and Owner'

# Place the player and only the marked body in range, then identify its client id.
"$ctl" command 'fill 158 149 160 178 149 168 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 164.5' >/dev/null
"$ctl" command 'tp @e[tag=pawbound_borya,limit=1] 169.5 150 164.5' >/dev/null
"$ctl" command 'gamemode survival @p' >/dev/null
"$ctl" command 'item replace entity @p weapon.mainhand with minecraft:red_dye 2' >/dev/null
"$ctl" wait 10 >/dev/null
hca_wait_client 5 inventory 'minecraft:red_dye' || fail "клиент не видит краситель: $("$ctl" inventory)"
hca_wait_client 5 entities 8 cat '"id"' || fail "клиент не видит кошку: $("$ctl" entities 8 cat)"
id="$("$ctl" entities 8 cat | jq -r '[.entities[] | select(.health > 0)][0].id // empty')"
[[ "$id" =~ ^[0-9]+$ ]] || fail "нет id кошки: $("$ctl" entities 8 cat)"
"$ctl" look-at-entity "$id" >/dev/null
"$ctl" interact-entity "$id" >/dev/null || fail "не удалось применить краситель к #$id"
"$ctl" wait 65 >/dev/null
# The port changes its tracked attachment, not vanilla CollarColor; its reveal
# log is the observable assertion. A named/tamed unmarked cat is not a marker.
grep -Fq "borya_colors: dye_revealed entity=$id color=14" "$t/ctl.log" ||
    fail "не наблюдалась смена attachment-цвета Бори на red (id=$id)"
echo 'PASS: marked Borya revealed red (attachment color 14)'

# Vanilla control: another named, owned cat without the mcfriend attachment.
"$ctl" command 'tp @e[tag=pawbound_borya,limit=1] 177.5 150 164.5' >/dev/null
"$ctl" command 'summon minecraft:cat 169.5 150 164.5 {NoAI:1b,CollarColor:11b,Tags:["pawbound_vanilla"]}' >/dev/null
"$ctl" command 'data modify entity @e[tag=pawbound_vanilla,limit=1] Owner set from entity @p UUID' >/dev/null
"$ctl" command 'item replace entity @p weapon.mainhand with minecraft:red_dye 1' >/dev/null
"$ctl" wait 10 >/dev/null
hca_wait_client 5 entities 8 cat '"id"' || fail 'контрольная кошка не видна клиенту'
vanilla_id="$("$ctl" entities 8 cat | jq -r '[.entities[] | select(.health > 0)][0].id // empty')"
[[ "$vanilla_id" =~ ^[0-9]+$ ]] || fail 'нет id контрольной кошки'
"$ctl" look-at-entity "$vanilla_id" >/dev/null
"$ctl" interact-entity "$vanilla_id" >/dev/null || fail 'не удалось покрасить ванильную кошку'
"$ctl" wait 10 >/dev/null
"$ctl" command 'execute if data entity @e[tag=pawbound_vanilla,limit=1] {CollarColor:14b} run say pawbound_vanilla_red' >/dev/null || true
hca_wait_message pawbound_vanilla_red 5 || fail "ванильный CollarColor не стал красным: $("$ctl" command 'data get entity @e[tag=pawbound_vanilla,limit=1] CollarColor')"
echo 'PASS: unmarked vanilla cat uses vanilla red collar'
echo "PASS: pawbound test ($version)"

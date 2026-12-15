#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="world_atlas" HCA_DEFAULT_TEST_DIR="/tmp/hca-world-atlas" HCA_MOD_DIR="examples/ports/world_atlas"
hca_setup "${1:-}"

hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" wait 100 >/dev/null

# Vanilla message control for the chat-marker waits below.
"$ctl" command 'say world_atlas_vanilla_chat_control' >/dev/null
hca_wait_message 'world_atlas_vanilla_chat_control' || fail 'ванильное сообщение не дошло до клиента'
echo 'PASS: vanilla chat control'

"$ctl" chat '/atlas add HcaAtlasMarker 167 150 164 overworld' >/dev/null
hca_wait_message 'HcaAtlasMarker' 30 ||
    fail 'клиентская команда /atlas add не создала waypoint'
echo 'PASS: /atlas add created a waypoint'

atlas_file() {
    find "$t" -type f -path '*/world_atlas/*' -name "$1" -print -quit
}
waypoints="$(atlas_file waypoints.txt)"
[[ -n "$waypoints" ]] || fail "waypoints.txt не найден под $t"
grep -Fq $'167\t150\t164\t' "$waypoints" || fail "координаты waypoint не сохранены: $waypoints"
grep -Fq 'HcaAtlasMarker' "$waypoints" || fail "имя waypoint не сохранено: $waypoints"
echo "PASS: waypoint persisted in $waypoints"

region=''
for ((i = 0; i < 40; i++)); do
    region="$(find "$t" -type f -path '*/world_atlas/*' -name 'r.*.bin' -print -quit)"
    [[ -n "$region" ]] && break
    "$ctl" wait 10 >/dev/null
done
[[ -n "$region" ]] || fail 'сканер не сохранил ни одного региона карты'
echo "PASS: explored map region persisted in $region"

"$ctl" key m tap >/dev/null
hca_wait_client 30 screen '"screen"[[:space:]]*:[[:space:]]*"mod"' ||
    fail "M не открыла mod-screen: $("$ctl" screen)"
"$ctl" screenshot "$t/world-map.png" >/dev/null
[[ -s "$t/world-map.png" ]] || fail 'скриншот карты пуст'
"$ctl" key esc tap >/dev/null
hca_wait_client 30 screen '"screen"[[:space:]]*:[[:space:]]*"playing"' ||
    fail "Escape не закрыл mod-screen: $("$ctl" screen)"
# Vanilla screen control: the same ctl calls must observe and close an ordinary screen.
"$ctl" open-inventory >/dev/null
hca_wait_client 30 ui '"kind"[[:space:]]*:[[:space:]]*"slot"' ||
    fail "ванильный inventory не открылся: $("$ctl" ui)"
"$ctl" close >/dev/null
"$ctl" screenshot "$t/minimap.png" >/dev/null
[[ -s "$t/minimap.png" ]] || fail 'скриншот minimap пуст'
echo 'PASS: M opened the map; vanilla inventory control passed'

"$ctl" chat '[Atlas] HcaShared @ 170 151 166 minecraft:overworld' >/dev/null
hca_wait_message '[Import]' 30 || fail 'chat hook не добавил [Import] к shared waypoint'
"$ctl" chat '/atlas import' >/dev/null
hca_wait_message '[Atlas] Waypoint added' 30 || fail '/atlas import не принял shared waypoint'
grep -Fq 'HcaShared' "$waypoints" || fail 'импортированный waypoint не сохранён'
echo 'PASS: chat share and /atlas import'

"$ctl" command 'gamemode survival @p' >/dev/null
"$ctl" command 'kill @p' >/dev/null
"$ctl" wait 5 >/dev/null
"$ctl" respawn >/dev/null
"$ctl" wait 20 >/dev/null
grep -Fq 'Death' "$waypoints" || fail 'death waypoint не сохранён после vanilla kill/respawn'
echo 'PASS: vanilla death produced a death waypoint'

"$ctl" key n tap >/dev/null
"$ctl" wait 5 >/dev/null
"$ctl" screenshot "$t/minimap-off.png" >/dev/null
"$ctl" key n tap >/dev/null
"$ctl" wait 5 >/dev/null
"$ctl" screenshot "$t/minimap-on.png" >/dev/null
echo "PASS: world_atlas test (7 checks; $version; screenshots: $t/world-map.png, $t/minimap.png)"

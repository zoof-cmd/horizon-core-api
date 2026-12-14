#!/usr/bin/env bash
# Run on the laptop, not CI/lemon: this starts an isolated offscreen game.
# BlockUI has no block/item registrations; its F8 window checks that it loaded.
# Founding uses the real client path: interact -> BlockUI -> click-at -> packet.
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=minecolonies HCA_DEFAULT_TEST_DIR=/tmp/hca-minecolonies
hca_setup "${1:-}"

build_minecolonies() {
    local id dir mod_dir b receipt
    [[ "$commit" =~ ^[0-9a-f]{40}$ ]] || fail "missing SDK commit for $version"
    for id in horizon_core_api blockui domum_ornamentum structurize minecolonies; do
        if [[ "$id" == horizon_core_api ]]; then dir=mod; else dir="examples/ports/$id"; fi
        mod_dir="$t/pkg/$id"
        mkdir -p "$mod_dir"
        # Exclude local SDK links and build products without deleting anything in the checkout.
        (cd "$root/$dir" && tar --exclude='./target' --exclude='*/target' \
            --exclude='./.horizon' --exclude='*/.horizon' -cf - .) |
            tar -xf - -C "$mod_dir"
        sed -i -E "s/^horizon = \"[0-9a-f]{40}\"/horizon = \"$commit\"/" "$mod_dir/horizon-mod.toml"
        (cd "$mod_dir" && nix shell nixpkgs#zip -c zip -q -r -X \
            "$t/home/horizon-native-mods/$id.hmod" .)
    done
    printf 'mod.%s:true\n' horizon_core_api blockui domum_ornamentum structurize minecolonies \
        > "$t/home/horizon-mods.txt"
    curl -fsSL --retry 3 -o "$t/mixins.tar.gz" \
        https://horizon-mirror.nikitagrimm.de/Horizon-Mixins-Linux-x64.tar.gz
    echo "4f3ec9d24deaa626840cdd09eb821a5173f93a299fbaaf0b26408999cbe92d81  $t/mixins.tar.gz" | sha256sum -c -
    nix shell nixpkgs#gnutar nixpkgs#gzip -c tar -xzf "$t/mixins.tar.gz" -C "$t/work"
    b="$launcher/builds/$version"
    nix-shell -p gcc pkg-config alsa-lib udev --run "'$b/horizon-native-build' --build '$b' \
        --resources '$launcher/resources/$version' --sdk '$launcher/sdk/$version' \
        --source '$launcher/source/$version.tar.gz' --home '$t/home' --work '$t/work'" \
        > "$t/build.jsonl" || { cat "$t/build.jsonl"; fail "native build"; }
    built="$(tail -1 "$t/build.jsonl" | jq -r '.built // empty')"
    [[ -n "$built" && -x "$built/horizon-ctl" ]] || fail "no built game: $(tail -3 "$t/build.jsonl")"
    receipt="$built/native-mods.json"
    [[ -f "$receipt" ]] || fail "missing $receipt"
    jq -e '[.left_out[]?.id | select(. == "horizon_core_api" or . == "blockui" or
        . == "domum_ornamentum" or . == "structurize" or . == "minecolonies")] | length == 0' \
        "$receipt" >/dev/null || fail "a required mod was left out: $(cat "$receipt")"
    export HORIZON_HOME="$t/home" HORIZON_CONTROL="$t/ctl.sock"
    export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}" WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-wayland-1}"
    ctl="$built/horizon-ctl"
}

check_registration_log() {
    local logs
    logs="$("$ctl" logs --lines 20000 | jq -er '.text')"
    if grep -Ei 'mod (blockui|domum_ornamentum|structurize|minecolonies|horizon_core_api) (refused registration|.*panicked|.*failed)' <<< "$logs"; then
        fail "mod registration or loading failed; inspect $t/home/logs/latest.log"
    fi
}

check_item() {
    local id="$1" inventory
    "$ctl" command 'clear @p' >/dev/null
    "$ctl" command "give @p $id 1" >/dev/null
    inventory="$("$ctl" command 'data get entity @p Inventory')"
    grep -Fq "$id" <<< "$inventory" || fail "item $id missing: $inventory"
    echo "PASS: item $id"
}

check_block() {
    local x="$1" id="$2" marker="hca_mc_block_$1"
    "$ctl" command "setblock $x 150 160 $id" >/dev/null
    "$ctl" command "execute if block $x 150 160 $id run say $marker" >/dev/null
    hca_wait_message "$marker" 10 || fail "block $id was not registered or placed"
    echo "PASS: block $id"
}

build_minecolonies
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" wait 30 >/dev/null
check_registration_log

# F8 is BlockUI's packaged dev window. BlockUI declares no blocks or items.
"$ctl" key f8 tap >/dev/null
hca_wait_client 20 screen '"screen"[[:space:]]*:[[:space:]]*"mod"' ||
    fail "BlockUI F8 window did not open: $("$ctl" screen)"
"$ctl" key esc tap >/dev/null
hca_wait_client 10 screen '"screen"[[:space:]]*:[[:space:]]*"playing"' ||
    fail "BlockUI F8 window did not close"
echo "PASS: BlockUI dev window"

"$ctl" command 'fill 158 149 158 178 149 172 minecraft:stone' >/dev/null
"$ctl" command 'fill 158 150 158 178 158 172 minecraft:air' >/dev/null
"$ctl" command 'tp @p 167.5 150 164.5' >/dev/null
"$ctl" wait 20 >/dev/null
for item in domum_ornamentum:architectscutter domum_ornamentum:beige_bricks \
    structurize:caliper structurize:sceptersteel \
    minecolonies:blockhutbuilder minecolonies:supplycampdeployer; do
    check_item "$item"
done
check_block 160 domum_ornamentum:architectscutter
check_block 161 domum_ornamentum:beige_bricks
check_block 162 structurize:blocksolidsubstitution
check_block 163 structurize:blocksubstitution
check_block 164 minecolonies:blockhutbuilder
check_block 165 minecolonies:blockhutcitizen

"$ctl" command 'clear @p' >/dev/null
"$ctl" command 'give @p minecolonies:blockhuttownhall 1' >/dev/null
hca_wait_client 10 inventory 'minecolonies:blockhuttownhall' ||
    fail "town hall item did not reach client"
"$ctl" place 169 150 165 --item minecolonies:blockhuttownhall >/dev/null
hca_wait_client 20 block 169 150 165 'minecolonies:blockhuttownhall' ||
    fail "town hall was not placed: $("$ctl" block 169 150 165)"
"$ctl" interact 169 150 165 >/dev/null
hca_wait_client 20 screen '"screen"[[:space:]]*:[[:space:]]*"mod"' ||
    fail "founding window did not open: $("$ctl" screen); $("$ctl" messages 100)"

# Window XML: 400x244, input [100,70,200,18], create [115,210,169,17].
# runtime.rs uses OVERSIZED_VANILLA and centres against at least 320x240 GUI pixels.
# `ui` reports gui_size; image buttons have no widget id, so click-at is intentional.
ui="$("$ctl" ui)"
points="$(jq -er '
    .gui_size as [$w, $h] |
    select(($w | type) == "number" and ($h | type) == "number") |
    (if $w < 320 then 320 else $w end) as $sw |
    (if $h < 240 then 240 else $h end) as $sh |
    ([$sw / 400, $sh / 244] | min) as $fit |
    (if $fit < 1 then $fit else ($fit | floor) end) as $scale |
    (($sw - 400 * $scale) / 2 | floor) as $x |
    (($sh - 244 * $scale) / 2 | floor) as $y |
    [$x + 200 * $scale, $y + 79 * $scale,
     $x + 199.5 * $scale, $y + 218.5 * $scale] | @tsv' <<< "$ui")" ||
    fail "no GUI size in $ui"
read -r input_x input_y create_x create_y <<< "$points"
"$ctl" click-at "$input_x" "$input_y" >/dev/null
"$ctl" key ctrl down >/dev/null
"$ctl" key a tap >/dev/null
"$ctl" key ctrl up >/dev/null
"$ctl" type HcaColony >/dev/null
"$ctl" click-at "$create_x" "$create_y" >/dev/null
hca_wait_client 15 screen '"screen"[[:space:]]*:[[:space:]]*"playing"' ||
    fail "create did not close the window: $("$ctl" screen)"

# The server loads the initial claim asynchronously, then sends command feedback.
colony_id=""
for _ in {1..30}; do
    list="$("$ctl" command 'execute as @p at @s run mc colony list')"
    colony_id="$(jq -r '.chat[]?' <<< "$list" |
        sed -nE 's/.*ID: ([0-9]+) Name: HcaColony .*/\1/p' | head -1)"
    [[ -n "$colony_id" ]] && break
    "$ctl" wait 40 >/dev/null
done
[[ "$colony_id" =~ ^[1-9][0-9]*$ ]] || fail "colony not created: ${list:-no response}; $("$ctl" messages 100)"
info="$("$ctl" command "execute as @p at @s run mc colony info $colony_id")"
grep -Fq "ID: $colony_id Name: HcaColony" <<< "$info" || fail "colony info mismatch: $info"
echo "PASS: founded HcaColony (id=$colony_id)"

citizen=""
for _ in {1..35}; do
    citizen="$("$ctl" entities 32 minecolonies:citizen)"
    jq -e '[.entities[] | select(.type == "minecolonies:citizen")] | length > 0' \
        <<< "$citizen" >/dev/null && break
    "$ctl" wait 100 >/dev/null
done
jq -e '[.entities[] | select(.type == "minecolonies:citizen")] | length > 0' \
    <<< "$citizen" >/dev/null || fail "initial citizen did not appear: $citizen"
echo 'PASS: initial citizen appeared'
check_registration_log

"$ctl" save >/dev/null
"$ctl" quit >/dev/null
pid="$(jq -er '.launch.pid | select(type == "number")' "$t/launch.json")"
for _ in {1..60}; do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
kill -0 "$pid" 2>/dev/null && fail "game did not exit after saving: $pid"
hca_launch --world HcaTest --wait --offscreen --no-pause
"$ctl" wait 30 >/dev/null
check_registration_log
restored="$("$ctl" command "execute as @p at @s run mc colony info $colony_id")"
grep -Fq "ID: $colony_id Name: HcaColony" <<< "$restored" ||
    fail "colony did not survive restart: $restored"
echo "PASS: MineColonies founding, citizen and persistence ($version)"

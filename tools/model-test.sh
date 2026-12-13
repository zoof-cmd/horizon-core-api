#!/usr/bin/env bash
# In-game check of the Blockbench model path: the consumer draws pigs with its own .geo.json model and
# .animation.json clip; after the ordinary checks, four screenshots of one pig on a stone platform.
# In-game check of the library with the test consumer, isolated from the player's own game:
# a throwaway game home, its own control socket, offscreen (no window shown, the pointer is never taken).
#
# Usage: tools/game-test.sh [VERSION]   (VERSION: an installed launcher build, e.g. nightly-2026-12-03-7c2220d)
# Needs: the launcher's build, resources, SDK and source of VERSION (read only), nix-shell (NixOS), a Wayland
# session (winit needs a display even offscreen). Passes when the consumer's chat report shows equal
# Fabric and NeoForge counts and one join.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
launcher="${HORIZON_LAUNCHER_DATA:-$HOME/.local/share/ElyHorizon/horizon}"
version="${1:-$(ls "$launcher/sdk" | grep '^nightly-' | sort | tail -1)}"
commit="$(sed -n 's/.*"commit": *"\([0-9a-f]\{40\}\)".*/\1/p' "$launcher/sdk/$version/horizon-prebuilt.json")"
t="${HCA_TEST_DIR:-/tmp/hca-test}"
mixins_sha=4f3ec9d24deaa626840cdd09eb821a5173f93a299fbaaf0b26408999cbe92d81

rm -rf "$t"
mkdir -p "$t/home/horizon-native-mods" "$t/work" "$t/pkg"
for p in mod:horizon_core_api examples/consumer:hca_consumer; do
    dir="${p%%:*}" id="${p##*:}"
    cp -r "$root/$dir" "$t/pkg/$id"
    sed -i -E "s/^horizon = \"[0-9a-f]{40}\"/horizon = \"$commit\"/" "$t/pkg/$id/horizon-mod.toml"
    (cd "$t/pkg/$id" && nix shell nixpkgs#zip -c zip -q -r -X "$t/home/horizon-native-mods/$id.hmod" . -x 'target/*')
done
printf 'mod.horizon_core_api:true\nmod.hca_consumer:true\n' > "$t/home/horizon-mods.txt"

curl -fsSL --retry 3 -o "$t/mixins.tar.gz" https://horizon-mirror.nikitagrimm.de/Horizon-Mixins-Linux-x64.tar.gz
echo "$mixins_sha  $t/mixins.tar.gz" | sha256sum -c -
nix shell nixpkgs#gnutar nixpkgs#gzip -c tar -xzf "$t/mixins.tar.gz" -C "$t/work"

b="$launcher/builds/$version"
nix-shell -p gcc pkg-config alsa-lib udev --run "'$b/horizon-native-build' --build '$b' \
    --resources '$launcher/resources/$version' --sdk '$launcher/sdk/$version' \
    --source '$launcher/source/$version.tar.gz' --home '$t/home' --work '$t/work'" > "$t/build.jsonl"
built="$(tail -1 "$t/build.jsonl" | sed -n 's/.*"built" *: *"\([^"]*\)".*/\1/p')"
test -n "$built" || { tail -3 "$t/build.jsonl"; exit 1; }

export HORIZON_HOME="$t/home" HORIZON_CONTROL="$t/ctl.sock"
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}" WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-wayland-1}"
ctl="$built/horizon-ctl"
cd "$t"
"$ctl" launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause \
    --resources "$launcher/resources/$version" > "$t/launch.json"
trap '"$ctl" quit >/dev/null 2>&1 || true' EXIT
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
sleep 30
"$ctl" screenshot "$t/shot.png" >/dev/null
report="$("$ctl" messages 20 | grep -o 'hca_consumer: server ticks fabric=600[^"]*' | head -1)"
echo "${report:-no 600-tick report}"
[[ "$report" =~ fabric=([0-9]+)\ forge=([0-9]+)\;\ client\ ticks\ fabric=([0-9]+)\ forge=([0-9]+)\;\ joins\ fabric=1\ forge=1 ]] \
    && [[ "${BASH_REMATCH[1]}" == "${BASH_REMATCH[2]}" && "${BASH_REMATCH[3]}" == "${BASH_REMATCH[4]}" ]] \
    && echo "PASS ($version, screenshot $t/shot.png)" || { echo FAIL; exit 1; }
# Model scene: one NoAI pig four blocks east, turned so its side faces the player; chat fades first.
"$ctl" command "kill @e[type=!player]" >/dev/null
"$ctl" command "fill 160 149 158 176 149 172 minecraft:stone" >/dev/null
"$ctl" command "summon minecraft:pig 171.5 150 165.5 {NoAI:1b,Rotation:[0f,0f],Tags:[\"hca_view\"]}" >/dev/null
"$ctl" command "tp @p 167.5 150 165.5 facing entity @e[tag=hca_view,limit=1]" >/dev/null
sleep 12
for i in 1 2 3 4; do "$ctl" screenshot "$t/pig$i.png" >/dev/null; sleep 0.4; done
echo "model shots: $t/pig1.png .. pig4.png"

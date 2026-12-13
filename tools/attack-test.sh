#!/usr/bin/env bash
# End-to-end check of attack cancellation in an isolated game home.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
launcher="${HORIZON_LAUNCHER_DATA:-$HOME/.local/share/ElyHorizon/horizon}"
version="${1:-nightly-2026-12-13-83fb8bb}"
commit="$(sed -n 's/.*"commit": *"\([0-9a-f]\{40\}\)".*/\1/p' "$launcher/sdk/$version/horizon-prebuilt.json")"
base="${HCA_TEST_DIR:-/tmp/hca-attack}"
mkdir -p "$base"
t="$(mktemp -d "$base/run.XXXXXXXX")"
mkdir -p "$t/home/horizon-native-mods" "$t/work" "$t/pkg"
echo "test directory: $t"
trap 'rc=$?; if (( rc != 0 )); then echo "FAIL: attack test (exit $rc)"; fi; if [[ -n "${ctl:-}" && -S "${HORIZON_CONTROL:-}" ]]; then "$ctl" quit >/dev/null 2>&1 || true; fi' EXIT

for p in mod:horizon_core_api examples/consumer:hca_consumer; do
    dir="${p%%:*}" id="${p##*:}"
    cp -r "$root/$dir" "$t/pkg/$id"
    sed -i -E "s/^horizon = \"[0-9a-f]{40}\"/horizon = \"$commit\"/" "$t/pkg/$id/horizon-mod.toml"
    (cd "$t/pkg/$id" && nix shell nixpkgs#zip -c zip -q -r -X "$t/home/horizon-native-mods/$id.hmod" . -x 'target/*')
done
printf 'mod.horizon_core_api:true\nmod.hca_consumer:true\n' > "$t/home/horizon-mods.txt"

mixins_sha=4f3ec9d24deaa626840cdd09eb821a5173f93a299fbaaf0b26408999cbe92d81
curl -fsSL --retry 3 -o "$t/mixins.tar.gz" https://horizon-mirror.nikitagrimm.de/Horizon-Mixins-Linux-x64.tar.gz
echo "$mixins_sha  $t/mixins.tar.gz" | sha256sum -c -
nix shell nixpkgs#gnutar nixpkgs#gzip -c tar -xzf "$t/mixins.tar.gz" -C "$t/work"

b="$launcher/builds/$version"
nix-shell -p gcc pkg-config alsa-lib udev --run "'$b/horizon-native-build' --build '$b' \
    --resources '$launcher/resources/$version' --sdk '$launcher/sdk/$version' \
    --source '$launcher/source/$version.tar.gz' --home '$t/home' --work '$t/work'" > "$t/build.jsonl" || { cat "$t/build.jsonl"; exit 1; }
built="$(tail -1 "$t/build.jsonl" | sed -n 's/.*"built" *: *"\([^"]*\)".*/\1/p')"
test -n "$built" || { tail -3 "$t/build.jsonl"; exit 1; }

export HORIZON_HOME="$t/home" HORIZON_CONTROL="$t/ctl.sock"
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}" WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-wayland-1}"
ctl="$built/horizon-ctl"
cd "$t"
"$ctl" launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause \
    --resources "$launcher/resources/$version" > "$t/launch.json"

fail() { echo "FAIL: $*"; exit 1; }

fail() { echo "FAIL: $*"; exit 1; }
"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'summon minecraft:armor_stand 169.5 150 165.5 {NoGravity:1b,Tags:["hca_protected"]}' >/dev/null
"$ctl" wait 10 >/dev/null
"$ctl" look-at 169.5 150.9 165.5 >/dev/null
for _ in 1 2 3; do "$ctl" attack >/dev/null; "$ctl" wait 12 >/dev/null; done
stand="$("$ctl" command 'data get entity @e[tag=hca_protected,limit=1]')"
grep -q 'data:' <<< "$stand" || fail "protected armor stand missing: $stand"
echo 'PASS: protected armor stand survived repeated attacks'
"$ctl" command 'kill @e[tag=hca_protected]' >/dev/null
"$ctl" wait 30 >/dev/null
"$ctl" command 'summon minecraft:pig 169.5 150 165.5 {NoAI:1b,Tags:["hca_pig_target"]}' >/dev/null
"$ctl" wait 10 >/dev/null
id="$("$ctl" entities 6 pig | jq -r '[.entities[] | select(.health > 0)][0].id // empty')"
[[ "$id" =~ ^[0-9]+$ ]] || fail 'pig missing'
"$ctl" look-at-entity "$id" >/dev/null
"$ctl" attack "$id" >/dev/null
"$ctl" wait 5 >/dev/null
pig="$("$ctl" command 'data get entity @e[tag=hca_pig_target,limit=1] Health')"
grep -Fq 'data: 9.0f' <<< "$pig" || fail "pig health did not fall: $pig"
echo 'PASS: pig took damage'
"$ctl" command 'kill @e[tag=hca_pig_target]' >/dev/null
"$ctl" wait 40 >/dev/null
"$ctl" command 'summon minecraft:armor_stand 169.5 150 165.5 {NoGravity:1b,Tags:["hca_allow"]}' >/dev/null
"$ctl" wait 10 >/dev/null
allowed_before="$("$ctl" command "data get entity @e[tag=hca_allow,limit=1]")"
grep -q "data:" <<< "$allowed_before" || fail "allowed armor stand was not spawned: $allowed_before"
"$ctl" wait 10 >/dev/null
"$ctl" look-at 169.5 150.9 165.5 >/dev/null
for _ in 1 2 3; do "$ctl" attack >/dev/null; "$ctl" wait 12 >/dev/null; done
stand="$("$ctl" command 'data get entity @e[tag=hca_allow,limit=1]' || true)"
if grep -q 'data:' <<< "$stand"; then fail "allowed armor stand survived: $stand"; fi
echo 'PASS: receiving-cancelled listener allowed tagged stand to break'
echo "PASS: attack test ($version)"

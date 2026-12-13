#!/usr/bin/env bash
# End-to-end check of server data reload in an isolated game home.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
launcher="${HORIZON_LAUNCHER_DATA:-$HOME/.local/share/ElyHorizon/horizon}"
version="${1:-nightly-2026-12-13-83fb8bb}"
commit="$(sed -n 's/.*"commit": *"\([0-9a-f]\{40\}\)".*/\1/p' "$launcher/sdk/$version/horizon-prebuilt.json")"
base="${HCA_TEST_DIR:-/tmp/hca-reload}"
mkdir -p "$base"
t="$(mktemp -d "$base/run.XXXXXXXX")"
mkdir -p "$t/home/horizon-native-mods" "$t/work" "$t/pkg"
echo "test directory: $t"
trap 'rc=$?; if (( rc != 0 )); then echo "FAIL: reload test (exit $rc)"; fi; if [[ -n "${ctl:-}" && -S "${HORIZON_CONTROL:-}" ]]; then "$ctl" quit >/dev/null 2>&1 || true; fi' EXIT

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


"$ctl" wait 40 >/dev/null
before="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: reload=1 greeting=Hello from the data pack' <<< "$before" || {
    echo "FAIL: initial greeting not loaded: $before"; exit 1;
}
echo 'PASS: greeting loaded from packaged data on join'
"$ctl" command 'reload' >/dev/null
"$ctl" wait 100 >/dev/null
after="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: reload=2 greeting=Hello from the data pack' <<< "$after" || {
    echo "FAIL: reload listener did not publish greeting again: $after"; exit 1;
}
echo 'PASS: reload listener read and published the greeting again'
echo "PASS: reload test ($version)"

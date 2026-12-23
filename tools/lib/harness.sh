#!/usr/bin/env bash
# Shared setup for isolated Horizon game tests. Source from a test script.

fail() { echo "FAIL: $*"; exit 1; }

# Poll a ctl command until its output matches the final extended grep pattern.
# An optional leading timeout is in seconds (default 5); failed reads retry.
hca_wait_client() {
    local LC_ALL=C timeout=5 pattern output end
    if [[ "${1:-}" =~ ^[0-9]+$ ]]; then
        timeout="$1"
        shift
    fi
    (( $# >= 2 )) || return 2
    pattern="${!#}"
    set -- "${@:1:$(($# - 1))}"
    end=$(( ${EPOCHREALTIME/./} + 10#$timeout * 1000000 ))
    while :; do
        output="$("$ctl" "$@" 2>&1)" || true
        grep -Eq -- "$pattern" <<< "$output" && return 0
        (( ${EPOCHREALTIME/./} >= end )) && return 1
        sleep 0.25
    done
}

hca_setup() {
    root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
    launcher="${HORIZON_LAUNCHER_DATA:-$HOME/.local/share/ElyHorizon/horizon}"
    if [[ -n "${HCA_RELEASE+x}" ]]; then
        [[ -n "$HCA_RELEASE" ]] || fail "HCA_RELEASE is empty"
        [[ -z "${1:-}" || "$1" == "$HCA_RELEASE" ]] || fail "release argument conflicts with HCA_RELEASE"
        version="$HCA_RELEASE"
    else
        version="${1:-$(ls "$launcher/sdk" | grep '^nightly-' | sort | tail -1)}"
    fi
    [[ -n "$version" && "$version" != . && "$version" != .. && "$version" != */* ]] || fail "invalid release: $version"
    [[ -f "$launcher/sdk/$version/horizon-prebuilt.json" ]] || fail "missing SDK metadata for release: $version"
    commit="$(sed -n 's/.*"commit": *"\([0-9a-f]\{40\}\)".*/\1/p' "$launcher/sdk/$version/horizon-prebuilt.json")"
    [[ "$commit" =~ ^[0-9a-f]{40}$ ]] || fail "invalid SDK commit for release: $version"
    base="${HCA_TEST_DIR:-${HCA_DEFAULT_TEST_DIR:-/tmp/hca-test}}"
    mkdir -p "$base"
    base="$(cd "$base" && pwd -P)"
    t="$(mktemp -d "$base/run.XXXXXXXX")"
    mkdir -p "$t/home/horizon-native-mods" "$t/work" "$t/pkg"
    echo "test directory: $t"
    trap 'hca_cleanup $?' EXIT
}

hca_build() {
    local dir id b mod_dir="${HCA_MOD_DIR:-examples/consumer}" mod_id
    mod_id="$(sed -nE 's/^[[:space:]]*id[[:space:]]*=[[:space:]]*"([a-z0-9_]+)"[[:space:]]*(#.*)?$/\1/p' "$root/$mod_dir/horizon-mod.toml")"
    [[ "$mod_id" =~ ^[a-z0-9_]+$ && "$mod_id" != horizon_core_api ]] || fail "invalid mod id in $mod_dir/horizon-mod.toml"
    for dir in mod "$mod_dir"; do
        if [[ "$dir" == mod ]]; then id=horizon_core_api; else id="$mod_id"; fi
        cp -r "$root/$dir" "$t/pkg/$id"
        sed -i -E "s/^horizon = \"[0-9a-f]{40}\"/horizon = \"$commit\"/" "$t/pkg/$id/horizon-mod.toml"
        [[ "$(sed -nE 's/^horizon = "([0-9a-f]{40})".*$/\1/p' "$t/pkg/$id/horizon-mod.toml")" == "$commit" ]] || fail "could not pin $id to SDK commit"
        (cd "$t/pkg/$id" && nix shell nixpkgs#zip -c zip -q -r -X "$t/home/horizon-native-mods/$id.hmod" . -x 'target/*')
    done
    printf 'mod.horizon_core_api:true\nmod.%s:true\n' "$mod_id" > "$t/home/horizon-mods.txt"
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

hca_launch() {
    cd "$t"
    "$ctl" launch "$@" --resources "$launcher/resources/$version" > "$t/launch.json"
}

# Poll the recent message history for a literal marker. Timeout is whole seconds.
hca_wait_message() {
    local marker="$1" timeout="${2:-5}" out i
    [[ "$timeout" =~ ^[0-9]+$ ]] || { echo "invalid message timeout: $timeout" >&2; return 1; }
    for ((i=0; i<=timeout*4; i++)); do
        out="$("$ctl" messages 200)" || return 1
        grep -Fq -- "$marker" <<< "$out" && return 0
        (( i == timeout*4 )) || sleep 0.25
    done
    echo "message not found: $marker; last messages: $out" >&2
    return 1
}

# Preserve failed runs, or all runs with HCA_KEEP=1. Quit and wait for this
# isolated game's process before removing only the directory made by mktemp.
hca_cleanup() {
    local rc="$1" i
    if (( rc != 0 )); then echo "FAIL: ${HCA_TEST_NAME:-game} test (exit $rc)"; fi
    if [[ -n "${ctl:-}" && -S "${HORIZON_CONTROL:-}" ]]; then
        "$ctl" quit >/dev/null 2>&1 || true
    fi
    if (( rc == 0 )) && [[ "${HCA_KEEP:-0}" != 1 && -n "${t:-}" && -n "${base:-}" ]]; then
        if [[ -n "${built:-}" ]]; then
            for ((i=0; i<60; i++)); do
                pgrep -f -- "$built/horizon-client" >/dev/null || break
                sleep 1
            done
            if pgrep -f -- "$built/horizon-client" >/dev/null; then
                echo "Keeping $t: game has not exited" >&2
                return
            fi
        fi
        if [[ "$t" == "$base"/run.* && -d "$t" && ! -L "$t" ]]; then
            cd / || return
            rm -rf -- "$t" || echo "Could not remove $t" >&2
        fi
    fi
}

#!/usr/bin/env bash
# Offline regression checks: bash tools/lib/check-harness-local.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
export HORIZON_LAUNCHER_DATA="$tmp/launcher" HCA_TEST_DIR="$tmp/runs" HCA_KEEP=1
sha=0123456789abcdef0123456789abcdef01234567
mkdir -p "$HORIZON_LAUNCHER_DATA/sdk/official" "$HORIZON_LAUNCHER_DATA/sdk/nightly-z"
printf '{"commit": "%s"}\n' "$sha" > "$HORIZON_LAUNCHER_DATA/sdk/official/horizon-prebuilt.json"
printf '{"commit": "%040d"}\n' 0 > "$HORIZON_LAUNCHER_DATA/sdk/nightly-z/horizon-prebuilt.json"

(
    source "$root/tools/lib/harness.sh"
    export HCA_RELEASE=official
    hca_setup ""
    [[ "$version" == official && "$commit" == "$sha" ]]
    # Stub external build tools; exercise the actual package manifest rewrite.
    curl() { :; }
    sha256sum() { :; }
    nix() { :; }
    nix-shell() { printf '{"built": "/offline/build"}\n'; }
    hca_build
    for manifest in "$t/pkg/horizon_core_api/horizon-mod.toml" "$t/pkg/hca_consumer/horizon-mod.toml"; do
        grep -Fxq "horizon = \"$sha\"" "$manifest"
    done
)
if (
    source "$root/tools/lib/harness.sh"
    export HCA_RELEASE=official
    hca_setup nightly-z
); then echo 'FAIL: conflicting releases accepted' >&2; exit 1; fi
if (
    source "$root/tools/lib/harness.sh"
    export HCA_RELEASE=missing
    hca_setup ""
); then echo 'FAIL: missing release accepted' >&2; exit 1; fi
mkdir -p "$tmp/fixture/mod" "$tmp/fixture/examples/consumer"
cp "$root/mod/horizon-mod.toml" "$tmp/fixture/mod/"
cp "$root/examples/consumer/horizon-mod.toml" "$tmp/fixture/examples/consumer/"
sed -i 's/^horizon = .*/horizon = "unrecognized"/' "$tmp/fixture/mod/horizon-mod.toml"
if (
    source "$root/tools/lib/harness.sh"
    export HCA_RELEASE=official
    hca_setup ""
    root="$tmp/fixture"
    hca_build
); then echo 'FAIL: unpinnable manifest accepted' >&2; exit 1; fi
printf '{"commit": "bad"}\n' > "$HORIZON_LAUNCHER_DATA/sdk/official/horizon-prebuilt.json"
if (
    source "$root/tools/lib/harness.sh"
    export HCA_RELEASE=official
    hca_setup ""
); then echo 'FAIL: malformed commit accepted' >&2; exit 1; fi
for script in "$root"/tools/*-test.sh "$root/tools/lib/harness.sh"; do
    bash -n "$script"
    if LC_ALL=C grep -n $'\x01' "$script"; then echo "FAIL: control byte in $script" >&2; exit 1; fi
    if grep -nE '(^|[[:space:]|;&(])(python[0-9.]*|awk)([[:space:]]|$)' "$script"; then
        echo "FAIL: forbidden data-processing command in $script" >&2; exit 1
    fi
done
for script in food nbt-hash; do
    eval "$(grep '^field()' "$root/tools/$script-test.sh")"
    [[ "$(field 'value=hello other=world' value)" == hello ]]
done
echo 'PASS: offline harness checks'

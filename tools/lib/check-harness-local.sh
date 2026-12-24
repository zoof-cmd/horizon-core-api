#!/usr/bin/env bash
# Offline regression checks: bash tools/lib/check-harness-local.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
export HORIZON_LAUNCHER_HOME="$tmp/launcher" HCA_TEST_DIR="$tmp/runs" HCA_KEEP=1
export HCA_RELEASE=official HCA_INSTANCE=test HCA_SDK_DIR="$tmp/sdk"
source "$root/tools/lib/harness.sh"
mkdir -p "$HCA_SDK_DIR"
metadata="$HCA_SDK_DIR/horizon-prebuilt.json"
sha=fe2aeab55844548807f4d4569ef6d4eae54906b1
printf '  "commit": "%s",\n' "$sha" > "$metadata"
if (hca_release); then fail 'accepted fabricated metadata'; fi
# Stub only file hashes for synthetic fixtures.
sha256sum() { cat >/dev/null; }
if (hca_release nightly-z); then fail 'conflicting argument accepted'; fi
if (unset HCA_RELEASE; hca_release); then fail 'missing release accepted'; fi
if (HCA_SDK_DIR="$tmp/missing" hca_release); then fail 'missing SDK accepted'; fi
for wrong in bad 0123456789abcdef0123456789abcdef01234567; do
    printf '  "commit": "%s",\n' "$wrong" > "$metadata"
    if (hca_release); then fail 'wrong commit accepted'; fi
done
printf '  "commit": "%s",\n' "$sha" > "$metadata"
(
    hca_setup official
    [[ "$version" == official && "$commit" == "$sha" ]]
    mkdir -p "$launcher/versions/official/resources" "$launcher/versions/native-test"
    for bin in horizon-ctl horizon-client; do
        : > "$launcher/versions/native-test/$bin"
        chmod +x "$launcher/versions/native-test/$bin"
    done
    nix() { :; }
    horizon-launcher() {
        [[ "$*" == "native-build $t/pkg --instance test --version official" ]] || return 1
        echo 'native-test built and selected for its instance.'
    }
    root="$tmp/fixture"
    mkdir -p "$root/mod" "$root/examples/consumer"
    printf 'horizon = "%s"\n' "$sha" > "$root/mod/horizon-mod.toml"
    printf 'id = "hca_consumer"\nhorizon = "%s"\n' "$sha" > "$root/examples/consumer/horizon-mod.toml"
    hca_build
    [[ "$built" == "$launcher/versions/native-test" ]]
    printf '{"launch":{"pid":42}}' > "$t/launch.json"
    [[ "$(hca_launch_pid)" == 42 ]]
    printf 'horizon = "%040d"\n' 0 > "$root/mod/horizon-mod.toml"
    if (hca_setup official; root="$tmp/fixture"; hca_build); then fail 'rewrote mismatched manifest'; fi
)
entities='{"entities":[{"health":0,"id":1},{"health":30.0,"id":2,"pos":[173,2,164]},{"id":3,"health":10,"pos":[169.5,2,164.5]}]}'
[[ "$(hca_entity first <<< "$entities")" == 2 ]]
[[ "$(hca_entity nearest <<< "$entities")" == 3 ]]
hca_entity restored <<< "$entities"
hca_entity stationary <<< "$entities"
if hca_entity absent 1 <<< "$entities"; then fail 'dead entity omitted'; fi
hca_entity absent 1 <<< '{"entities":[]}'
[[ "$(hca_diamond <<< '{"widgets":[{"kind":"slot","bounds":[2,3,4,5],"stack":{"item":"minecraft:diamond"}}]}')" == '10 11' ]]
for script in "$root"/tools/*-test.sh "$root"/tools/lib/*.sh "$root/tools/run-game-tests.sh"; do
    bash -n "$script"
    if LC_ALL=C grep -n $'\x01' "$script"; then echo "FAIL: control byte in $script" >&2; exit 1; fi
    if grep -nE '(^|[[:space:]|;&(])(python[0-9.]*|awk|jq)([[:space:]]|$)' "$script"; then
        echo "FAIL: forbidden data-processing command in $script" >&2; exit 1
    fi
done
for script in food nbt-hash; do
    eval "$(grep '^field()' "$root/tools/$script-test.sh")"
    [[ "$(field 'value=hello other=world' value)" == hello ]]
done
echo 'PASS: offline harness checks'

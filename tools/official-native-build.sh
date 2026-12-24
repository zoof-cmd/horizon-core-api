#!/usr/bin/env bash
# Prepared, isolated official launcher installation; no game launch.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
[[ "$(uname -s)" == Linux && "$(uname -m)" == x86_64 ]] || { echo 'Requires Linux x86_64' >&2; exit 1; }
: "${HORIZON_LAUNCHER_HOME:?set an isolated absolute launcher home}"
: "${HCA_RELEASE:?set the exact installed release name}"
: "${HCA_INSTANCE:?set the isolated instance name}"
: "${HCA_LAUNCHER:?set the absolute path of a verified official launcher}"
[[ "$HORIZON_LAUNCHER_HOME" == /* && "$HCA_LAUNCHER" == /* && -x "$HCA_LAUNCHER" ]] || { echo 'Invalid launcher or home path' >&2; exit 1; }
[[ "${HCA_TRUST_NATIVE_CODE:-}" == 1 ]] || { echo 'Explicit HCA_TRUST_NATIVE_CODE=1 consent required' >&2; exit 1; }
[[ "$HCA_RELEASE" =~ ^[a-zA-Z0-9][a-zA-Z0-9._-]*$ ]] || { echo 'Invalid release name' >&2; exit 1; }

# Assert this installation is the selected game's published x86-64 build;
# SDK signatures, dependency locks and consent are still checked by the launcher.
printf '%s  %s\n' fe95bfef224664afd6ba25a3f59186b4dbb03bd14d653a5bb4350af64fd4d14a \
    "$HORIZON_LAUNCHER_HOME/versions/$HCA_RELEASE/horizon-ctl" \
    1a55c1e3697b2963cb1a546389d92ca2223d249439a05e6307355025861e76d8 \
    "$HORIZON_LAUNCHER_HOME/versions/$HCA_RELEASE/horizon-client" | sha256sum -c -
tmp="$(mktemp -d "${TMPDIR:-/tmp}/hca-native.XXXXXXXX")"
trap 'rm -rf -- "$tmp"' EXIT
mkdir -p "$tmp/mods"
cp -R "$root/mod" "$tmp/mods/horizon_core_api"
cp -R "$root/examples/consumer" "$tmp/mods/hca_consumer"
for name in kapibaramod neoteleport vertigoes; do
    cp -R "$root/examples/ports/$name" "$tmp/mods/$name"
done
export HORIZON_LAUNCHER_NO_SELF_UPDATE=1 LC_ALL=C
"$HCA_LAUNCHER" native-build "$tmp/mods" --instance "$HCA_INSTANCE" \
    --version "$HCA_RELEASE" --trust-native-code | tee "$tmp/build.log"
built="$(sed -nE 's/^([a-zA-Z0-9][a-zA-Z0-9._-]*) built and selected for its instance\.$/\1/p' "$tmp/build.log")"
[[ "$built" =~ ^native-[a-zA-Z0-9._-]+$ ]] || { echo 'Unexpected launcher output; no build verified' >&2; exit 1; }
dir="$HORIZON_LAUNCHER_HOME/versions/$built"
[[ -x "$dir/horizon-client" && -f "$dir/.installed" ]] || { echo 'Native build is incomplete' >&2; exit 1; }
python3 "$root/tools/check-native-receipt.py" "$dir/native-mods.json" "$HCA_RELEASE"
echo "PASS: native build $built (game execution not tested)"

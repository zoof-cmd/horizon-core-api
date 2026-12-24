# Linux x86_64. Use a dedicated launcher home and an existing test instance.
# HCA_RELEASE is the installed version name, not a selector such as "latest".
hca_release() {
    local metadata
    commit=fe2aeab55844548807f4d4569ef6d4eae54906b1
    version="${HCA_RELEASE:-}"
    [[ "$version" =~ ^[a-zA-Z0-9][a-zA-Z0-9._-]*$ ]] || fail 'set HCA_RELEASE to the installed official version'
    [[ -z "${1:-}" || "$1" == "$version" ]] || fail 'release argument conflicts with HCA_RELEASE'
    [[ "${HORIZON_LAUNCHER_HOME:-}" == /* && -n "${HCA_INSTANCE:-}" ]] || fail 'set absolute HORIZON_LAUNCHER_HOME and HCA_INSTANCE for isolated tests'
    launcher="$HORIZON_LAUNCHER_HOME"
    metadata="${HCA_SDK_DIR:-$launcher/sdk/$version}/horizon-prebuilt.json"
    [[ -f "$metadata" ]] || fail "missing metadata: $metadata"
    [[ "$(sed -nE 's/^[[:space:]]*"commit": "([a-f0-9]{40})",$/\1/p' "$metadata")" == "$commit" ]] || fail "expected official SDK $commit"
    printf '%s  %s\n' 1eb09aee0a5b0ea53467931bfdc6a24e475bf550e76b5becb8ef2e0632a939ac "$metadata" \
        fe95bfef224664afd6ba25a3f59186b4dbb03bd14d653a5bb4350af64fd4d14a "$launcher/versions/$version/horizon-ctl" | sha256sum -c - || fail 'official SDK metadata or base control binary mismatch'
    echo "HCA_RELEASE=$version commit=$commit instance=$HCA_INSTANCE"
}

hca_setup() {
    root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
    hca_release "${1:-}"
    base="${HCA_TEST_DIR:-${HCA_DEFAULT_TEST_DIR:-/tmp/hca-test}}"
    mkdir -p "$base"
    base="$(cd "$base" && pwd -P)"
    t="$(mktemp -d "$base/run.XXXXXXXX")"
    mkdir -p "$t/home/horizon-native-mods" "$t/work" "$t/pkg"
    echo "test directory: $t"
    trap 'hca_cleanup $?' EXIT
}

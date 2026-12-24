#!/usr/bin/env bash
# HORIZON_LAUNCHER_HOME=/absolute/test/home HCA_INSTANCE=test HCA_RELEASE=... \
# HCA_SDK_DIR=/absolute/extracted/sdk bash tools/run-game-tests.sh [level-reads sleep-visual ...]
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
source tools/lib/harness.sh
hca_release
export HORIZON_NO_AUDIO=1
logs="$(mktemp -d "${HCA_LOG_DIR:-/tmp}/hca-logs.XXXXXXXX")"
echo "Summary: $logs/summary.txt"
printf 'release=%s commit=%s instance=%s\n' "$version" "$commit" "$HCA_INSTANCE" > "$logs/summary.txt"
if (( $# == 0 )); then
    for script in tools/*-test.sh; do
        name=${script##*/}
        set -- "$@" "${name%-test.sh}"
    done
    for i in {1..3}; do set -- "$@" level-reads sleep-visual; done
fi
n=0 failed=0
for name; do
    [[ "$name" =~ ^[a-z0-9-]+$ && -f "tools/$name-test.sh" ]] || fail "unknown test: $name"
    log="$logs/$((++n))-$name.log"
    if timeout 1800 bash "tools/$name-test.sh" "$version" > "$log" 2>&1; then
        result=PASS
    else
        result="FAIL(rc=$?)"
        failed=1
    fi
    echo "$name $result $log" >> "$logs/summary.txt"
    echo "$name $result $log"
done
exit "$failed"

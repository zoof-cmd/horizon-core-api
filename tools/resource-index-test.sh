#!/usr/bin/env bash
# The engine's published pack stack is an independent read of the indexed ID.
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=resource-index HCA_DEFAULT_TEST_DIR=/tmp/hca-resource-index
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" wait 40 >/dev/null
before="$("$ctl" messages 200)"
# Messages are newest first, so compare the newest revision at each point.
revision="$(grep -oE 'hca_consumer: reload=[0-9]+ greeting=' <<< "$before" | sed -n '1{s/.*reload=\([0-9]*\).*/\1/p;}')" || true
[[ -n "$revision" ]] || fail "initial reload control missing: $before"
"$ctl" command 'reload' >/dev/null
"$ctl" wait 100 >/dev/null
"$ctl" command 'hca_resource_index' >/dev/null
"$ctl" wait 5 >/dev/null
out="$("$ctl" messages 200)"
after_revision="$(grep -oE 'hca_consumer: reload=[0-9]+ greeting=' <<< "$out" | sed -n '1{s/.*reload=\([0-9]*\).*/\1/p;}')" || true
[[ -n "$after_revision" ]] && (( after_revision > revision )) || fail "reload did not apply: $out"
summary="$(grep -oE 'hca_consumer: resource_index dir=(recipe|recipes) count=[0-9]+ namespaces=[^ ]*' <<< "$out" | sed -n '$p')" || true
readline="$(grep -oE 'hca_consumer: resource_index_read id=[a-z0-9_.-]+:[a-z0-9_./-]+ bytes=[0-9]+' <<< "$out" | sed -n '$p')" || true
[[ -n "$summary" ]] || fail "index missing: $out"
[[ -n "$readline" ]] || fail "published resource read missing: $out"
count="$(sed -n 's/.* count=\([0-9]*\).*/\1/p' <<< "$summary")"
bytes="$(sed -n 's/.* bytes=\([0-9]*\).*/\1/p' <<< "$readline")"
(( count > 0 )) || fail "vanilla recipe index is empty: $summary"
(( bytes > 0 )) || fail "indexed resource is not readable from published stack: $readline"
echo "PASS: reload indexed $count resources; published stack returned $bytes bytes ($version)"

#!/usr/bin/env bash
# Checks the real engine snapshot and Java-documented formula vectors; this is
# not a comparison with a running JVM's hashCode implementation.
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=nbt-hash HCA_DEFAULT_TEST_DIR=/tmp/hca-nbt-hash
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'hca_nbt_hash' >/dev/null
"$ctl" wait 5 >/dev/null
out="$("$ctl" messages 200)"
line="$(grep -oE 'hca_consumer: nbt_hash value=-?[0-9]+ reordered=-?[0-9]+ entries=[0-9]+' <<< "$out" | sed -n '$p')" || true
[[ -n "$line" ]] || fail "engine NBT snapshot missing: $out"
field() { sed -n "s/.*$2=\([^ ]*\).*/\1/p" <<< "$1"; }
value="$(field "$line" value)"
reordered="$(field "$line" reordered)"
entries="$(field "$line" entries)"
[[ "$entries" -gt 1 ]] || fail "engine snapshot has too few entries: $line"
[[ "$value" == "$reordered" ]] || fail "reordering changed hash: $line"
grep -Fq 'hca_consumer: nbt_hash_golden empty=0 single=96 string=96354 list=994' <<< "$out" || fail "golden hashes do not match Java formulas: $out"
echo "PASS: engine NBT hash=$value, reverse insertion agrees ($entries entries)"
echo "PASS: documented Java formula vectors (not a live JVM comparison) ($version)"

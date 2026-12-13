#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=transfer HCA_DEFAULT_TEST_DIR=/tmp/hca-transfer
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'setblock 170 150 164 minecraft:chest' >/dev/null
"$ctl" command 'setblock 172 150 164 minecraft:chest' >/dev/null
"$ctl" command 'item replace block 170 150 164 container.0 with minecraft:diamond 5' >/dev/null
"$ctl" command 'tag @p add hca_transfer_test' >/dev/null
"$ctl" wait 20 >/dev/null
grep -Fq 'hca_transfer: simulated=3 rejected=true moved=true' "$t/ctl.log" || fail 'simulation, atomic rejection or move failed'
echo 'PASS: simulation and exact-transfer result'
from="$("$ctl" command 'data get block 170 150 164 Items')"
to="$("$ctl" command 'data get block 172 150 164 Items')"
grep -Eq 'count: ?2([^0-9]|$)' <<< "$from" || fail "source should contain 2 diamonds: $from"
grep -Eq 'count: ?3([^0-9]|$)' <<< "$to" || fail "destination should contain 3 diamonds: $to"
grep -Fq 'minecraft:diamond' <<< "$from" || fail "source is not diamond: $from"
grep -Fq 'minecraft:diamond' <<< "$to" || fail "destination is not diamond: $to"
echo 'PASS: chest contents are 2 and 3 diamonds after atomic transfer'
echo "PASS: transfer test ($version)"

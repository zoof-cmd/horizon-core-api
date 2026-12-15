#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=living-render HCA_DEFAULT_TEST_DIR=/tmp/hca-living-render
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'summon minecraft:cat 169.5 150 164.5 {NoAI:1b,CustomName:"\"HCA_Render_Target\""}' >/dev/null
"$ctl" command 'summon minecraft:cat 169.5 150 166.5 {NoAI:1b,CustomName:"\"HCA_Render_Control\""}' >/dev/null
"$ctl" look-at 169.5 150.5 165.5 >/dev/null
"$ctl" wait 40 >/dev/null
hca_wait_message 'hca_render: target=replaced control=vanilla' 20 || fail 'render callback did not observe both cats'
echo "PASS: marked cat replaced; control cat not cancelled ($version)"

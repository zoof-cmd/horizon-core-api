#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=entity-events HCA_DEFAULT_TEST_DIR=/tmp/hca-entity-events
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" wait 30 >/dev/null
"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'summon minecraft:cow 169.5 150 165.5 {NoAI:1b,Tags:["hca_event_cow"]}' >/dev/null
"$ctl" wait 10 >/dev/null
out="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: entity cow join' <<< "$out" || fail "expected cow join, got: $out"
echo 'PASS: cow joined level'
"$ctl" command 'kill @e[tag=hca_event_cow]' >/dev/null
"$ctl" wait 30 >/dev/null
out="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: entity cow death' <<< "$out" || fail "expected cow death, got: $out"
echo 'PASS: cow death event'
grep -Fq 'hca_consumer: entity cow drops' <<< "$out" || fail "expected cow drops event, got: $out"
echo 'PASS: cow drops event'
"$ctl" command 'gamemode survival @p' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" wait 20 >/dev/null
"$ctl" jump >/dev/null
"$ctl" wait 20 >/dev/null
out="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: entity player jump' <<< "$out" || fail "expected player jump event, got: $out"
echo 'PASS: player jump event'
"$ctl" command 'effect give @p minecraft:resistance 10 4 true' >/dev/null
"$ctl" command 'tp @p 167.5 162 165.5' >/dev/null
"$ctl" wait 100 >/dev/null
out="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: entity player fall' <<< "$out" || fail "expected player fall event, got: $out"
echo 'PASS: player fall event'
"$ctl" command 'kill @p' >/dev/null
"$ctl" wait 30 >/dev/null
"$ctl" respawn >/dev/null
"$ctl" wait 40 >/dev/null
out="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: entity player clone death' <<< "$out" || fail "expected death clone event, got: $out"
echo 'PASS: player death clone'
grep -Fq 'hca_consumer: entity player respawn' <<< "$out" || fail "expected player respawn event, got: $out"
echo 'PASS: player respawn event'
echo "PASS: entity events test ($version)"

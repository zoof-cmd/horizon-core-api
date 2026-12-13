#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=geckolib HCA_DEFAULT_TEST_DIR=/tmp/hca-geckolib
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

trace=/tmp/hca-geckolib-state
[[ ! -e "$trace" && ! -L "$trace" ]] || fail "trace already exists: $trace"
(set -C; : > "$trace") || fail 'cannot create trace'
trace_inode="$(stat -c '%d:%i' "$trace")"
cleanup_trace() {
    local rc="$1"
    if [[ -f "$trace" && "$(stat -c '%d:%i' "$trace")" == "$trace_inode" ]]; then
        cp "$trace" "$t/geckolib-state" || true
        rm -- "$trace"
    fi
    hca_cleanup "$rc"
}
trap 'cleanup_trace $?' EXIT
"$ctl" command 'kill @e[type=minecraft:pig]' >/dev/null
"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5 270 0' >/dev/null
"$ctl" command 'summon minecraft:pig 171.5 150 165.5 {NoAI:1b,Rotation:[0f,0f],Tags:["hca_gecko"]}' >/dev/null
"$ctl" wait 10 >/dev/null
id="$("$ctl" entities 8 pig | jq -r '[.entities[] | select(.health > 0)][0].id // empty')"
[[ "$id" =~ ^[0-9]+$ ]] || fail 'pig not found'
"$ctl" look-at-entity "$id" >/dev/null
"$ctl" wait 5 >/dev/null
"$ctl" screenshot "$t/spin.png" >/dev/null
grep -Fq "id=$id clip=spin" "$trace" || fail "spin not observed for pig $id: $(cat "$trace")"
echo "PASS: pig $id controller selected spin"
"$ctl" wait 200 >/dev/null
"$ctl" screenshot "$t/nod.png" >/dev/null
grep -Fq "id=$id clip=nod" "$trace" || fail "nod not observed for pig $id: $(cat "$trace")"
echo "PASS: pig $id controller switched to nod"
echo "PASS: geckolib test ($version; screenshots: $t/spin.png and $t/nod.png; set HCA_KEEP=1 to retain)"

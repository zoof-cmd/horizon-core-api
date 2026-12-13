#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=component HCA_DEFAULT_TEST_DIR=/tmp/hca-component
hca_setup "${1:-}"
hca_build
marker=/tmp/hca-component-tooltip
[[ ! -e "$marker" && ! -L "$marker" ]] || fail 'component marker already exists'
(set -C; : > "$marker") || fail 'cannot create component marker'
inode="$(stat -c '%d:%i' "$marker")"
cleanup_marker() {
    local rc="$1"
    if [[ -f "$marker" && ! -L "$marker" && "$(stat -c '%d:%i' "$marker")" == "$inode" ]]; then
        cp "$marker" "$t/component-tooltip.log" || true
        rm -- "$marker"
    fi
    hca_cleanup "$rc"
}
trap 'cleanup_marker $?' EXIT
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" command 'gamemode survival' >/dev/null
"$ctl" command 'give @p minecraft:diamond[hca_consumer:charge=42] 1' >/dev/null
"$ctl" wait 20 >/dev/null
before="$("$ctl" command 'data get entity @p Inventory')"
grep -Fq 'hca_consumer:charge' <<< "$before" || fail "component missing before restart: $before"
"$ctl" quit >/dev/null
pid="$(jq -r '.launch.pid' "$t/launch.json")"
for _ in {1..60}; do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
kill -0 "$pid" 2>/dev/null && fail 'game did not exit after quit'
"$ctl" launch --world HcaTest --wait --offscreen --no-pause --resources "$launcher/resources/$version" > "$t/relaunch.json"
"$ctl" wait 20 >/dev/null
after="$("$ctl" command 'data get entity @p Inventory')"
grep -Fq 'hca_consumer:charge' <<< "$after" || fail "component missing after restart: $after"
grep -Fq '42' <<< "$after" || fail "component value missing after restart: $after"
echo 'PASS: component persisted after restart'
"$ctl" open-inventory >/dev/null
"$ctl" wait 10 >/dev/null
ui="$("$ctl" ui)"
coords="$(jq -r '[.widgets[] | select(.kind == "slot" and .stack.item == "minecraft:diamond") | .bounds] | first | if . == null then empty else "\(.[0]+8) \(.[1]+8)" end' <<< "$ui")"
[[ -n "$coords" ]] || fail "diamond not found: $ui"
read -r x y <<< "$coords"
"$ctl" scroll-at "$x" "$y" 0 >/dev/null
"$ctl" wait 20 >/dev/null
"$ctl" screenshot "$t/tooltip.png" >/dev/null
grep -Fq 'HCA charge: 42' "$marker" || fail "component tooltip missing: $(cat "$marker")"
echo 'PASS: restored component appears in tooltip'
echo "PASS: component test ($version)"

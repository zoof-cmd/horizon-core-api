#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=client HCA_DEFAULT_TEST_DIR=/tmp/hca-client
hca_setup "${1:-}"
hca_build

hud=/tmp/hca-client-hud
tooltip=/tmp/hca-client-tooltip
[[ ! -e "$hud" && ! -L "$hud" && ! -e "$tooltip" && ! -L "$tooltip" ]] || fail 'a client debug marker already exists'
(set -C; : > "$hud") || fail 'cannot create HUD marker'
hud_inode="$(stat -c '%d:%i' "$hud")"
tooltip_inode=''
cleanup_markers() {
    local rc="$1" path inode
    for path in "$hud" "$tooltip"; do
        if [[ "$path" == "$hud" ]]; then inode="$hud_inode"; else inode="$tooltip_inode"; fi
        if [[ -n "$inode" && -f "$path" && "$(stat -c '%d:%i' "$path")" == "$inode" ]]; then
            cp "$path" "$t/$(basename "$path").log" || true
            rm -- "$path"
        fi
    done
    hca_cleanup "$rc"
}
trap 'cleanup_markers $?' EXIT
(set -C; : > "$tooltip") || fail 'cannot create tooltip marker'
tooltip_inode="$(stat -c '%d:%i' "$tooltip")"

hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" wait 20 >/dev/null
"$ctl" screenshot "$t/hud.png" >/dev/null
grep -Fq 'hud HCA HUD' "$hud" || fail "HUD layer did not draw: $(cat "$hud")"
echo 'PASS: registered GUI layer drew HUD text'

"$ctl" command 'gamemode survival' >/dev/null
"$ctl" give minecraft:diamond 1 >/dev/null
"$ctl" open-inventory >/dev/null
"$ctl" wait 10 >/dev/null
ui="$("$ctl" ui)"
coords="$(jq -r '[.widgets[] | select(.kind == "slot" and .stack.item == "minecraft:diamond") | .bounds] | first | if . == null then empty else "\(.[0]+8) \(.[1]+8)" end' <<< "$ui")"
[[ -n "$coords" ]] || fail "diamond slot not found: $ui"
read -r x y <<< "$coords"
# scroll-at first moves the cursor; zero steps leaves the slot and item untouched.
"$ctl" scroll-at "$x" "$y" 0 >/dev/null
"$ctl" wait 20 >/dev/null
"$ctl" screenshot "$t/tooltip.png" >/dev/null
grep -Fq 'tooltip minecraft:diamond HCA diamond tooltip' "$tooltip" || fail "diamond tooltip callback did not run: $(cat "$tooltip")"
echo 'PASS: diamond tooltip callback added its line'
echo "PASS: client test ($version; screenshots: $t/hud.png and $t/tooltip.png; set HCA_KEEP=1 to retain)"

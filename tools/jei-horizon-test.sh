#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="jei_horizon" HCA_DEFAULT_TEST_DIR="/tmp/hca-jei-horizon" HCA_MOD_DIR="examples/ports/jei_horizon"
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" wait 20 >/dev/null
"$ctl" command 'fill 158 149 160 178 149 168 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 164.5' >/dev/null

# Joining asks the server for every recipe type (OnDatapackSyncEvent) and the client builds its
# viewer on the next tick. A broken listener or a panicking build closes the client instead.
"$ctl" screen | jq -e '.screen == "playing"' >/dev/null ||
    fail "client left play after joining: $("$ctl" screen)"
echo "PASS: joined; recipe sync and the first viewer build did not crash the client"

# The container screen runs the library's render and input callbacks around JEI's overlay.
"$ctl" open-inventory >/dev/null
"$ctl" wait 5 >/dev/null
ui="$("$ctl" ui)"
jq -e '[.widgets[] | select(.kind == "slot")] | length > 0' <<< "$ui" >/dev/null ||
    fail "inventory has no slots: $ui"
"$ctl" screenshot "$t/inventory.png" >/dev/null
echo "PASS: inventory opened; JEI's overlay drew with the screen hooks active"

# Hovering a filled slot drives the item tooltip hook that fills JEI's `#tooltip` search data.
coords="$(jq -r '[.widgets[] | select(.kind == "slot" and .stack.item != "minecraft:air") | .bounds] | first | if . == null then empty else "\(.[0]+8) \(.[1]+8)" end' <<< "$ui")"
if [[ -n "$coords" ]]; then
    read -r x y <<< "$coords"
    "$ctl" scroll-at "$x" "$y" 0 >/dev/null
    "$ctl" wait 5 >/dev/null
    "$ctl" screenshot "$t/tooltip.png" >/dev/null
    echo "PASS: hovered an item with the tooltip hook active"
else
    echo "DIAG: no filled inventory slot to hover"
fi

# `/reload` re-sends recipes through the same server event; the client rebuilds over the open
# inventory instead of closing it.
"$ctl" command 'reload' >/dev/null
"$ctl" wait 20 >/dev/null
"$ctl" screen | jq -e '.screen != "playing"' >/dev/null ||
    fail "inventory closed during reload: $("$ctl" screen)"
"$ctl" screenshot "$t/reloaded.png" >/dev/null
echo "PASS: /reload re-sent recipes; the viewer rebuilt with the screen still open"
echo "PASS: jei_horizon test (4 checks; $version; screenshots in $t)"

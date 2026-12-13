#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="menu" HCA_DEFAULT_TEST_DIR="/tmp/hca-menu"
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

open_cow() {
    "$ctl" command 'kill @e[type=minecraft:cow,distance=..6]' >/dev/null
    "$ctl" command 'summon minecraft:cow ~ ~ ~2 {NoAI:1b,Tags:["hca_menu_test"]}' >/dev/null
    "$ctl" wait 5 >/dev/null
    local entities
    entities="$("$ctl" entities 6 cow)"
    id="$(jq -r '[.entities[] | select(.health > 0)][0].id // empty' <<< "$entities")"
    [[ "$id" =~ ^[0-9]+$ ]] || fail "cow not found: $entities"
    "$ctl" look-at-entity "$id" >/dev/null
    "$ctl" interact-entity "$id" > "$t/interact.json" || fail "interact with cow #$id: $(cat "$t/interact.json")"
    assert_open || fail "cow #$id did not open: $("$ctl" screen)"
    echo "PASS: opened Cow #$id"
}
assert_open() {
    "$ctl" screen | jq -e --arg title "Cow #$id" '(.screen != "playing") and (([.title[]?.text] | join("")) == $title)' >/dev/null
}
assert_closed() {
    "$ctl" screen | jq -e '.screen == "playing"' >/dev/null
}

open_cow
"$ctl" command 'kill @e[tag=hca_menu_test,limit=1,sort=nearest]' >/dev/null
"$ctl" wait 5 >/dev/null
assert_closed || fail "menu stayed open after cow death: $("$ctl" screen)"
echo 'PASS: closed after cow death'
"$ctl" wait 40 >/dev/null

open_cow
"$ctl" command 'tp @p ~10 ~ ~' >/dev/null
"$ctl" wait 5 >/dev/null
assert_closed || fail "menu stayed open after moving away: $("$ctl" screen)"
echo 'PASS: closed after moving away'

open_cow
"$ctl" wait 40 >/dev/null
assert_open || fail "valid menu closed after 40 ticks: $("$ctl" screen)"
echo 'PASS: valid menu stayed open for 40 ticks'
echo "PASS: menu test ($version)"

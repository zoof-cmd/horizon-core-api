#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=interact HCA_DEFAULT_TEST_DIR=/tmp/hca-interact
hca_setup "${1:-}"
hca_build
guest_home="$t/guest" guest_socket="$t/guest.sock"
mkdir -p "$guest_home"
cp -r "$t/home/horizon-native-mods" "$guest_home/"
cp "$t/home/horizon-mods.txt" "$guest_home/"
cleanup_both() {
    local rc="$1"
    if [[ -S "$guest_socket" ]]; then HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" quit >/dev/null 2>&1 || true; fi
    hca_cleanup "$rc"
}
trap 'cleanup_both $?' EXIT
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'setblock 169 150 165 minecraft:emerald_block' >/dev/null
"$ctl" command 'setblock 169 150 166 minecraft:stone' >/dev/null
"$ctl" command 'setblock 169 150 167 minecraft:chest' >/dev/null
"$ctl" wait 10 >/dev/null
"$ctl" look-at-block 169 150 165 >/dev/null
"$ctl" mouse left click >/dev/null
"$ctl" wait 10 >/dev/null
"$ctl" block 169 150 165 | grep -Fq 'minecraft:emerald_block' || fail 'protected emerald block was destroyed'
echo 'PASS: protected emerald block remains'
"$ctl" break 169 150 166 >/dev/null || fail 'stone break action failed'
"$ctl" block 169 150 166 | grep -Fq 'minecraft:air' || fail 'stone block remains'
echo 'PASS: ordinary stone was broken'
"$ctl" interact 169 150 167 >/dev/null
"$ctl" wait 10 >/dev/null
"$ctl" screen | jq -e '.screen == "playing"' >/dev/null || fail "chest opened: $("$ctl" screen)"
echo 'PASS: SUCCESS prevented chest opening'
diag_interact() {
    echo "DIAG: $1"
    echo "DIAG: pigs: $("$ctl" entities 8 pig 2>&1 || true)"
    echo "DIAG: sheep: $("$ctl" entities 8 sheep 2>&1 || true)"
    echo "DIAG: screen: $("$ctl" screen 2>&1 || true)"
    echo "DIAG: messages: $("$ctl" messages 30 2>&1 || true)"
}
diag_interact 'before control pig'
"$ctl" command 'summon minecraft:pig 169.5 150 164.5 {NoAI:1b,Tags:["hca_vanilla_control"]}' >/dev/null
"$ctl" wait 10 >/dev/null
diag_interact 'after control pig spawn'
pig="$("$ctl" entities 8 pig | jq -r '[.entities[] | select(.health > 0)] | min_by((.pos[0]-169.5 | fabs) + (.pos[2]-164.5 | fabs)) | .id // empty')"
[[ "$pig" =~ ^[0-9]+$ ]] || fail 'control pig missing'
echo "DIAG: interacting with pig id=$pig"
result="$("$ctl" interact-entity "$pig" 2>&1)" || fail "pig interact failed: $result"
echo "DIAG: pig interaction: $result"
"$ctl" wait 10 >/dev/null
diag_interact 'after pig interaction'
if "$ctl" messages 200 | grep -Fq 'hca_entity_click:'; then fail 'pig triggered sheep listener'; fi
"$ctl" command 'tp @e[tag=hca_vanilla_control] 1000 150 1000' >/dev/null
"$ctl" wait 10 >/dev/null
pigs="$("$ctl" entities 8 pig)"
echo "DIAG: pigs after moving control away: $pigs"
jq -e --argjson id "$pig" 'all(.entities[]; .id != $id)' <<< "$pigs" >/dev/null || fail "control pig $pig remains nearby: $pigs"
port=$((20000 + $$ % 30000))
"$ctl" lan open "$port" commands >/dev/null
(cd "$guest_home" && HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" launch --offscreen --no-pause --resources "$launcher/resources/$version" >/dev/null)
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" connect "127.0.0.1:$port" HcaGuest >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" wait-ready 120 >/dev/null
"$ctl" command 'tp HcaGuest 167.5 150 167.5' >/dev/null
"$ctl" command 'item replace entity @p weapon.mainhand with minecraft:stick' >/dev/null
"$ctl" command 'item replace entity HcaGuest weapon.mainhand with minecraft:stick' >/dev/null
"$ctl" command 'summon minecraft:sheep 169.5 150 164.5 {NoAI:1b,Tags:["hca_click_target"]}' >/dev/null
"$ctl" wait 10 >/dev/null
diag_interact 'after target sheep spawn'
sheep="$("$ctl" entities 8 sheep | jq -r '[.entities[] | select(.health > 0)] | min_by((.pos[0]-169.5 | fabs) + (.pos[2]-164.5 | fabs)) | .id // empty')"
[[ "$sheep" =~ ^[0-9]+$ ]] || fail 'target sheep missing'
echo "DIAG: interacting with sheep id=$sheep"
result="$("$ctl" interact-entity "$sheep" 2>&1)" || fail "sheep interact failed: $result"
echo "DIAG: sheep interaction: $result"
diag_interact 'after sheep interaction'
hca_wait_message 'hca_entity_click: sheep player=' || fail 'owner callback did not fire'
owner_line="$("$ctl" messages 200 | jq -r '.chat[] | select(startswith("hca_entity_click: sheep player="))' | head -1)"
owner_uuid="${owner_line##* uuid=}"
[[ "$owner_uuid" =~ ^[0-9]+$ && "$owner_line" != *'player=unknown'* ]] || fail "owner identity unavailable: $owner_line"
hca_wait_message "hca_entity_click_client: sheep uuid=$owner_uuid" || fail 'owner client reported a different clicker'
"$ctl" command 'tp @p 167.5 150 166.5' >/dev/null
"$ctl" command 'tp HcaGuest 167.5 150 164.5' >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" wait 20 >/dev/null
result="$(HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" interact-entity "$sheep" 2>&1)" || fail "guest sheep interact failed: $result"
hca_wait_message 'hca_entity_click: sheep player=HcaGuest uuid=' || fail 'guest server callback did not identify HcaGuest'
guest_line="$("$ctl" messages 200 | jq -r '.chat[] | select(startswith("hca_entity_click: sheep player=HcaGuest uuid="))' | head -1)"
guest_uuid="${guest_line##* uuid=}"
[[ "$guest_uuid" =~ ^[0-9]+$ && "$guest_uuid" != "$owner_uuid" ]] || fail "guest identity wrong: $guest_line"
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" hca_wait_message "hca_entity_click_client: sheep uuid=$guest_uuid" || fail 'guest client reported a different clicker'
echo 'PASS: both client and server identify the actual clicker with another player holding the same item'
echo "PASS: interaction test ($version)"

#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=sleep-visual HCA_DEFAULT_TEST_DIR=/tmp/hca-sleep-visual
export HCA_SLEEP_DIAG=1
hca_setup "${1:-}"
hca_build
guest_home="$t/guest" guest_socket="$t/guest.sock"
mkdir -p "$guest_home"
cp -r "$t/home/horizon-native-mods" "$guest_home/"
cp "$t/home/horizon-mods.txt" "$guest_home/"
cleanup_both() {
    local rc="$1"
    if (( rc != 0 )); then
        echo "DIAG: last 40 messages:"
        if [[ -n "${ctl:-}" ]]; then "$ctl" messages 40 2>&1 || true; fi
        echo "DIAG: last 40 server log lines:"
        sed -e :a -e '$!{N;41,$D;ba;}' "$t/ctl.log" 2>/dev/null || true
        echo "DIAG: sleep diagnostics from server log:"
        grep -F 'hca_sleep_diag:' "$t/ctl.log" 2>/dev/null || true
    fi
    if [[ -S "$guest_socket" ]]; then HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" quit >/dev/null 2>&1 || true; fi
    hca_cleanup "$rc"
}
trap 'cleanup_both $?' EXIT
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" command 'fill 160 149 158 176 149 172 minecraft:stone' >/dev/null
"$ctl" command 'setblock 170 150 165 minecraft:red_bed[facing=east,part=foot]' >/dev/null
"$ctl" command 'setblock 171 150 165 minecraft:red_bed[facing=east,part=head]' >/dev/null
"$ctl" command 'tp @p 167.5 150 165.5' >/dev/null
"$ctl" command 'summon hca_consumer:probe_cat 169.5 150 165.5 {NoAI:1b,Tags:["hca_sleep_target"]}' >/dev/null
"$ctl" command 'summon minecraft:cat 169.5 150 166.5 {NoAI:1b,Tags:["hca_sleep_control"]}' >/dev/null
# The demo repeats its current sleeping state every 20 ticks; each wait has
# one overall 20-second deadline rather than restarting a timeout per message.
hca_wait_message 'hca_sleep_server: started=Some(true) sleeping=Some(true) pos=Some([171, 150, 165])' 20 || fail 'server did not start real sleep'
target_data="$("$ctl" command 'data get entity @e[tag=hca_sleep_target,limit=1]')"
echo "DIAG: sleeping target: $target_data"
for field in 'SleepingX: 171' 'SleepingY: 150' 'SleepingZ: 165'; do
    grep -Fq "$field" <<< "$target_data" || fail "missing $field: $target_data"
done
control_data="$("$ctl" command 'data get entity @e[tag=hca_sleep_control,limit=1]')"
if grep -Fq 'SleepingX' <<< "$control_data"; then fail "vanilla control is sleeping: $control_data"; fi
port=$((20000 + $$ % 30000))
"$ctl" lan open "$port" commands >/dev/null
(cd "$guest_home" && HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" launch --offscreen --no-pause --resources "$resources" >/dev/null)
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" connect "127.0.0.1:$port" HcaGuest >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" wait-ready 120 >/dev/null
# Client entity_pose only exposes the local player, not tracked mobs. The
# sleeping cat moves to the bed head, so keep the guest close and aim at the
# bed (not the spawn point) to make the renderer-based pose check reachable.
"$ctl" command 'tp HcaGuest 171.5 150 162.5' >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" wait 20 >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" look-at 171.5 150.5 165.5 >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" wait 80 >/dev/null
echo "DIAG: server template cats: $("$ctl" entities 20 hca_consumer:probe_cat 2>&1 || true)"
echo "DIAG: server vanilla cats: $("$ctl" entities 20 minecraft:cat 2>&1 || true)"
echo "DIAG: server target data: $("$ctl" command 'data get entity @e[tag=hca_sleep_target,limit=1]' 2>&1 || true)"
echo "DIAG: server messages: $("$ctl" messages 200 2>&1 || true)"
echo "DIAG: guest template cats: $(HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" entities 20 hca_consumer:probe_cat 2>&1 || true)"
echo "DIAG: guest messages: $(HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" messages 200 2>&1 || true)"
echo "DIAG: server watch log: $(grep -F 'hca_sleep_diag:' "$t/ctl.log" 2>/dev/null || true)"
guest_pose_missing=0
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" hca_wait_message 'hca_sleep: client pose=sleeping' 20 || guest_pose_missing=1
if (( guest_pose_missing )); then echo 'DIAG: guest renderer did not report sleeping pose; continuing to reload'; fi
"$ctl" command 'save-all' >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" quit >/dev/null
"$ctl" quit >/dev/null
for ((i=0; i<60; i++)); do
    pgrep -f -- "$built/horizon-client" >/dev/null || break
    sleep 1
done
if pgrep -f -- "$built/horizon-client" >/dev/null; then fail 'game did not exit'; fi
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
reload_message=0
hca_wait_message 'hca_sleep_server: started=None sleeping=Some(true) pos=Some([171, 150, 165])' 20 || reload_message=1
echo "DIAG: reload target entity: $("$ctl" entities 20 hca_consumer:probe_cat 2>&1 || true)"
echo "DIAG: reload target NBT: $("$ctl" command 'data get entity @e[tag=hca_sleep_target,limit=1]' 2>&1 || true)"
echo "DIAG: reload control NBT: $("$ctl" command 'data get entity @e[tag=hca_sleep_control,limit=1]' 2>&1 || true)"
(( guest_pose_missing == 0 )) || echo 'DIAG: guest renderer did not see sleeping pose'
(( reload_message == 0 )) || fail 'reload sleep report missing (see independent NBT diagnostics)'
(( guest_pose_missing == 0 )) || fail 'guest renderer did not see sleeping pose'
target_data="$("$ctl" command 'data get entity @e[tag=hca_sleep_target,limit=1]')"
for field in 'SleepingX: 171' 'SleepingY: 150' 'SleepingZ: 165'; do
    grep -Fq "$field" <<< "$target_data" || fail "missing $field after reload: $target_data"
done
control_data="$("$ctl" command 'data get entity @e[tag=hca_sleep_control,limit=1]')"
if grep -Fq 'SleepingX' <<< "$control_data"; then fail "vanilla control slept after reload: $control_data"; fi
"$ctl" command 'hca_wake' >/dev/null
hca_wait_message 'hca_sleep_server: wake=Some(true)' 20 || fail 'stop_sleeping failed'
target_data="$("$ctl" command 'data get entity @e[tag=hca_sleep_target,limit=1]')"
if grep -Fq 'SleepingX' <<< "$target_data"; then fail "sleep position remains after wake: $target_data"; fi
echo 'PASS: server sleep, guest pose, saved sleep, wake and vanilla control'

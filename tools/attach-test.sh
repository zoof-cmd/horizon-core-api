#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="attach" HCA_DEFAULT_TEST_DIR="/tmp/hca-attach"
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

guest_ctl() { HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" "$@"; }
guest_start() {
    (cd "$guest_home" && HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" launch --offscreen --no-pause --resources "$resources" > "$t/guest-launch.json")
    guest_pid="$(tr -d '[:space:]' < "$t/guest-launch.json" | sed -nE 's/.*"launch":\{[^}]*"pid":([0-9]+)[,}].*/\1/p')"
    [[ "$guest_pid" =~ ^[1-9][0-9]*$ ]] || fail 'guest launch did not report a PID'
    guest_ctl connect "127.0.0.1:$port" HcaGuest >/dev/null
    guest_ctl wait-ready 120 >/dev/null
}
guest_stop() {
    local i
    guest_ctl quit >/dev/null
    for ((i=0; i<60; i++)); do kill -0 "$guest_pid" 2>/dev/null || return 0; sleep 1; done
    fail 'guest did not exit after quit'
}
# The consumer prints one complete player-specific line per successful join.
probe_line() {
    "$ctl" messages 200 | hca_records chat | grep -E "^\"hca_attach: name=$1 uuid=[0-9]+ present=$2 value=-?[0-9]+\"$" | sed -n '1s/^"\(.*\)"$/\1/p'
}
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" wait 30 >/dev/null
first="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: saved logins=1' <<< "$first" || fail "first login not reported: $first"
echo 'PASS: first login saved as 1'

# Owner must have initialized the probe on this fresh world. Keep the previous
# login-count checks above and below, which exercise the original attachment.
owner_line="$("$ctl" messages 200 | hca_records chat | grep -E '^"hca_attach: name=[A-Za-z0-9_]+ uuid=[0-9]+ present=0 value=-?[0-9]+"$' | sed -n '1s/^"\(.*\)"$/\1/p')" || fail 'owner attachment initialization not reported'
owner_name="$(sed -nE 's/^hca_attach: name=([A-Za-z0-9_]+) .*/\1/p' <<< "$owner_line")"
owner_uuid="$(sed -nE 's/.* uuid=([0-9]+) .*/\1/p' <<< "$owner_line")"
owner_value="$(sed -nE 's/.* value=(-?[0-9]+)$/\1/p' <<< "$owner_line")"
[[ -n "$owner_name" && "$owner_name" != HcaGuest && "$owner_uuid" =~ ^[0-9]+$ && "$owner_value" =~ ^-?[0-9]+$ ]] || fail "invalid owner probe: $owner_line"

# Vanilla per-player persistent data is an independent control for the restart.
"$ctl" command 'scoreboard objectives add hca_attach dummy' >/dev/null
"$ctl" command 'scoreboard players set @p hca_attach 11' >/dev/null
port=$((20000 + $$ % 30000))
"$ctl" lan open "$port" commands >/dev/null
guest_start
hca_wait_message 'hca_attach: name=HcaGuest uuid=' 20 || fail 'guest attachment initialization not reported'
guest_line="$(probe_line HcaGuest 0)" || fail 'guest initialization record missing'
guest_uuid="$(sed -nE 's/.* uuid=([0-9]+) .*/\1/p' <<< "$guest_line")"
guest_value="$(sed -nE 's/.* value=(-?[0-9]+)$/\1/p' <<< "$guest_line")"
[[ "$guest_uuid" =~ ^[0-9]+$ && "$guest_uuid" != "$owner_uuid" && "$guest_value" =~ ^-?[0-9]+$ && "$guest_value" != "$owner_value" ]] || fail "guest UUID/value not distinct: owner=$owner_line guest=$guest_line"
"$ctl" command 'scoreboard players set HcaGuest hca_attach 22' >/dev/null
"$ctl" command "execute if score $owner_name hca_attach matches 11 run say hca_attach_vanilla_owner_before" >/dev/null
"$ctl" command 'execute if score HcaGuest hca_attach matches 22 run say hca_attach_vanilla_guest_before' >/dev/null
hca_wait_message 'hca_attach_vanilla_owner_before' 20 || fail 'owner vanilla score was not set'
hca_wait_message 'hca_attach_vanilla_guest_before' 20 || fail 'guest vanilla score was not set'
guest_stop
"$ctl" command 'save-all' >/dev/null
"$ctl" quit >/dev/null
pid="$(hca_launch_pid)"
for _ in {1..60}; do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
kill -0 "$pid" 2>/dev/null && fail "game did not exit after quit"
"$ctl" launch --world HcaTest --wait --offscreen --no-pause \
    --resources "$resources" > "$t/relaunch.json"
"$ctl" wait 30 >/dev/null
second="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: saved logins=2' <<< "$second" || fail "relogin did not load count: $second"
echo 'PASS: saved count restored and incremented to 2'
hca_wait_message "hca_attach: name=$owner_name uuid=$owner_uuid present=1 value=$owner_value" 20 || fail 'owner attachment missing, changed, or initialized again after restart'
owner_restored="$(probe_line "$owner_name" 1)" || fail 'owner restored record missing'
[[ "$owner_restored" == "hca_attach: name=$owner_name uuid=$owner_uuid present=1 value=$owner_value" ]] || fail "owner restored wrong value: $owner_restored"
"$ctl" command "execute if score $owner_name hca_attach matches 11 run say hca_attach_vanilla_owner_after" >/dev/null
hca_wait_message 'hca_attach_vanilla_owner_after' 20 || fail 'owner vanilla score not restored'
"$ctl" lan open "$port" commands >/dev/null
guest_start
hca_wait_message "hca_attach: name=HcaGuest uuid=$guest_uuid present=1 value=$guest_value" 20 || fail 'guest attachment missing, changed, or initialized again after restart'
guest_restored="$(probe_line HcaGuest 1)" || fail 'guest restored record missing'
[[ "$guest_restored" == "hca_attach: name=HcaGuest uuid=$guest_uuid present=1 value=$guest_value" ]] || fail "guest restored wrong value: $guest_restored"
"$ctl" command 'execute if score HcaGuest hca_attach matches 22 run say hca_attach_vanilla_guest_after' >/dev/null
hca_wait_message 'hca_attach_vanilla_guest_after' 20 || fail 'guest vanilla score not restored'
echo "PASS: distinct owner and guest attachments and vanilla scores survived restart ($version)"

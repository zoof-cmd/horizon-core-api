#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=sleep-visual HCA_DEFAULT_TEST_DIR=/tmp/hca-sleep-visual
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
"$ctl" command 'summon hca_consumer:probe_cat 169.5 150 165.5 {NoAI:1b,Tags:["hca_sleep_target"]}' >/dev/null
"$ctl" command 'summon minecraft:cat 169.5 150 166.5 {NoAI:1b,Tags:["hca_sleep_control"]}' >/dev/null
port=$((20000 + $$ % 30000))
"$ctl" lan open "$port" commands >/dev/null
(cd "$guest_home" && HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" launch --offscreen --no-pause --resources "$launcher/resources/$version" >/dev/null)
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" connect "127.0.0.1:$port" HcaGuest >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" wait-ready 120 >/dev/null
"$ctl" command 'tp HcaGuest 167.5 150 165.5' >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" look-at 169.5 150.5 165.5 >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" wait 80 >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" messages 200 | grep -Fq 'hca_sleep: client pose=sleeping' || fail 'guest renderer did not see sleeping pose'
echo 'PASS: guest renderer saw sleeping pose; vanilla cat remains server-side control'
echo 'Note: pinned horizon-ctl entities does not expose pose; visually verify the vanilla cat remains standing.'

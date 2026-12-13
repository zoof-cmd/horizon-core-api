#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME=config HCA_DEFAULT_TEST_DIR=/tmp/hca-config
hca_setup "${1:-}"
hca_build
guest_home="$t/guest"
guest_socket="$t/guest.sock"
mkdir -p "$guest_home/config"
cp -r "$t/home/horizon-native-mods" "$guest_home/"
cp "$t/home/horizon-mods.txt" "$guest_home/"
printf 'probe = 83\n' > "$guest_home/config/hca_consumer-server.toml"
cleanup_both() {
    local rc="$1"
    if [[ -S "$guest_socket" ]]; then
        HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" quit >/dev/null 2>&1 || true
    fi
    hca_cleanup "$rc"
}
trap 'cleanup_both $?' EXIT
# hca_launch runs the game from $t; Horizon's global config is relative to
# that working directory, not HORIZON_HOME (which selects the mod home).
mkdir -p "$t/config"
printf 'probe = 17\n' > "$t/config/hca_consumer-server.toml"
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause

"$ctl" wait 60 >/dev/null
out="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: config server server_probe=17' <<< "$out" || fail "expected server server_probe=17, got: $out"
echo 'PASS: server loaded its config'
grep -Fq 'hca_consumer: config client server_probe=17' <<< "$out" || fail "expected client server_probe=17, got: $out"
echo 'PASS: integrated client reads server config'
port=$((20000 + $$ % 30000))
lan="$("$ctl" lan open "$port" commands 2>&1)" || fail "expected LAN server on port $port, got: $lan"
guest_launch="$(cd "$guest_home" && HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" launch --offscreen --no-pause --resources "$launcher/resources/$version" 2>&1)" || fail "guest launch failed: $guest_launch"
guest_connect="$(HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" connect "127.0.0.1:$port" HcaGuest 2>&1)" || fail "guest connection failed: $guest_connect"
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" wait-ready 120 >/dev/null
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" wait 60 >/dev/null
remote="$(HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" messages 100)"
grep -Fq 'hca_consumer: config client server_probe=17' <<< "$remote" || fail "expected remote client server_probe=17, got: $remote"
echo 'PASS: remote client received server config'
printf 'probe = 29\n' > "$t/config/hca_consumer-server.toml"
"$ctl" wait 100 >/dev/null
out="$("$ctl" messages 100)"
grep -Fq 'hca_consumer: config server server_probe=29' <<< "$out" || fail "expected reloaded server server_probe=29, got: $out"
echo 'PASS: server reloaded its config'
grep -Fq 'hca_consumer: config client server_probe=29' <<< "$out" || fail "expected reloaded client server_probe=29, got: $out"
echo 'PASS: integrated client sees reloaded server config'
HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" wait 60 >/dev/null
remote="$(HORIZON_HOME="$guest_home" HORIZON_CONTROL="$guest_socket" "$ctl" messages 100)"
grep -Fq 'hca_consumer: config client server_probe=29' <<< "$remote" || fail "expected reloaded remote server_probe=29, got: $remote"
echo 'PASS: remote client received reloaded server config'
echo "PASS: config test ($version)"

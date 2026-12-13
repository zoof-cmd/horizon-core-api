#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/harness.sh"
HCA_TEST_NAME="neoteleport" HCA_DEFAULT_TEST_DIR="/tmp/hca-neoteleport" HCA_MOD_DIR="examples/ports/neoteleport"
hca_setup "${1:-}"
hca_build
hca_launch --world HcaTest --seed 1 --creative --wait --offscreen --no-pause
"$ctl" wait 20 >/dev/null
"$ctl" command 'fill 158 149 160 178 149 168 minecraft:stone' >/dev/null
"$ctl" command 'tp @p 162.5 150 164.5' >/dev/null
"$ctl" wait 5 >/dev/null

# Run as the player: the port rejects home/warp commands from the console.
check_command() {
    local command="$1" expected="$2" out
    out="$("$ctl" command "execute as @p at @s run $command")"
    grep -Fq "$expected" <<< "$out" || fail "$command: ожидалось $expected; получено: $out"
    echo "PASS: $command"
}
check_position() {
    local expected="$1" out
    out="$("$ctl" command 'data get entity @p Pos')"
    grep -Fq "$expected" <<< "$out" || fail "ожидалась позиция $expected; получено: $out"
}

# The default catalog is zh_cn; assert the actual feedback, not just command success.
check_command 'sethome trial' "家 'trial' 已设置。"
"$ctl" command 'tp @p 170.5 150 164.5' >/dev/null
check_command 'home trial' "已传送到家 'trial'。"
check_position '162.5d, 150.0d, 164.5d'
check_command 'setwarp trial' "传送点 'trial' 已设置。"
"$ctl" command 'tp @p 170.5 150 164.5' >/dev/null
check_command 'warp trial' "已传送到 'trial'。"
check_position '162.5d, 150.0d, 164.5d'
check_command 'delhome trial' "家 'trial' 已删除。"
echo "PASS: neoteleport test (5 checks; $version)"

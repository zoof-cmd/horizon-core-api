# Attachment persistence: owner and guest

Static trace of official Horizon
`fe2aeab55844548807f4d4569ef6d4eae54906b1`. Source paths below are relative to
`/home/zoofpc/horizon-official-fe2aeab/source/horizon-fe2aeab/`.
These observations are **not** a runtime result.

* The HCA descriptor in `mod/src/attachments.rs:5-7` delegates to the SDK's
  persistent codec. SDK `crates/horizon-mod-runtime/src/attachments.rs:504-525`
  distinguishes an absent value from a decoded saved value; decoding can fail.
* `crates/horizon-client/src/game/modding/mod_api_host.rs:295-343` routes
  `Holder::Player(uuid)` to the acting player's temporary map or to the
  connected guest's map. A non-resident holder can be refused. The transfer
  back from a turn into the guest record is in
  `crates/horizon-client/src/game/network/lan_actions/turns.rs:1080-1090`.
* `crates/horizon-client/src/game/network/lan/mod.rs:1897-1903,1921-1944`
  documents that the guest record holds live attachments outside a turn and
  selects `save_owner` for the integrated owner, `save_after_disk` otherwise.
  `crates/horizon-client/src/lan/playerdata.rs:167-183,484,687,784,860-868`
  shows the owner save, guest save machinery, and serialization into each
  player's data. It does not prove either path was executed successfully here.
* Loading identifies the owner vs other guest in
  `crates/horizon-client/src/game/network/lan/mod.rs:3704-3715`. Owner loading
  selects a named file/fallback in `crates/horizon-client/src/lan/playerdata.rs:131-164`;
  guest loading reads their UUID file in `:86-128`. Both reach the `apply`
  attachment deserialization at `:378-387`. Test the actual saved identity,
  since an absent attachment can otherwise be mistaken for its default.

## Scenario

`tools/attach-test.sh` retains the original owner login count checks (`1`, then
`2`). The consumer also records a persistent `i64` identity probe per player,
derived from the two halves of the player's UUID. Before the restart the
script requires different UUIDs **and** different values; on reconnection it
requires the same UUID, `present=1` and the exact previously observed value
for each. A hash collision fails the test rather than weakening its check.
The consumer uses `get_existing` before initialization: a missing entry after
restart is reported as `present=0` and fails, even though the fixture then
initializes a new entry. Decode/write errors are reported and cannot satisfy
the expected line. A queue preserves individual reports when joins are close.

The independent vanilla control writes separate scoreboard values to the owner
and `HcaGuest`, verifies both before shutdown, and checks both again after a
complete host restart and guest reconnect. The guest exits before the host,
then the host receives `save-all` and exits. This verifies persisted values
only if the test actually reaches the final assertion; the script never treats
a failed connection as a pass.

## Running later

Requires an isolated Linux x86-64 test host with the exact official build,
official SDK, resources, a configured test instance and two controllable
clients. The test uses a local loopback LAN, separate guest home and control
socket. Native builds retain the launcher's ordinary consent and signature
checks; the operator must grant consent through the launcher beforehand.
Follow the setup in `tools/run-game-tests.sh`, then for example:

```bash
cd /path/to/hca-official-attach
export HORIZON_LAUNCHER_HOME=/absolute/path/to/isolated-launcher-home
export HCA_INSTANCE=isolated-test-instance
export HCA_RELEASE=exact-installed-official-release-name
export HCA_KEEP=1
bash tools/attach-test.sh
```

`HCA_RELEASE` must resolve to the SDK metadata and control binary checked by
`tools/lib/release.sh`; see `docs/official-release.md`. Retain the printed
test directory and `build.log` on failure. Port selection, offscreen client
startup and reconnect are not proven on this machine.

**Result in this worktree:** source inspection and lightweight static checks
only; no native build, two-client run, game execution, laptop access, or PASS.
The current machine is Linux aarch64 while this official game/SDK is x86-64.

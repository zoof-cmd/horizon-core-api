# Official Horizon compatibility audit (in progress)

HCA baseline: `86fa19451ae9124356b90685eaae18276ca37c5f`.
SDK: [`sdk-fe2aeab55844548807f4d4569ef6d4eae54906b1`](https://github.com/horizon-rust/horizon/releases/tag/sdk-fe2aeab55844548807f4d4569ef6d4eae54906b1);
game: [`nightly`](https://github.com/horizon-rust/horizon/releases/tag/nightly),
a moving tag. At inspection both identify commit
`fe2aeab55844548807f4d4569ef6d4eae54906b1`. SDK manifest reports game
`26.4.1`, Rust `1.99.1`, mixins `4b21053b491513f3991272cca1898e39889de06c`.
The Linux runtime's `horizon-prebuilt.json` reports the same commit and target
`x86_64-unknown-linux-gnu`. Downloaded Linux game, source, API source, API,
engine, runtime and build-data archives were checked against published SHA256SUMS.
Checksums do not establish that signatures have been verified.

Paths below refer to official source at the SDK commit unless otherwise stated.
Source checks alone do not demonstrate game compatibility.

## Existing HCA capabilities: priority

| Capability / fork dependency | Official candidate and decision | Required test / actual result |
|---|---|---|
| Click actor, `mod/src/interaction.rs` | `crates/horizon-mod-vocab/src/host/players.rs:19-26` exposes `acting_player()`; `crates/horizon-client/src/game/modding/native_server.rs:1741-1747` uses LAN context and UUID. Equivalence is unproven; do not invent an actor. | Owner and guest click, vanilla control: **not run**. |
| Owner and guest attachments across restart | `crates/horizon-client/src/game/network/lan/mod.rs:1898-1904` describes saving both, including live guest attachments. Verify HCA behavior rather than assuming equivalence. | Restart and restore both, vanilla control: **not run**. |
| Level reads from tick | `crates/horizon-mod-vocab/src/host/levels.rs:179,877,966,1163-1173` provides relevant reads and ticket operations. `crates/horizon-mod-vocab/src/hooks/level_reads.rs:12-15` permits unavailable biome data. Check semantics in context. | Tick reads and vanilla control: **not run**. |
| Level event excluding a player | `crates/horizon-mod-vocab/src/host/levels.rs:2090-2098` includes the acting player; no direct equivalent found. Investigate official mixin points. | Recipient exclusion and vanilla control: **not run**. |
| Set maximum air | `crates/horizon-mod-vocab/src/host/entities.rs:697-703,1478` exposes reads and current-air setter, not a maximum-air setter. Investigate official mixin points. | Changed maximum and vanilla control: **not run**. |
| Spawn without finalize | `crates/horizon-mod-vocab/src/host/levels.rs:1178-1213` documents finalization on the available spawn paths. Investigate official mixin points. | Spawn behavior and vanilla control: **not run**. |

## Historical MineColonies wishes

See [the historical requirements audit](official-gaps.md). Port migration is separate.

## Adapter decisions and remaining blockers

- `interact-test.sh`: client `host/menus.rs:91` local player; server `acting_player()` only. No guess when context is absent. Verify identity with the guest and owner before relying on it.
- `attach-test.sh` and `level-reads-test.sh`: unchanged semantics required; no restart or tick results yet.
- `level-event-test.sh`: `game/modding/native_level_events.rs:36` does not take a recipient filter. `None` uses broadcast; `Some` refuses dispatch.
- `max-air-test.sh`: `mobs.rs:4735`, `mobs/ai.rs:2442`, `entity_nbt.rs:2866` require coordinated changes to the species limit, breathing and persistence. No complete mixin route in the official catalog. Writes return failure; do not resave worlds carrying `MaxAirSupply`.
- `spawn-unfinalized-test.sh:30–32`: `game/modding/native_level_spawning.rs:36,63` uses finalizing sites. `game/mobs/creatures/mod.rs:1350–1375` invokes listeners before cancellation. Cancelling would still trigger other mods. No spawn attempted.
- No new mixins. These refusals are migration blockers, not implementations. See [upstream requirements](fork-plan.md).

## Updating the SDK

Match the upstream game and SDK commit, verify published sums, update the pins in all five manifests, `tools/fetch-sdk.py`, `tools/lib/release.sh` and its fixture. Run `bash tools/check-sdk.sh /absolute/cache` and `bash tools/lib/check-harness-local.sh`. Regenerate the registry lock with `horizon-launcher native-lock mod` on the matching official installation and review the diff. Verify using its native builder with normal permissions before running the suite.

## Build and test status

Pure tests pass offline on the baseline, but do not exercise the official SDK.
Official native builder, all examples, game tests, Windows and `.hmod` are
**not verified**. The current harness rewrites manifest SHA and must not be
used as proof of an official run. The old setup's shared cache can also select
archives from a different release. No signature verification is claimed here.

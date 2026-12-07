# Horizon Core API

A Fabric-API- and NeoForge-shaped library for [Horizon](https://github.com/zoof-cmd/horizon) native mods.
It is a mod of its own: install it beside the mods that need it. Built against the `zoof-cmd/horizon` fork.

```toml
# your mod's horizon-mod.toml
[dependencies]
horizon_core_api = "^0.1"
```

```rust
// Fabric names
use horizon_core_api::fabric::ServerTickEvents;
ServerTickEvents::END_SERVER_TICK.register(|server| { /* every server tick */ });

// NeoForge names
use horizon_core_api::forge::{NeoForge, event::tick::ServerTickEvent};
NeoForge::EVENT_BUS.add_listener::<ServerTickEvent::Post>(|e| { /* e.host, e.world_running */ });
```

Register listeners once, from your mod's `register` hook (see `examples/consumer`).

## What exists (0.1.0)

| Fabric | NeoForge | Horizon hook |
|---|---|---|
| `ServerTickEvents::START_SERVER_TICK` / `END_SERVER_TICK` | `ServerTickEvent::Pre` / `Post` | `server_tick` |
| `ClientTickEvents::START_CLIENT_TICK` / `END_CLIENT_TICK` | `ClientTickEvent::Pre` / `Post` | `client_tick_pre` / `client_tick_post` |
| `ServerPlayConnectionEvents::JOIN` / `DISCONNECT` | `PlayerEvent::PlayerLoggedInEvent` / `PlayerLoggedOutEvent` | `player_logged_in` / `player_logged_out` |

Status on `nightly-2026-12-03-7c2220d` (2026-12-05), checked by `tools/game-test.sh` (the test consumer, offscreen,
in a throwaway game home):
- **game-verified**: `END_SERVER_TICK`/`ServerTickEvent::Post`, `END_CLIENT_TICK`/`ClientTickEvent::Post`, `JOIN`/`PlayerLoggedInEvent`
  (equal Fabric and NeoForge counts: 600 server ticks, 612 client ticks, one join);
- **builds**: the `START`/`Pre` and `DISCONNECT`/`PlayerLoggedOutEvent` rows (wired the same way, not asserted yet).
What a call does less than its namesake is listed in the support matrix, `mod/src/pure/support.rs`.

## Rules

- Only this library hooks into the game. Mods that use it declare no mixins; CI checks this, and the
  library's own mixin count is a ratchet (`mixins-baseline.txt`). A missing hook goes into the
  `zoof-cmd/horizon` fork first; a mixin is a temporary measure with a support row saying why.
- The API is always the full call. Where Horizon cannot do it yet, the call exists, does what its support
  row says, and gets completed in the library only, without changes to the mods that use it.
- `mod/src/pure/` is game-free and tested with `cargo test --manifest-path pure-tests/Cargo.toml`.
- The API grows from real needs: before porting a mod, map its hooks to library calls.

## Layout

- `mod/`: the library (`fabric/`, `forge/`, `pure/`).
- `examples/consumer/`: a test mod that uses both layers and reports the counts in chat.
- `pure-tests/`: tests of the core.
- `.github/workflows/build.yml`: builds the library and the consumer against the newest fork nightly
  (also weekly, to see drift early) and publishes the library's `.hmod` on a `v*` tag.

## Licence

LGPL-3.0-or-later (`LICENSE`, with the GPL-3.0 text it extends in `COPYING`). A mod that uses the
library may have any licence; changes to the library itself stay open.

### Server, worlds and combat

`fabric::ServerLifecycleEvents` exposes `SERVER_STARTING`, `SERVER_STARTED`, `SERVER_STOPPING`
and `SERVER_STOPPED`. Their NeoForge counterparts live in `forge::event::server`.
Starting is before play; started requires a successful world open. Stopped can also follow failed startup.
Both integrated and dedicated servers are supported. Fabric listeners run first.

```rust
use horizon_core_api::forge::{NeoForge, event::{level::LevelEvent, entity::living::LivingDamageEvent}};
NeoForge::EVENT_BUS.add_listener::<LevelEvent::Save>(|e| println!("saved {}", e.dimension));
NeoForge::EVENT_BUS.add_listener::<LivingDamageEvent::Post>(|e| {
    println!("{} lost {} health", e.kind, e.container.health_damage());
});
```

Save fires per dimension. Post observes final damage, including zero, and cannot cancel the hit.
In Horizon it precedes death processing. Its level host is narrower than a world-write host.

### Cancellable interactions

Register `interaction::RIGHT_CLICK_ITEM`, `RIGHT_CLICK_BLOCK` or `ATTACK_ENTITY` from the consumer's registration hook. The first listener to return `mod_api::Flow::Cancel` (or set `event.cancelled`) stops this callback list. Item and block use run on client and server; restrict authoritative side effects to the server. For block use, set `*event.cancellation_result = mod_api::InteractionResult::Fail` before cancelling to prevent fall-through. Attack is server-only. The example consumer protects armor stands.

For a quick build check without downloading or linking the game, use `RUSTC=<SDK's exact rustc> tools/check-sdk.sh <installed SDK directory>`.

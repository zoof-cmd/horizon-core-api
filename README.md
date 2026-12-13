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

NeoForge `ScreenEvent::Opening` can cancel but cannot redirect to a consumer-owned
screen: SDK replacement ownership belongs to Core API. `ScreenEvent::Render`
exposes pre, background, foreground and post; cancelling pre skips stock drawing,
background and foreground, but post still runs.

`fabric::KeyBindingHelper::register_key_binding` uses the consuming mod's registrar and
mod id with an SDK `KeyRegistration`; its returned `key_mapping::KeyMapping` exposes
`is_pressed`, `was_pressed` and `consume_click` through a client host. The supplied owner
must match the registering mod. Horizon queues repeats as clicks only with no screen open,
and drops queued clicks on screen opening; the conflict context and modifiers also apply.
This wrapper has not yet been verified in game.
For NeoForge-shaped setup, construct `forge::client::RegisterKeyMappingsEvent::new`
inside the consumer's own registration hook and call `register`. It is an explicit
registration context, not an automatically dispatched mod-bus event.
`forge::input::InputEvent` exposes the SDK's noncancellable key event, cancellable
mouse-button pre, mouse-button post, and cancellable gameplay scrolling on
`NeoForge::EVENT_BUS`. Raw key events include repeats and consumed shortcuts;
scrolling is after accumulation and only on the gameplay path, not screen scroll.
`fabric::ScreenEvents` exposes global `AFTER_INIT`, `REMOVE` and `AFTER_RENDER`
observations; filter using the screen identity in each event. `AFTER_INIT` is
observed at most once per frame, and `REMOVE` runs before replacement rather than
being a per-screen-instance callback. NeoForge `ScreenEvent::Init::Post` and
`Closing` share these SDK phases. Fabric callbacks run before the NeoForge bus.
Screen keyboard and mouse pre-input listeners are global observations as well.
Fabric-shaped listeners return `Flow::Cancel` to prevent the action; NeoForge-shaped
pre-input listeners may set or clear `cancelled`. SDK screen input excludes some
loading, connection, dialog and prompt screens. Key press and character input are
separate: cancelling one does not cancel the other.
NeoForge screen input post phases are also exposed. Post keys/characters run
only for input the screen did not handle; mouse posts do not report handled or
double-click state and do not fire if the screen closed during handling.
`fabric::HandledScreens::register` and `forge::client::RegisterMenuScreensEvent`
attach a `MenuPart` through the consuming mod's registrar. The SDK asks for a
`Screen` layout for a content-owned, blockless menu; it is not a general screen
factory. All declared container slots must be positioned. Block-owned menus use
their block screen hooks, and recipe-book menus may use frozen layouts.
`world_render::STAGE` receives Horizon's five `render_level_stage` phases;
`fabric::WorldRenderEvents::LAST` selects `AfterLevel`. Both run during view
extraction rather than at draw time. Submitted geometry is subject to the SDK's
shared limits and shader/transparency stage fallbacks.
`WorldRenderEvents::BLOCK_OUTLINE` runs at `block_highlight` only for eligible
outlines after HUD/game-mode checks; it can cancel the default outline but does
not provide Fabric's replacement-rendering context.
Particle provider registration is exposed as `fabric::ParticleFactoryRegistry::EVENT`
and `forge::client::RegisterParticleProvidersEvent` on the event bus. These register
SDK tick providers with declarative spawn/sprite data, not Java particle factories;
callbacks receive the Core API's registration context, not the consumer's context.
`fabric::ColorProviderRegistry::BLOCK` and NeoForge
`RegisterColorHandlersEvent::BlockTintSources` register SDK block tint layers.
They are not Java block-color callbacks: world tint sources run on mesher threads,
without a Host, and the registration context belongs to Core API.
`fabric::ClientLifecycleEvents::CLIENT_STARTED` runs at SDK `client_setup`, after
the initial resource load. `ClientPlayConnectionEvents::JOIN` and `DISCONNECT`
use client-player login/logout; logout's player identity can be absent. Callbacks
receive SDK hosts/events, not Java network handlers. `CLIENT_STOPPING` is not
exposed: the SDK's stopping phase is later than Fabric's.
`forge::viewport` exposes `ComputeFovModifierEvent` and `ViewportEvent` fog,
camera pose and roll phases. Horizon asks pose and roll separately, not as one
NeoForge camera-angles event; fog changes RGB only, and invalid FOV modifiers
are rejected by the SDK. Camera edits do not move the hand or player aim.
`forge::render::RenderPlayerEvent::{Pre,Post}` and `RenderHandEvent` use the
corresponding SDK phases. The hand adapter exposes hand, pose and draw context,
not all NeoForge hand/player state; its drawing pose stack is distinct from the
default-hand pose. Cancelled player pre skips player post; cancelled hand drawing
retains geometry the listeners already submitted.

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

Status (2026-12-13): game-verified with `tools/lifecycle-test.sh` for integrated-server starting, started, stopping and stopped.

```rust
use horizon_core_api::forge::{NeoForge, event::{level::LevelEvent, entity::living::LivingDamageEvent}};
NeoForge::EVENT_BUS.add_listener::<LevelEvent::Save>(|e| println!("saved {}", e.dimension));
NeoForge::EVENT_BUS.add_listener::<LivingDamageEvent::Post>(|e| {
    println!("{} lost {} health", e.kind, e.container.health_damage());
});
```

Save fires per dimension. Post observes final damage, including zero, and cannot cancel the hit.
In Horizon it precedes death processing. Its level host is narrower than a world-write host.

Status (2026-12-13): game-verified with `tools/damage-test.sh` (damage pre/post, pig cap and cow control).

### Cancellable interactions

Register `interaction::RIGHT_CLICK_ITEM`, `RIGHT_CLICK_BLOCK` or `ATTACK_ENTITY` from the consumer's registration hook. The first listener to return `mod_api::Flow::Cancel` (or set `event.cancelled`) stops this callback list. Item and block use run on client and server; restrict authoritative side effects to the server. For block use, set `*event.cancellation_result = mod_api::InteractionResult::Fail` before cancelling to prevent fall-through. Attack is server-only. The example consumer protects armor stands.

Status (2026-12-13): game-verified with `tools/attack-test.sh` (cancellation, ordinary damage, and receiving-cancelled override).

For a quick build check without downloading or linking the game, use `RUSTC=<SDK's exact rustc> tools/check-sdk.sh <installed SDK directory>`.

### Blockbench and GeckoLib models

`bedrock` reads the files Blockbench exports for Bedrock and GeckoLib (`.geo.json`, `.animation.json`) and
draws them with Horizon's own `ModelPart`, so a port keeps its artists' files instead of rewriting models in code.

```rust
use horizon_core_api::bedrock;
let geometry = bedrock::geo::parse_geo(GEO)?;              // errors name the JSON path: bones[3].cubes[1].size
let mut model = bedrock::bake_model(&geometry[0])?;        // once; clone or reset_all_poses() each frame
let clips = bedrock::animation::parse(ANIMATION)?;         // Molang is compiled here, not per frame
let (_, walk) = &clips.animations[0];
if let Some(t) = bedrock::animation::play_time(walk.loop_mode.clone(), walk.animation_length, age / 20.0) {
    bedrock::apply_animation(&mut model, walk, t, &mut my_molang_context);
}
// Store a cursor per entity and animation; reset it on restart or animation change.
for event in cursor.advance(walk, age / 20.0, walk.loop_mode.clone()) {
    // Handle event.kind (sound, particle or instruction) in the mod.
}
draw.model_part(&model, "mymod:entity/thing", 0xFFFFFF);
```

Supported: nested bones, cubes with their own pivot and rotation (baked into `<bone>_r<n>` parts as Blockbench's
Java export does), box and per-face UV (including quarter-turn `uv_rotation`), inflate, mirror, negative sizes,
geometry 1.8.0, explicit `poly_mesh` triangles and quads with a single normal per polygon and normalized or texel UVs;
keyframes with `pre`/`post`, Bedrock
`lerp_mode` and GeckoLib's `vector`/`easing`/`easingArgs` (every GeckoLib easing; unknown names fall back to linear
as GeckoLib does); `loop` true, false and `hold_on_last_frame`; Molang with `math.*`, queries and variables through a
`MolangContext` you fill (GeckoLib sets `query.anim_time`). Not supported: texture meshes, mesh polygons with
different vertex normals (ModelPart has one normal per polygon), and non-explicit mesh index formats. Sound, particle
and timeline events are emitted by `animation::events_between` or `EventCursor`; the mod handles playback. Pass
unwrapped elapsed time and fully consume each iterator. Unsupported meshes fail with a JSON path rather than being ignored.

Status (2026-12-13): **game-verified** with `tools/model-test.sh`: the consumer replaces the pig's model with its
own file; the screenshots show the expected orientation, a 45° cube, and Molang and keyframed motion between frames.
The conversion rules come from Blockbench's Bedrock import and Java export and are documented in
`mod/src/pure/bedrock/bake.rs`. Vanilla sprites are named without a namespace (`entity/pig/pig_temperate`).

### Menus bound to an entity

`entity_menu::open(host, player, entity, menu, title, extra, options)` opens a mod menu for an entity, as a horse's
or a chest minecart's. The window remembers its entity (`entity_for` on the server, `client_entity` and
`client_extra` on the client, from the menu's opening data), and the library closes it once a server tick finds the
entity gone or dead, the player in another dimension or further than `max_distance` (default 8), or a rule given
to `set_still_valid` refusing. The engine itself checks none of this for menus without a block.

Status (2026-12-13): **game-verified** with `tools/menu-test.sh` on `nightly-2026-12-13-83fb8bb`: a cow opens its
menu on right-click, and the menu closes when the cow dies and when the player moves away, and stays open for 40
ticks while both are fine. The menu type is declared in `data/hca_consumer/horizon/menu/cow.json`, which a native
mod may carry.

### Persistent attachments

`attachments::saved` constructs a persistent typed attachment; `Audience::ServerOnly` keeps private player data server-side.

Status (2026-12-13): game-verified with `tools/attach-test.sh` (player login count survives a world restart).

### Typed networking

`network::register` declares typed payload handlers during registration; retain their tokens to send or reply.

Status (2026-12-13): game-verified with `tools/net-test.sh` (client ping 41 and server pong 42).

### Server resource reload

Register a listener through `resources::SERVER_RELOAD_LISTENERS` to prepare and publish data-pack resources on server reload.

Status (2026-12-13): game-verified with `tools/reload-test.sh` (packaged greeting loaded on join and read again on `/reload`).

### Transactional transfers

`transfer::simulate_insert` probes an insertion without committing; `move_exact` moves the requested amount atomically between slots.

Status (2026-12-13): game-verified with `tools/transfer-test.sh` (two chest slots, simulation, insufficient-source rollback and exact move).

### Module verification coverage

Status (2026-12-13): the table scopes the game evidence; unlisted operations are **builds only**
unless otherwise stated. A passing scenario does not verify every API in its module.

| Module | Status and reason |
|---|---|
| `fabric` | game-verified: tick/join via `game-test.sh`; lifecycle via `lifecycle-test.sh`. Start ticks and disconnect are builds only: no game assertions yet. |
| `forge` | game-verified: tick/join via `game-test.sh`, attack via `attack-test.sh`, damage via `damage-test.sh`. Other event adapters are builds only: no game assertions yet. |
| `interaction` | game-verified: attack cancellation via `attack-test.sh`. Item/block interactions are builds only: no game scenarios yet. |
| `entity_menu` | game-verified: `menu-test.sh`; custom validity rules and dimension changes are builds only: not exercised by that scenario. |
| `attachments` | game-verified: server-side player persistence via `attach-test.sh`; other holders, death copy and tracking sync are builds only: no game scenario yet. |
| `network` | game-verified: one typed play ping/pong via `net-test.sh`; other protocols and reconnects are builds only: not exercised. |
| `resources` | game-verified: server listener via `reload-test.sh`; other resource operations are builds only: not exercised. |
| `transfer` | game-verified: item simulation and exact chest transfer via `transfer-test.sh`; fluids and other storage providers are builds only: no game scenario yet. |
| `bedrock` | game-verified: model/animation consumer via `model-test.sh`; unsupported and unexercised format features are not covered. |
| `geckolib` | game-verified: `tools/geckolib-test.sh` checks a per-entity controller switching from spin to nod; transitions and other models are not covered. |
| `client` | game-verified: diamond tooltip and registered GUI-layer drawing via `tools/client-test.sh`; render-post remains builds only, with no game scenario. |
| `curios` | builds only: slot veto/change callbacks need an accessory provider and have no game scenario yet. |
| `pure` | game-free core: covered by `pure-tests`; its individual game integrations are scoped in the rows above. |

### Interaction phase limitations

`fabric::UseEntityCallback::EVENT` and `forge::PlayerInteractEvent::EntityInteract` use
`entity_interact`. On this SDK's entity path `Fail` falls through instead of reliably
stopping vanilla interaction; do not use it as an access-control boundary. `Pass` lets
other Fabric listeners run. `AttackBlockCallback` and `LeftClickBlock` only observe the
server's dig start, after reach/protection checks, not Fabric's client phase. `BEFORE`
and NeoForge `BlockEvent::BreakEvent` use the server's pre-destruction `break_block`
phase. `PlayerBlockBreakEvents::AFTER` and `CANCELED` are **stubs**: registration is
accepted but no notification fires. A pre-destruction hook cannot prove success or see
all earlier cancellations. See `SUPPORT` for the precise gaps; none of these new
adapters has yet been game-verified.

### Item data components

`fabric::DataComponentType<T>` and `forge::DataComponentType<T>` are the same small
NBT-backed descriptor for SDK `ItemStack::get`, `set` and `remove`. Register its
namespaced id during `fabric::DataComponentRegistry::EVENT` or the component-type
subset of `forge::event::RegisterEvent` from a mod's `register` callback, before the
SDK's component-type phase. The callbacks run on both sides. This is not Java's
arbitrary codec, network codec or generic registry API: the host registers NBT types,
and stack reads see the explicit patch, not effective item defaults. Do not assume
`set` on a detached `ItemStack` writes an inventory; place the changed stack through
an appropriate host operation. Names and values still need valid namespace and NBT
for the game. `tools/component-test.sh` verifies an integer NBT component given to a
player, restored after a world restart and displayed by a tooltip callback; it does
not prove parity for other codecs or item-default resolution.

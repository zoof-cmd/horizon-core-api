# Choosing the Rust equivalent of a Java modification

| Java mechanism | What to preserve when porting | Rust route | Horizon hook / boundary | Status |
| --- | --- | --- | --- | --- |
| Fabric API callback | Callback result contract and logical side; PASS, FAIL and success are not a single boolean. | `interaction::RIGHT_CLICK_BLOCK`/`RIGHT_CLICK_ITEM`: set the cancellation result and return `Flow::Cancel` for handled input. | `right_click_item`, `right_click_block` | builds only: item/block scenarios not asserted. |
| Forge or NeoForge event bus | Event phase, mutability, priority and whether cancellation is allowed. | `NeoForge::EVENT_BUS.add_listener_with_priority`; `LivingDamageEvent::Pre` changes the current hit, `Post` observes the final outcome. | `attack_entity`, `living_damage_pre/post` | game-verified: attack and damage fixtures; other events differ. |
| Mixin `@Inject` at HEAD/RETURN or after a particular field write | Identify the decision being changed and when side effects occur. A generic end-of-tick callback is not equivalent. | Use a scoped Part or named hook for the same phase. Add a hook in the fork if the engine does not expose that phase. | Depends on phase; no generic Mixin equivalent | not available: missing phases require a fork hook. |
| Access Widener / Class Tweaker (Fabric), Access Transformer (Forge/NeoForge) | Access declarations change visibility or extendability; they do not run gameplay logic. | Use a typed handle or host method for the needed operation. Do not publish an arbitrary memory offset or raw engine field as a mod API. | SDK typed handles and host methods | builds only: depends on the specific requested operation. |

Example: Artifacts' `attribute/invincibilityticks/LivingEntityMixin.java` adjusts the cooldown immediately after `damageCooldownTime` is set, on two Java paths. Horizon exposes the server hit's damage container before absorption, including the post-attack cooldown. A Rust listener can modify this value. Client feedback and repeat-hit timing require separate tests before claiming parity with that Artifacts feature.

The example consumer and `tools/game-test.sh` exercise a narrower contract: cap damage only to pigs; ordinary damage to cows is unchanged.

For NeoForge-style attack listeners use `forge::event::entity::player::AttackEntityEvent`.
Ordinary listeners skip a cancelled attack. `add_listener_receiving_cancelled` opts in at a
specified priority; clearing `args.cancelled` lets subsequent ordinary listeners run. This
applies within the library, after its interaction callbacks. By contrast, Mixin `cancel()`
at a cancellable injection returns from the target method at that point: earlier side effects
are not undone. A RETURN injection can replace an already computed value.

Further reading: [Fabric callbacks](https://docs.fabricmc.net/develop/events),
[Forge events](https://docs.minecraftforge.net/en/latest/concepts/events/),
[NeoForge events](https://docs.neoforged.net/docs/concepts/events/), and
[Mixin callback injectors](https://github.com/SpongePowered/Mixin/wiki/Advanced-Mixin-Usage---Callback-Injectors).

## World generation (26.3)

Register a `worldgen::Feature<FC>` with `register_feature(registrar, "vein", feature)` in the
consumer's `Hooks::register`. `FC: FeatureConfiguration` declares the flat SDK `DatapackField`
schema and converts a validated `DatapackEntry` to the Rust config. In `place`, use `context.origin`,
`context.level`, `context.config` and `context.random()` on the generation worker. Return `Ok(false)`
if nothing was placed, `Err(FeatureError)` for failures. Do not use a server host or a separate RNG.

Java's `ConfiguredFeature` (`data/<ns>/worldgen/configured_feature/<id>.json` in older packs)
is **`data/<ns>/worldgen/feature/<id>.json`** here, e.g. `{"type":"demo:vein","size":4}`.
Fields sit beside `type`. `data/<ns>/worldgen/placed_feature/<id>.json` names that feature and
its ordered placement modifiers. Use `ResourceKey::<PlacedFeature>::new("demo:tin")` for a biome
reference. `data_path()` gives the pack path; keys do not install resources or check pack contents.

`fabric::BiomeModifications::add_feature(r, "add_tin", selector, "underground_ores", key)`
uses SDK `declare_biome_modifier`. Build `selector` with `BiomeSelector::matching(["#minecraft:is_overworld"])`.
Alternatively save `forge::BiomeModifiers::AddFeaturesBiomeModifier::new(selector, step, &[key])?.json()`
as `data/<ns>/neoforge/biome_modifier/add_tin.json`. Horizon already reads these files; do not declare
the same modification twice. Example:

```json
{"type":"neoforge:add_features","biomes":"#minecraft:is_overworld","step":"underground_ores","features":"demo:tin"}
```

`examples/consumer/src/ore_demo.rs` registers `hca_consumer:seam`. Its files under
`examples/consumer/data/hca_consumer` connect a four-block copper seam to the underground ores
step in Overworld biomes, with two attempts at Y 8–48. Test in newly generated chunks, or use
`/place feature hca_consumer:copper_seam` at a stone position to exercise just the configured feature.

### Structures

`register_structure_type(r, "tower", ty)` registers an SDK `StructureType` (generation point,
piece loading, after-place) and its `StructurePiece` implementations. Use that type ID in
`data/<ns>/worldgen/structure/tower.json`. Add weighted structure IDs and placement rules in
`worldgen/structure_set/<id>.json` under the same namespace for natural generation.

For a data-only jigsaw use `type: "minecraft:jigsaw"` and `start_pool: "demo:huts"` in the
structure, with generation step, biomes, start height, size and distance limits. Put the pool at
`data/demo/worldgen/template_pool/huts.json`; its weighted `minecraft:single_pool_element`
entries reference e.g. `location: "demo:huts/red"` → `data/demo/structure/huts/red.nbt`.
Use `minecraft:empty` as the terminating fallback. The engine resolves pool links.

On the server `StructureTemplateManager::get(host, &key, at, rotation, mirror)` resolves the
palette and transforms the snapshot. `place_in_world(host, level, snapshot, flags)` writes absolute
positions and block-entity data in order. It returns the number changed; errors can leave partial writes.

### Dimensions

`data/demo/dimension/moon.json` defines the level `demo:moon`, for example:

```json
{"type":"minecraft:overworld","generator":{"type":"minecraft:noise","settings":"minecraft:overworld",
"biome_source":{"type":"minecraft:fixed","biome":"minecraft:plains"}}}
```

To customize height, lighting and gameplay properties, copy a matching 26.3 dimension type to
`data/demo/dimension_type/moon.json`, adjust `min_y`, `height`, `logical_height` and the other
settings consistently with the generator, and reference `"type":"demo:moon"` in the dimension.
Alternatively `worldgen::register_dimension` supplies SDK `DimensionSettings` below pack overrides.
The pinned SDK also accepts native `ChunkGenerator` and `BiomeSource` implementations via
`register_chunk_generator` and `register_biome_source`. Register in `Hooks::register` before level
creation. Keep worker code deterministic; `noise_biome` selects an index in `possible_biomes` at quart coordinates.

`ResourceKey::<Level>::new("demo:moon")?.resolve(host)` looks up an open level. Use
`ServerPlayer(player).teleport_to(host, &key, [0.5, 80., 0.5], None)` or
`change_dimension(host, entity, &key, pos, Some([yaw, pitch]))` on the server.
The SDK doesn't create safe ground. Players arrive after the tick; observe `player_changed_dimension`
for completion. A fake player or a cancelled travel request can still return true.

## GeckoLib entities

A GeckoLib entity's `GeoModel` names three files: geometry, texture and animations. Keep the files and port the
Java around them:

| GeckoLib (Java) | Horizon Core API | Horizon hook / boundary | Status |
| --- | --- | --- | --- |
| `GeoModel.getModelResource` / `getAnimationResource` | `bedrock::geo::parse_geo`, `bedrock::animation::parse` (from `include_str!` or a client reload listener) | Pure parser; optional SDK resource listener | game-verified: `model-test.sh` fixture; reload path builds only. |
| `GeoEntityRenderer` | an `EntityRenderer` registered in `register_entity_renderers` that calls `bedrock::bake_model` once and `draw.model_part` per frame | `register_entity_renderers`, `EntityRenderer::submit` | game-verified for a vanilla pig; native-owned types blocked by #21564. |
| `AnimationController` + `RawAnimation.thenLoop` | `geckolib::AnimationController` selects and applies baked SDK `KeyframeAnimation` clips; Bedrock clips need an adapter or the separate `bedrock::apply_animation` path. | SDK `AnimationState`, `KeyframeAnimation` | game-verified: `geckolib-test.sh`; blending unavailable. |
| Molang queries (`query.anim_time`, `query.ground_speed`) | your `MolangContext`; the entity render state carries age, walk position and speed | Caller-supplied `MolangContext` and render state | game-verified for time query only; other queries are caller-defined. |

The renderer is drawn from the entity's feet without rotation: turn by `180 - body_rot` about Y, scale by
`(-1, -1, 1)` and move down 1.501 blocks, as `LivingEntityRenderer` does. Horizon draws registered renderers for
vanilla mobs and content mods' types; a native mod's own entity types are not drawn yet (horizon-rust/horizon#21564).

## Porting map and verification

This map describes **Horizon Core API in this checkout**, not every hook available in Horizon itself.
`game-verified` names exactly the scenario exercised, not full API parity. `builds only` means the
adapter compiles, but the specified behaviour has not been demonstrated in a game; pure unit tests
are noted separately. `not available` means there is no corresponding library adapter or no usable
host integration in the pinned SDK. Recheck SDK, branch and upstream issue status when porting.
The support matrix is `mod/src/pure/support.rs`; the runnable fixtures are in `examples/consumer`
and `tools/*-test.sh`.

### Lifecycle, ticks and events

| Java / use case | Horizon Core API | Horizon hook / boundary | Status, scope or blocker |
| --- | --- | --- | --- |
| Fabric `ServerTickEvents.END_SERVER_TICK`; NeoForge `ServerTickEvent.Post` | `fabric::ServerTickEvents::END_SERVER_TICK`; `forge::event::tick::ServerTickEvent::Post` | `server_tick` / `ServerTickEnd` | game-verified: equal counts, `tools/game-test.sh`; callbacks receive `ServerHost`, not `MinecraftServer`. |
| Fabric `START_SERVER_TICK`; NeoForge `ServerTickEvent.Pre` | `ServerTickEvents::START_SERVER_TICK`; `ServerTickEvent::Pre` | `server_tick` / `ServerTickStart` | builds only: no game assertion for this phase. |
| Fabric client start/end tick; NeoForge `ClientTickEvent.Pre/Post` | `fabric::ClientTickEvents`; `forge::event::tick::ClientTickEvent` | `client_tick_pre`, `client_tick_post` | game-verified: end/post count in `game-test.sh`; start/pre builds only. Client ticks can run on title screens. |
| Fabric join; NeoForge `PlayerLoggedInEvent` | `ServerPlayConnectionEvents::JOIN`; `PlayerEvent::PlayerLoggedInEvent` | `player_logged_in` | game-verified: `game-test.sh`; callback carries UUID and name. |
| Fabric disconnect; NeoForge `PlayerLoggedOutEvent` | `ServerPlayConnectionEvents::DISCONNECT`; `PlayerEvent::PlayerLoggedOutEvent` | `player_logged_out` | builds only: no assertion in the game fixture. |
| Fabric server lifecycle; NeoForge `ServerStarting/Started/Stopping/StoppedEvent` | `fabric::ServerLifecycleEvents`; `forge::event::server::*` | `server_starting`, `server_started`, `server_stopping`, `server_stopped` | game-verified: Fabric callbacks on an integrated server, `lifecycle-test.sh`; NeoForge counterparts and dedicated-server path build only. |
| NeoForge `LevelEvent.Save` | `forge::event::level::LevelEvent::Save` | `level_save` | builds only: no game assertion; fires per dimension. |
| NeoForge `LivingDamageEvent.Pre/Post` | `forge::event::entity::living::LivingDamageEvent::Pre/Post` | `living_damage_pre`, `living_damage_post` | game-verified: `damage-test.sh`; pre changes the damage container, post observes final health damage. The host is `LevelRandomHost`, not a full writable server host. |
| Fabric attack / NeoForge `AttackEntityEvent` | `interaction::ATTACK_ENTITY`; `forge::event::entity::player::AttackEntityEvent` | `attack_entity` | game-verified: `attack-test.sh`, including cancellation and `add_listener_receiving_cancelled`. Interaction listeners run before the NeoForge bus. |
| Fabric item or block use callback | `interaction::RIGHT_CLICK_ITEM`, `RIGHT_CLICK_BLOCK` | `right_click_item`, `right_click_block` | builds only: side and result handling are wired, but no game scenario yet. A cancelled block action with `Pass` can still fall through to item use; use `Fail` when appropriate. |
| Fabric callback phases / `addPhaseOrdering` | `pure::event::Event` | library dispatch, no game hook | not available: listeners run in registration order; phases/order dependencies are not implemented. |
| NeoForge `@SubscribeEvent` discovery | `forge::NeoForge::EVENT_BUS.add_listener*` | `pure::bus::EventBus`, then the specific hook above | not available: no annotation scanning; explicitly register listeners. Priority and receive-cancelled are available for bus events; cancellation is presently exposed for attack. |
| Custom generic events / data catalog | `pure::event`, `pure::bus`, `pure::catalog` | pure Rust, no engine hook by itself | builds only in-game: game-free core has `pure-tests`; registering a pure event does not subscribe to a new Horizon event. |

### Storage, networking and menus

| Java / use case | Horizon Core API | Horizon hook / boundary | Status, scope or blocker |
| --- | --- | --- | --- |
| Fabric attachment / NeoForge `AttachmentType` | `attachments::saved`, `Audience` | SDK `AttachmentType` / `Holder`, host attachment store | game-verified: server-only player login count survives restart, `attach-test.sh`; other holders, death copying and tracker sync build only. |
| Fabric Transfer API / NeoForge item capability | `transfer::simulate_insert`, `transfer::move_exact` | SDK `ResourceHandler` and `HostTransaction`; e.g. block `ITEMS` capability | game-verified: item slots in two chests, simulation and rollback, `transfer-test.sh`; fluids and other providers build only. The mod must locate handlers itself. |
| Fabric payload registration / NeoForge `PayloadRegistrar` | `network::register`, `ToServer`, `ToClient`, `PayloadCodec` | SDK payload registrar and context, not a Core API `Hooks` event | game-verified: typed play ping/pong, `net-test.sh`; configuration, other protocols and reconnects build only. Sender comes from connection context, not an untrusted payload field. |
| Entity-bound menu, e.g. horse or chest minecart | `entity_menu::{open, entity_for, client_entity, client_extra, set_still_valid}` | SDK `PlayerRef::open_mod_menu`; library handles `menu_closed` and checks on `server_tick` | game-verified: cow menu, death, distance and 40-tick control, `menu-test.sh`; dimension and custom rules build only. A menu type and client screen must be registered. |
| `SimplePreparableReloadListener`, Fabric resource reload | `resources::SERVER_RELOAD_LISTENERS` | `add_server_reload_listeners`; SDK `ServerReloadListener::prepare` / `ReloadApply` | game-verified: packaged data at join and `/reload`, `reload-test.sh`. Other reload/resource operations build only. |
| Trinkets/Curios equip and unequip callbacks | `curios::{allow_change, on_change}` | `mod_slot_will_change`, `mod_slot_changed` | builds only: needs an actual accessory storage provider; no fixture exercises it. These callbacks alone do not create slots. |
| Trinkets `slots`/`entities`, Curios slot definitions | `trinkets::{Definitions, Slot, may_place, DropRule}` (`pure::trinkets`) | pure Rust parsing and merging; no game hook | builds only: `pure-tests/trinkets.rs` checks the model, not in-game inventory integration. Dynamic validators, registry resolution, Curios inline entity slots/conditions, GUI/cosmetic behaviour and per-item drop overrides are not implemented. |
| Trinkets/Curios inventory slots and their placement rules | no Core API host adapter yet | prospective `player_set_mod_inventory_slots`, `mod_inventory_slot_rules`, `mod_inventory_slot_may_pickup`, `mod_inventory_slot_position` | not available in the pinned SDK: candidate host API exists on `zoof-cmd/horizon` branch `feature/mod-inventory-slots`; availability and behaviour must be rechecked before use. |

### Rendering, animation and client UI

| Java / use case | Horizon Core API | Horizon hook / boundary | Status, scope or blocker |
| --- | --- | --- | --- |
| Blockbench Bedrock model / GeckoLib `.geo.json` and `.animation.json` | `bedrock::{geo, animation, molang, bake_model, apply_animation}` | consumer registers an SDK `EntityRenderer` through `register_entity_renderers`; draws with `BlockEntityDrawContext::model_part` | game-verified: vanilla pig model and animation, `model-test.sh`; unsupported `poly_mesh`, texture meshes, `uv_rotation`, 1.8.0 geometry, sound/particle/timeline events. |
| GeckoLib per-entity animation controller | `geckolib::AnimationController` | SDK `AnimationState` and baked `KeyframeAnimation` called from renderer | game-verified: spin → nod, `geckolib-test.sh`. Controller has no transition blending; Bedrock `Animation` is not a `KeyframeAnimation` and requires adaptation. Keep state per entity, not per renderer type. |
| GeckoLib Molang query | `bedrock::molang::MolangContext` | caller supplies values from render state | game-verified only for the consumer's time-based example; arbitrary queries/variables are caller responsibilities. |
| Replace existing entity renderer | SDK `EntityRenderer`, `register_entity_renderers`; `bedrock` helps create model | SDK registration hook, not a Core API listener | game-verified: vanilla pig; native mod's **own** entity types are not drawn in the affected engine ([horizon-rust/horizon#21564](https://github.com/horizon-rust/horizon/issues/21564)). Content-mod types differ; recheck the fix on the target version. |
| Extended per-entity render state / GeckoLib custom fields | no Core API adapter | candidate SDK `register_render_state_modifiers`, render-state data | not available in pinned Core API/SDK: work on `zoof-cmd/horizon` branch `feature/render-state-data`; current `EntityRenderState` in the tested SDK has no arbitrary tag/name field. |
| Detached camera state | no Core API adapter | candidate `camera_detached` hook | not available in pinned Core API/SDK: work on `zoof-cmd/horizon` branch `feature/camera-detached`; verify its eventual API before depending on it. |
| NeoForge `ItemTooltipEvent` | `client::ITEM_TOOLTIP` | `item_tooltip` | game-verified: diamond tooltip line, `client-test.sh`. |
| NeoForge `RegisterGuiLayersEvent` / custom HUD layer | `client::REGISTER_GUI_LAYERS`, `client::GUI_LAYER_DRAW` | `register_gui_layers`, `gui_layer_draw` | game-verified: registered HUD text, `client-test.sh`; only the named fixture layer is asserted. |
| Screen post-render callback | `client::SCREEN_RENDER_POST` | `screen_render_post` | builds only: no game fixture yet. |

## Common porting traps

1. **Texture sprite names:** vanilla sprites passed to the draw API use names such as
   `entity/pig/pig_temperate`, without the `minecraft:` namespace. Mod-owned sprites still use the
   documented namespaced form where required; check the specific draw method rather than stripping
   every namespace.
2. **Native package paths:** package resources under `assets/<namespace>/...` and
   `data/<namespace>/...`; native `.hmod` also needs its manifest and source files at their allowed
   locations. Do not put resources in an arbitrary root folder. A native mod can carry both trees.
3. **Entity renderer coordinates:** submission starts at the entity's feet, with no automatic yaw.
   Apply the appropriate entity/body rotation and scale yourself; the pig's `180 - body_rot`, axis
   flip and `-1.501` translation are the tested example, not a universal transform for all models.
4. **Native registered entity types:** a renderer for a native mod's own entity type is affected by
   [#21564](https://github.com/horizon-rust/horizon/issues/21564); the tested vanilla-pig replacement
   does not prove that path works. Check target engine version before promising the port is usable.
5. **Blockless menus:** the engine does not check `stillValid` for a menu without a block. Use
   `entity_menu` for its per-server-tick entity, distance and dimension checks; other blockless
   menus need their own validity policy. Declare a mod menu type and provide its client screen.
6. **Renderer errors:** returning `Err`, panicking, or a refused/trapped renderer call disables that
   renderer until the next resource load; the engine falls back to its normal renderer. Validate
   assets early and report errors rather than treating an absent model as a transient frame miss.
7. **Raw events are not Java semantics:** distinguish logical sides and return/cancellation values;
   a Mixin at a particular instruction is not equivalent to an arbitrary tick event. Do not add
   consumer mixins to bridge a missing phase: propose the missing engine hook in the fork.
8. **Status is scoped:** passing a screenshot test for a vanilla entity, a single inventory holder,
   or a particular connection path does not establish parity for all entities, holder types or sides.
   Keep regression scenarios and the support matrix alongside the port.

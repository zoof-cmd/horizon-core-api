# Horizon Core API

Fabric naming adapters: `AttachmentRegistry::create` builds the existing SDK
attachment descriptor with a static namespace/name and initializer.
`persistent`, `copy_on_death` and `sync_to_tracking_clients` use SDK semantics;
separate sync codecs and recipient predicates are not supported. The SDK
descriptor's own get/set/remove methods take an explicit host and holder, not
Java entity extension methods.
`world::Player` and `world::LivingEntity` expose attachment access using their
SDK holders; use `Player` for players, since `LivingEntity` uses an entity ID
and SDK player attachments are keyed separately. Modification initializes an
absent value and writes the returned replacement.

`HudElementRegistry` queues before/after/first/last layers through
`register_gui_layers`; placement and identifiers are validated by the SDK.
Its rendering callback receives the SDK layer event. Removal and replacement
cancel the original layer in its pre hook; its ordering slot remains, and a
replacement uses the pre-draw context rather than Java's original callback.
`BlockEntityRendererFactories` delegates to the integrated block-renderer adapter.
`DynamicRegistries` delegates to SDK datapack registration: it accepts the
SDK's declarative fields rather than arbitrary codecs; synced registries
require clients to have the mod.
Tracking notifications carry the SDK's last-tick snapshot and can name a
departed entity or player. Item-use events follow SDK client prediction and mob
limitations; a cancelled Tick runs the use out instead of simply stopping it.
TagsUpdated reports the SDK cause; reload-phase host capabilities are limited.

Loader metadata adapters are partial: `is_mod_loaded`/`is_loaded` and
`is_development_environment` always return false, not a reliable negative
lookup. `get_game_dir` needs a World-phase Horizon host; environment type and
dist use the host's physical process. See `docs/api-gaps.md`.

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
`is_pressed`, `is_down`, `was_pressed` and `consume_click` through a client host. The supplied owner
must match the registering mod. Horizon queues repeats as clicks only with no screen open,
and drops queued clicks on screen opening; the conflict context and modifiers also apply.
This wrapper has not yet been verified in game.
For NeoForge-shaped setup, construct `forge::client::RegisterKeyMappingsEvent::new`
inside the consumer's own registration hook and call `register`. It is an explicit
registration context, not an automatically dispatched mod-bus event.

For a mod-owned screen, `screens::WidgetActions::add_renderable_widget` adds an SDK
button and its callback to one `Widgets` group. Route each group's input `Outcome`
through the matching `WidgetActions::handle`; neither adding nor dispatching occurs
automatically, and this does not edit a vanilla screen's widget collection.
`GuiGraphics::render_item` omits count text; call `render_item_decorations`
separately for the count and slot decorations, without drawing the icon again.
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

`gui::GuiGraphics` adapts a hook's SDK `DrawContext` for text, fill, textures,
items, text tooltips, clipping and 2D translation. Its pose has no scale/rotation,
has an eight-entry limit and is shared across listeners; balance pushes and clips.
Text drawing takes plain strings, and `render_item` omits count decorations.
Styled text can instead use `draw_component` / `draw_centered_component`,
with the latter measuring through the client host.
`forge::RegisterGuiLayersEvent` on the event bus provides `register_above`,
including `VanillaGuiLayers::HOTBAR`; `RenderGuiLayerEvent::Pre` can hide a
vanilla or mod layer. Horizon still fires Post after cancellation and groups
some vanilla layers. Fabric's `HudRenderCallback` currently runs at
`gui_render_post`, after screens and even with F1; `HudLayerRegistrationCallback`
uses the existing SDK layer-registration callback.
`register_above` rejects duplicate ids already collected by Core API, but its
return value cannot report later SDK rejection or a collision from another mod.
Choose a unique id: a callback may otherwise draw into another mod's layer.
`fabric::ItemTooltipCallback::EVENT` and `forge::ItemTooltipEvent` share the
existing item-tooltip hook; Fabric callbacks run before the event bus.
`tooltips::register_image` attaches an image provider to an item via its own
registrar. The SDK skips hidden tooltips and crossbow projectile sub-tooltips;
image Parts are item-bound, not general Java tooltip-component factories.
`forge::RenderTooltipEvent::{GatherComponents,Pre}` exposes the SDK's
cancellable gathering and pre-render phases. The SDK draws text before images
even if their gathered elements are interleaved; pre exposes the anchor before
the tooltip positioner applies offsets.
`RenderTooltipEvent::Texture` selects the SDK tooltip style or fallback colours.
`component::Component` wraps SDK `Text` with `literal`, `translatable`,
`with_style(ChatFormatting)` and `append`; translations remain unresolved until
the game displays them. `into_text` passes it to SDK APIs.
`item_models::{register_range,register_select,register_tint}` bridges SDK item
model properties and tint sources; `CONDITION` handles conditional properties.
The item's resource JSON must name the namespaced source. These are not legacy
per-item `ItemProperties` registrations or direct Java item-color callbacks.
`ItemProperties::register` is a range-source convenience, and
`ColorProviderRegistry::ITEM.register` registers a JSON tint-source id. Both
return false for a duplicate id registered through these helpers; SDK rejection
or collisions with separately registered mods are not reflected in that result.
Choose an id unique to your mod: callbacks are global, so an evaluator can still
run for a colliding id even if the SDK rejects this library's registration.
`screens::Screen` wires init, render and keyboard/mouse callbacks for an SDK
mod-screen shell opened by `screens::open`. Init is an observed post-init phase
and rendering is post-screen; state survives reopening. `ButtonBuilder` builds
an SDK button, `EditBox` aliases its text field, and `Widgets` reports outcomes
rather than invoking a Java button callback. `AbstractSliderButton` is a
library-managed slider: route input and react to value changes yourself; it is
not integrated into SDK `Widgets` focus or narration.
`forge::event::GetEnchantmentLevelEvent` observes gameplay enchantment reads on
both sides. Edits affect the current read, not the stack's saved enchantments,
anvil, grindstone or tooltip. `forge::event::ItemFishedEvent` runs server-side
before rewards; cancellation still damages the rod. Unlike NeoForge, the SDK
allows changing the drop list itself. Invalid stack writes discard the entire
event write-back, including cancellation and rod damage.

Enchantments are data-driven: define `data/<namespace>/enchantment/<name>.json`
in a data pack, and enchantment tags in
`data/<namespace>/tags/enchantment/<name>.json`. `enchantments::ResourceKey<Enchantment>`
stores a stable identifier; it is not a resolved holder. Import
`enchantments::ItemStackEnchantmentsExt` for `get_enchantments()` and `enchant`.
`EnchantmentHelper::get_item_enchantment_level` and `get_enchantments` read the
stack's component patch only, not inherited defaults or other mods' gameplay
level modifiers. If both components are present, `stored_enchantments` wins.
Malformed components return an error. `enchant` checks support and compatibility
before merging a component patch, and requires a client host because the SDK's
support check is client-only. The support check also applies to enchanted books;
if the SDK reports the book unsupported, the operation refuses it. The game
validates writes at its stack boundary.
Other gameplay-level operations missing from the SDK are in `docs/api-gaps.md`.

`items::ItemStackExt` provides damageability, effective maximum damage,
damage override access and repair-material checks over SDK item resources.
`get_damage_value` reads the stack override, not an inherited damage default;
the game validates written damage when it accepts the stack.

`abilities::register` attaches an item-scoped `can_perform_action` part;
`ItemAbilities` and its `ToolActions` alias name the currently queried
shield and shears actions. Horizon does not yet query these rules at every
vanilla action site, nor expose a general host-side ability query.

The event bus also exposes `BlockEvent::BlockToolModificationEvent` after the
block's own part (including simulated queries), `LivingExperienceDropEvent`,
`AnvilUpdateEvent`, `GrindstoneEvent::{OnPlaceItem,OnTakeItem}`, and
`PlayerEvent::{ItemCraftedEvent,ItemSmeltedEvent}`. Grindstone take cancellation
does not undo taking the result; it skips XP, sound and input consumption.
Crafting is a server-side notification after a grid result is taken. Smelting
follows the SDK's result-slot notification, including its zero-count cases.
`server_ui::ServerBossEvent` uses the SDK's saved custom boss bars: callers
choose a unique id, update health and manage viewers. These bars and their
memberships persist across sessions, unlike ephemeral mob bars. Progress uses
one million integer steps. `server_ui::Scoreboard` exposes SDK team creation,
colour and membership, and `send_action_bar` targets a player.

`displays::spawn` summons a display in the current server level; use
`Display::from_entity` to edit its text, item, block, transformation or
billboard. Spawn ids may not resolve until a transaction commits.
Scoreboard and team operations also use validated console commands.
`send_title` preserves literal and translated components, children, colour and
standard decoration styles. Other text forms are refused, not flattened.
Register each namespace with `register_boss_namespace` during mod registration,
before server startup, to reserve and clean its `<namespace>:boss/` prefix.
`ServerBossEvent::for_entity` derives its id from the entity UUID and removes
the custom bar on entity leave or normal server stop. Dropping the handle does
not remove a bar. See `docs/api-gaps.md`.
`forge::event::RaidStateChangeEvent` forwards Horizon's raid state hook; its
raid handle permits SDK raid reads. This is not a direct NeoForge event
equivalent, and a terminal raid already removed from storage cannot be read.

## What exists (0.1.0)

`forge::event::entity::BabyEntitySpawnEvent` observes server animal breeding
before construction. Parent IDs, player UUID and child type are available;
`get_child` is `None` and `set_child` returns an error. Cancellation removes
the baby and rewards, but parents still enter cooldown. Egg-laying and some
other breeding paths are not covered; this adapter has not been game-verified.

`forge::event::entity::living::LivingKnockBackEvent` can change strength and
ratios or cancel before knockback resistance. The SDK supplies the current
push source and held-item snapshots, not necessarily the victim's last damage
source; this adapter has not been game-verified.

Custom flower-pot insertion is not exposed by the pinned SDK: copying a
potted block template does not register a new plant mapping. See
`docs/api-gaps.md` for the required engine registration boundary.

In one-time setup call `fabric::BuiltinItemRendererRegistry::INSTANCE.register("example:dial", renderer)`
with an `Arc` implementing `item_render::BlockEntityWithoutLevelRenderer` (SDK `SpecialModelRenderer`).
`extract` returns pack model parts. Select the **model type** in `assets/example/items/dial.json`:
`{"model":{"type":"minecraft:special","base":"example:item/dial","model":{"type":"example:dial"}}}`.
There is no direct per-item buffer callback.

`block_render::BlockEntityRenderers::new(r).register(&kind, provider)` attaches a
renderer during native registration. NeoForge spelling: `EntityRenderersEvent::RegisterRenderers::new(r)`
and `.register_block_entity_renderer(...)`. The provider runs lazily on client use.
Fabric `BlockEntityRendererFactories::register(r, &kind, |ctx| renderer)` and
the client `EntityRenderersEvent::RegisterRenderers::register_block_entity_renderer(r, ...)`
are names over the same registration. Both require the consumer's registrar in
`Hooks::register`, not the later entity-renderer event; `ctx` is an empty marker
because the SDK exposes no Java provider context.
`ModelLoadingPlugin` cannot enqueue or rewrite arbitrary models in this SDK;
its named model-loader hooks only bake JSON that explicitly selects the loader.
`BlockEntityRenderer::render` gets synced NBT, partial tick, the combined pose/draw
context and packed light. No overlay is exposed. Off-screen rendering bypasses
frustum culling only; chunk visibility and cached view distance still apply.
The consumer's `hca_consumer:pig_plinth` demonstrates `GeoBlockEntity` and `GeoBlockRenderer`
with a looping `nod` and a triggerable `spin`. Try `/setblock ~ ~ ~2 hca_consumer:pig_plinth`.
Controllers share baked assets but keep separate state per dimension and position.
Horizontal `facing` rotates the model around the block center. Register `BlockTriggerChannel`
on both sides and keep the returned handle to call `send(host, player, at, "head", "spin")`
on the server, with `at = BlockInstance::new(dimension, pos)`. Client chunk unload clears
the entry; quick replacements without unload may reuse it until clock rewind or idle expiry.
`entity_types::register_tick(r, kind, tick)` attaches the general entity server tick after
common bookkeeping. `EntityDimensions::current` reads live dimensions; `for_pose` queries
a living handle. `hurt_server` submits damage, with no per-type override.

`projectiles::register(kind, behavior)` dispatches server `ProjectileBehavior` callbacks before
impact handling. Set `impact.cancelled` to veto it. `ThrowableItemProjectile::shoot_from_rotation`
spawns supported thrown types with the supplied stack. `AbstractArrow` wraps an existing
projectile. `Block::pop_resource`, `ItemEntity::spawn` and `ExperienceOrb::award` take a server host and level.

`entity_data::SynchedEntityData::define_synched_data(namespace, name, |builder| ...)`
allocates typed keys in declaration order (0–254). Call `define_id(builder, EntityDataSerializers::INT)`
and `builder.define(host, &key, 0)` and return `Ok(key)`. Keep the resulting `(data, key)`
and use `data.get(host, holder, &key)` / `data.set(host, holder, &key, value)`.
Use one unique attachment name per schema, identical defaults on both sides, and stable field
order across saves. Values persist; Horizon batches updates for tracking clients. The callback
observes successful changed writes on the server only. Keep private state in a separate
`entity_nbt::saved::<T>` attachment implementing `AdditionalSaveData`. Its codec receives
only the mod's NBT. `snapshot` and `merge` explicitly access engine entity NBT.
`curios::CuriosApi` and `trinkets::TrinketsApi` use saved player/entity attachments.
Define `data/<ns>/{curios,trinkets}/slots/` and `entities/` JSON. Trinkets slots use
`<group>/<name>.json`. Validators support built-in `tag`, `all` and explicit
`#namespace:item_tag` (HCA extension). Use distinct modifier IDs per slot and index.
Server changes require a top-level transaction; each slot holds one unit, up to
1024 indices per definition. Death follows the slot rule and `keep_inventory`
when `living_drops` fires. No inventory screen is provided.
Death-time removal bypasses slot-change vetoes, but invokes unequip callbacks and
publishes `mod_slot_changed` with source `death`. For the ambiguous Trinkets group
`curios`, use `stack_for`/`replace_for` with `Format::Trinkets`; existing legacy
entries in that group cannot be distinguished from Curios entries and are not migrated.

Consumer: right-click a gold nugget or hold it and run `/hca_curios equip ring`,
then `/hca_curios list ring` and `/hca_curios unequip ring`. The optional item ID
checks the held item; it does not grant items.

`blocks::BlockBehaviour::Properties::of().strength(2., 6.).sound("minecraft:stone")
.light_level(8).no_occlusion().requires_correct_tool().build()` produces SDK `BlockProperties`.
Light is constant; sound copies a vanilla block. Add new properties with
`StateDefinition::add(property, default)` then `apply_to(&mut block)` before content admission.
Integer ranges and directions become ordered enum strings. For registered blocks use
`BlockExt::default_block_state` and `BlockStateExt::set_value` with SDK `BlockMetadata`.

Use `tags::{TagKey, Registries, BuiltInRegistries, IsTag}`:
`TagKey::create(Registries::ITEM, id)` takes an SDK `Identifier`. Call
`stack.is(host, &tag)` or `BuiltInRegistries::ITEM.get_tag(host, &tag)`.
For `BLOCK` use `state.is(host, &tag)`; for `ENTITY_TYPE` use a namespaced entity ID
as `&str` (membership only). Queries resolve against current pack data.
Put `{"replace":false,"values":["minecraft:stick","#minecraft:planks"]}` in
`data/example/tags/item/handles.json` for `example:handles`; `#` includes a tag.
Use `data/<namespace>/tags/block/<path>.json` and `tags/entity_type/<path>.json`
for the other registries. `replace: true` discards lower-priority entries.

`block_entity::BlockEntityType::Builder::of(factory, &["press"])` (also
`FabricBlockEntityTypeBuilder::create`) takes optional `.ticker(server_tick)`,
`.client_ticker(client_tick)` and `.get_update_tag(project)` before `.build(registrar, "press")`.
Server tickers read `load_additional()` and replace NBT with `save_additional(tag)` (marks changed).
NBT is engine-owned, not a Java object with disk callbacks. Only projected fields go to
clients on chunk send or block update; `set_changed` alone does not request a packet.

| Fabric | NeoForge | Horizon hook |
|---|---|---|
| `ServerTickEvents::START_SERVER_TICK` / `END_SERVER_TICK` | `ServerTickEvent::Pre` / `Post` | `server_tick` |
| `ClientTickEvents::START_CLIENT_TICK` / `END_CLIENT_TICK` | `ClientTickEvent::Pre` / `Post` | `client_tick_pre` / `client_tick_post` |
| `ServerPlayConnectionEvents::JOIN` / `DISCONNECT` | `PlayerEvent::PlayerLoggedInEvent` / `PlayerLoggedOutEvent` | `player_logged_in` / `player_logged_out` |

Historical status on `nightly-2026-12-03-7c2220d` (2026-12-05), checked by `tools/game-test.sh` (the test consumer, offscreen,
in a throwaway game home):
- **game-verified**: `END_SERVER_TICK`/`ServerTickEvent::Post`, `END_CLIENT_TICK`/`ClientTickEvent::Post`, `JOIN`/`PlayerLoggedInEvent`
  (equal Fabric and NeoForge counts: 600 server ticks, 612 client ticks, one join);
- **builds**: the `START`/`Pre` and `DISCONNECT`/`PlayerLoggedOutEvent` rows (wired the same way, not asserted yet).
What a call does less than its namesake is listed in the support matrix, `mod/src/pure/support.rs`.

`FabricLoader::get_instance().get_config_dir(host)` and `FMLPaths::CONFIGDIR.get(host)`
return `<instance>/config` in the World phase. The SDK does not expose relocated config paths.

Call `ModInitializer::on_initialize(|| ...)` directly in `register`. Register
`ClientModInitializer::on_initialize_client` or `DedicatedServerModInitializer::on_initialize_server`
there too. These run once before `forge::MOD_BUS` posts common setup, physical-side
setup and load complete. `event.enqueue_work(f)` runs FIFO after each phase's
listeners. All run serially at `client_setup` after initial resources (later
than NeoForge), or dedicated `server_about_to_start`, too late for registration.

### World generation

See [the 26.3 porting guide](../../docs/java-porting.md#world-generation-263) for `worldgen::Feature`,
placed features and NeoForge JSON. Fabric `BiomeModifications::add_feature` accepts IDs and tags
at registration, rather than arbitrary predicates. SDK builds and pure tests do not exercise generation in game.
`StructureTemplateManager` loads transformed `.nbt` snapshots and writes blocks and block-entity data;
template entities and processors are unavailable. Writes are not transactional.
Native `ChunkGenerator` and `BiomeSource` registrations are supported. Cross-level teleport returns
SDK request acceptance; player arrival is deferred and cancellation may still report acceptance.

## Game tests

The offscreen scripts use `tools/lib/harness.sh` and an isolated temporary
home/world. Run on the game-test machine with the pinned SDK installed; these
scripts are not run in CI. `HCA_KEEP=1` preserves the run directory.

| Script | Assertions |
| --- | --- |
| `tools/commands-test.sh` | Ping reply and non-integer command rejection. |
| `tools/config-test.sh` | Integrated and separate LAN client server-config value and file reload. |
| `tools/entity-events-test.sh` | Cow join, death and drops; player jump, fall, death clone and respawn. |
| `tools/gameplay-test.sh` | Custom advancement trigger predicate, gamerule, scheduled block tick and SavedData across an isolated world restart. |
| `tools/content-test.sh` | Giveable creative-tab fixture item (not tab rendering), loot load callback, data map value, fuel, compost and axe stripping. |
| `tools/world-items-test.sh` | Level/player/stack reads, item inventory tick, fluid block and bucket, recipe grant. |

These are new, unverified game scenarios: a green build or shell syntax check
does not mean they passed in-game. See the other `tools/*-test.sh` scripts for
existing lifecycle, interaction, attachment, transfer and rendering coverage.

## Rules

`fabric::ItemGroupEvents::modify_entries_event(tab)` uses the client-side
`build_creative_mode_tab_contents` hook. It can append stacks only: it cannot
inspect, remove or insert relative to existing entries, or choose search-only
visibility. The engine omits empty and duplicate stacks. This adapter is not
yet game-verified. `forge::event::BuildCreativeModeTabContentsEvent` posts on
the NeoForge bus after Fabric callbacks, with the same append-only limitation.

For server-side data maps, register SDK `DataMap::ty()` values through
`forge::event::RegisterDataMapTypesEvent`. Supply
`data/<map namespace>/data_maps/<registry folder>/<map path>.json`; vanilla
registry folders omit `minecraft/`, other registries include their namespace.
Maps reload with server data and are not synchronized to clients. This adapter
has not been game-verified.

`fabric::FuelRegistry::add(item_id, ticks)` applies `minecraft:cooking_fuel`
to the item's defaults via `modify_default_components`. Register before item
defaults load; later registration and tags are not supported. The speed
multiplier is 1. This adapter has not been game-verified.

`fabric::CompostingChanceRegistry::add(item_id, chance)` accepts finite
chances in 0..=1, installs a conditional and binomial layers provider on the
item's default `minecraft:compostable` component, and returns an error for
invalid chances. Register before item defaults load. Tags and late registration
are not supported; first-layer and random behavior remain unverified in game.

`fabric::FlammableBlockRegistry::add(registrar, block_id, ignite, burn)`
attaches an SDK `fire_odds` block Part on all faces. It requires the consumer's
registrar; SDK Part ordering and conflicts apply, as do its clamping and
waterlogged-block rules. Not game-verified.

`fabric::StrippableBlockRegistry::register(registrar, source, destination)`
attaches a block Part for axe stripping and carries the source axis when
present. Other properties are not copied; invalid destination states leave the
existing SDK result unchanged. Part ordering applies; not game-verified.

`fabric::TillableBlockRegistry::register` accepts the consumer's registrar,
source block, fixed destination state and predicate. The predicate runs for
real and simulated hoe uses and must not mutate the world. It is responsible
for conditions such as face and space above; Java till actions and extra drops
are not implemented. Part ordering applies; not game-verified.

`fabric::LootTableEvents::{REPLACE, MODIFY}` and
`forge::event::LootTableLoadEvent` mutate the SDK's table JSON on each server
load or reload. A replacement listener returns true to claim the table; false
discards its changes. Replacement runs before modification, then the NeoForge
bus. Keep the original `random_sequence` when replacing a table. Java source
metadata and registry access are not exposed by these wrappers; these
callbacks are not game-verified.

`fabric::FabricDefaultAttributeRegistry::register` and the NeoForge-named
`EntityAttributeCreationEvent::put` / `EntityAttributeModificationEvent::add`
take the consumer's own `Registrar` in its registration hook. Creation
requires a vanilla template; modifications affect future instances, not live
entities. These are registrar helpers, not posted NeoForge bus events, and
have not been game-verified.

Use `registry::DeferredRegister::create(Registries::BLOCK, "demo")` and
`register_block("lamp", "minecraft:stone")`. Keep the returned `DeferredHolder`
and attach the batch once with `register_on(&forge::MOD_BUS)`. Forward each
owner hook to `registry::blocks`, `items`, `component_types` or `register`.
`id()` and `key()` are available immediately; `get()` panics until submission.
The SDK checks final content admission later. `RegistryObject::of` looks up
the shared holder in the batch before subscription. `fabric::Registry::register`
and `register_reference` take a mutable owner batch and a qualified id.
The original `forge::DeferredRegister::create(namespace)` and `apply_*` remain
available. See [registration phases](../../docs/registry-phases.md).

Biome modifications can be declared through
`fabric::BiomeModifications::register` or `forge::register_biome_modifier`
with the consumer's registrar and an SDK `BiomeModifier`. Alternatively ship
`data/<namespace>/neoforge/biome_modifier/<name>.json`. The SDK applies
additions, removals, then modify operations when world biome data builds;
arbitrary Java selector callbacks and custom modifier implementations are not
provided. This wrapper has not been game-verified.

`recipes::register_crafting` registers an SDK `CraftingRecipeKind` (also
exported as `CustomRecipe`) in the
consumer's own registration hook; `register_type` registers a read-only custom
type and serializer. Data-pack recipes live at
`data/<namespace>/recipe/<name>.json`. Query `recipes_of_type` again after
reload. `recipes::RecipeManager::get_recipe_for` delegates to SDK
`LevelRef::recipe_for` for engine-matchable recipes; custom
non-crafting types must be matched by the consumer. These adapters have not
been game-verified.

`fabric::BiomeModifications::add_spawn` and
`forge::RegisterSpawnPlacementsEvent::register` use the consumer's own
registrar and declarative SDK rules; they do not post a Java event or accept
arbitrary Java callbacks. The former adds spawners to named biomes or tags.
These adapters have not been game-verified.

`entity_types::EntityType::builder().sized(w, h).build(registrar, id)`
declares an SDK general entity. `fabric::FabricEntityTypeBuilder` aliases this
limited builder. Only the SDK's `Misc` category is available; there is no
Java factory, living-mob construction or implicit spawn egg. It has not been
game-verified.

`items::Item` is a Java-shaped trait whose `r#use` and `use_on` delegate to
the SDK's scoped item hooks; inventory ticks, hurt-enemy, use duration and
hover text, client use animation and item-bar decisions are also forwarded. `items::register` attaches the adapter through the
consumer's registrar. `items::ItemPart` and `items::register_part` expose the
SDK directly for its other callbacks; implement `ItemPart` using the SDK's
`horizon_part` macro. Arguments are SDK host and event types.
Inventory ticks cover server-side player inventory stacks only; hurt-enemy
observes landed hits on mobs, not player targets; duration has no user argument.
`items::ItemStackExt` reads effective SDK foil, duration and the default visible
bar; its bar reads do not run client rendering Parts.
`items::Properties` applies stack size and
durability, rarity, fire resistance and food components to an SDK item
declaration; invalid or stackable durable items are refused. Food alone does
not add `minecraft:consumable`; use an appropriate template or component.
`items::ToolMaterial` (`Tier`) and `items::ArmorMaterial` apply durability
and caller-supplied NBT components to an SDK declaration; they do not derive
Java material rules, slot attributes, sounds or repair ingredients. These
interfaces have not been game-verified.

`wood::sign_blocks(&SignPlan::new(standing, wall, wood, hanging))` returns
two SDK `Block` declarations for the consumer's own `blocks` hook. It links
wall placement and selects the sign editor's `wood_type` texture; the caller
still supplies models, textures, tags and loot. It does not register a Java
`WoodType` or `BlockSetType`. This adapter has not been game-verified.
`wood::wood_block(id, WoodBlockKind::Door)` similarly constructs a declaration
from the vanilla oak door template; `Trapdoor`, `Button` and `PressurePlate`
select their corresponding oak templates. The SDK validates declarations at
registration. These helpers do not create per-wood behavior or sound sets;
models, tags, recipes and loot remain the caller's responsibility. Boats and
independent `WoodType` / `BlockSetType` registration require engine support.

`villagers::VillagerProfession::register` takes the SDK's borrowed
`VillagerProfessions` registrar in the **consumer's own**
`register_villager_professions` hook. Its `ProfessionDefinition` includes
workstations, POI keys, work sound and trade sets. Fabric's
`PointOfInterestHelper::register` here constructs a workstation entry for that
definition, not an independent Java POI; `forge::PoiTypes` is only a key alias.
The engine validates the whole candidate registry and records the dispatching
mod as owner, so do not proxy this callback through Core API's own hook.
These adapters are not game-verified.

`resource_key::ResourceKey<T>` names a typed data entry and provides its
conventional `data_path()`. Markers cover painting variants, jukebox songs,
banner patterns, trim materials and patterns, and wolf and cat variants.
A key does not register, load or resolve the entry; loader support and
client resources must be checked separately. Parsing rejects empty and dot
path segments conservatively. The key logic is covered by pure tests, not
game verification.

| Marker | Conventional path under `data/<namespace>/` | Pinned Horizon support |
| --- | --- | --- |
| `PaintingVariant` | `painting_variant/<path>.json` | Inspected loader reads `minecraft` only. |
| `JukeboxSong` | `jukebox_song/<path>.json` | Custom-namespace loading not established. |
| `BannerPattern` | `banner_pattern/<path>.json` | Inspected loader reads `minecraft` only. |
| `TrimMaterial`, `TrimPattern` | `trim_material/<path>.json`, `trim_pattern/<path>.json` | SDK documents mod namespaces and server registry IDs; client assets required. |
| `WolfVariant`, `CatVariant` | `wolf_variant/<path>.json`, `cat_variant/<path>.json` | Custom-namespace loading and selection not established. |

These are Java-style paths, not a promise that the engine loads them.
For armor trim rendering the SDK documents material palettes and equipment
layer textures; item icons also need atlas and item-definition entries.
Client FX: `client_fx::SimpleSoundInstance` builds SDK `SoundPlay` requests;
`SoundManager::play` queues one local play and returns the SDK `SoundRef`.
The SDK handle supplies state, stop, fade, pitch and position control; queued
playback and fades apply on the audio update. `Music` / `MusicLayer` are SDK
types, selected through the consumer's `music` / `music_layers` hooks rather
than a general `MusicManager`. Tickable following sounds require the consumer
to update `TickableSoundInstance` from a client tick and stop it on entity removal.
Its one-tick fade to zero stops the sound, unlike a general volume setter;
the caller must supply the current position and volume and handle failed updates.
`linear_volume` is only curve arithmetic, not an audio scheduler.

`fabric::ParticleFactoryRegistry::register` forwards an SDK
`ParticleProvider` to the registrar in the **consumer's own**
`register_particle_providers` hook. The SDK provider ticks shared provider code
over `ModParticle`: age/previous position are set first; motion and frame are
the provider's responsibility, with four per-particle state values and no
world/host access in the tick. Sprite frames and spawn values come from
`assets/<namespace>/particles/<path>.json`; referenced textures belong under
`assets/<namespace>/textures/particle/`. Register the particle key through the
SDK registrar and submit `ParticleOptions` with `client_fx::add_particle`.
Submission is local and does not guarantee visibility. `sprite_for_age` is
pure frame-index arithmetic, not a live sprite atlas.

`client_fx::set_overlay_message` uses `ClientHost::show_action_bar`, replacing
the local action bar for its normal 60 ticks. Existing Fabric client tick events
run also while paused and on the title screen. Full custom toasts, local title
writes and Java particle class/render-type parity are not implied. These
client FX adapters have not been game-verified; see `docs/api-gaps.md`.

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

`fabric::ServerLivingEntityEvents::{ALLOW_DEATH, AFTER_DEATH}` and
`forge::event::entity::living::LivingDeathEvent` use `living_death` and
`living_death_post`. Fabric vetoes run first. The SDK excludes the dragon;
post-death reports only damage type and attacker, and cancelling does not heal.
These adapters are not yet game-verified.
`forge::event::entity::living::LivingDropsEvent` exposes the SDK's editable
collected drop list and cancellation before spawn, not experience drops.
`ServerPlayerEvents::AFTER_RESPAWN` and `PlayerEvent::PlayerRespawnEvent` use
`player_respawned`: death respawns only, with UUID and name, no old player.
End-exit replacements are not reported. Not yet game-verified.
`ServerPlayerEvents::COPY_FROM` and `PlayerEvent::Clone` use `player_clone` for
death and End-exit replacements; the old player is a hook-scoped snapshot and
the replacement is a UUID. Fabric callbacks run first. Not game-verified.
`ServerEntityEvents::{ENTITY_LOAD,ENTITY_UNLOAD}` and NeoForge
`EntityJoinLevelEvent` / `EntityLeaveLevelEvent` use the SDK entity join/leave
hooks. They are server-only; unsimulated displays, markers and interactions are
omitted. Some notifications are deferred to tick phases or transaction commit.
The load callback follows this library's join bus but can precede a veto from
another SDK mod; it does not prove the join ultimately succeeded. Not game-verified.
`ServerWorldEvents::{LOAD,UNLOAD}` and `LevelEvent::{Load,Unload}` expose the
SDK's server level lifecycle with a dimension key. Client level lifecycle is
not covered. Not game-verified.
`PlayerTickEvent::{Pre,Post}` and `LevelTickEvent::{Pre,Post}` carry a
side-specific host and the SDK player or level handle; they run on both sides.
They are not game-verified.
`LivingEvent::LivingJumpEvent`, `LivingFallEvent`, and `LivingHealEvent` run
inside the entity tick with a loop context rather than a writable world host.
Fall and heal support cancellation and amount changes. Not game-verified.
`CriticalHitEvent` exposes the critical decision and multiplier for server
melee damage to living target kinds, but not the target handle.
`CanPlayerSleepEvent` can inspect or replace the first sleep problem. Both
adapters are not game-verified.
`MobEffectEvent::{Added,Remove,Expired}` use the corresponding server hooks;
Added only covers content-mod effects and Expired has a read-only host.
Not game-verified.
`MobEffectEvent::Applicable` can override the server's effect-applicability
decision. Not game-verified.
`PlayerXpEvent::{XpChange,LevelChange}` use server XP hooks; their amount or
level delta can be changed or cancelled. The SDK identifies players by UUID and
name. Not game-verified.
`ExplosionEvent::{Start,Detonate}` use server explosion hooks: Start cancels
the explosion; Detonate edits candidate block and entity lists before effects.
List order is not global entity-damage order. Not game-verified.
`BlockEvent::{EntityPlaceEvent,FarmlandTrampleEvent}` are server-side
cancellable SDK hooks. Trampling runs with a loop context, not a writable world
host. Not game-verified.
`EntitySleepEvents::{ALLOW_SLEEPING,STOP_SLEEPING}` cover server players only.
The sleep check follows vanilla's checks and wake is notified before clearing
the sleeping state. `ALLOW_SLEEPING` returns `None` to pass or `Some(bool)` to
allow or deny; denial uses the SDK's `other_problem`. Not game-verified.
`ProjectileImpactEvent` uses the SDK's opt-in impact gate and server hook.
Water is not an impact; bobbers and rockets have family-specific cancellation
effects. Not game-verified.

### World facade

`world::Level::new(side, level_ref)` borrows a callback host; use `Level::server(host, level_ref)`
on the server. `set_block` accepts `UPDATE_ALL` or combined masks and rejects unsupported bits.
`play_sound` only accepts `None` for the excluded player. Server `send_particles` returns success,
not a recipient count; `get_entities` only sees the SDK's entity walk. Use `spawn_mob` for mobs.

The environment reads are server-only and answer `None`/`false` on a client: `biome_at` names the
biome of a position without loading chunks, `is_raining` reports the level's rain, `can_see_sky`
reports full sky light, and `has_water_ticket` reports a watered-area ticket.
`add_water_ticket` marks a half-open box as watered for the calling mod; the ticket is not saved
and is dropped when the mod is disabled or the level unloads, and `remove_water_ticket` drops it
earlier. See `examples/consumer/src/level_reads_demo.rs`.

`play_level_event` plays a level event (1000 sounds, 2000 particles, 2001 break effects) for the
players near the position, and `play_level_event_except` leaves one player out. The return value
means the event was accepted, not that a player received it. See
`examples/consumer/src/level_event_demo.rs`.

`spawn_mob_unfinalized` adds a mob without `finalize_spawn`: no finalization equipment, variants,
riders or attribute modifiers. See `examples/consumer/src/spawn_unfinalized_demo.rs`.

`spawn_item_with_motion` spawns one item entity with the motion it is given, while `drop_item_stack`
spills a stack the way Java's containers do: a random spot inside the block, pieces of 10 to 30
items and triangular motion, all drawn from the level random. `world::drop_stack_pieces` computes
the same pieces without a level. The caller's stack is copied, so a refused piece leaves the
already spawned ones behind. See `examples/consumer/src/drop_stack_demo.rs`.

`world::Player` (`ServerPlayer`) and `LivingEntity` borrow server hosts. Inventory and hand reads
are snapshots; `add_item` drops overflow, `drop` returns refused stacks, XP points are unsigned.
Import `world::ItemStackExt` for `is`, `get_count`, `copy`, `is_empty` and typed `has` (successful
decode). SDK `shrink` consumes the stack and returns `None` when exhausted. `ItemStack::hurt_and_break`
targets live equipment only. See `examples/consumer/src/world_demo.rs`.

`LivingEntity::set_max_air_supply` overrides a mob's species maximum air on the server, clamps its
current air and is saved in the non-vanilla NBT key `MaxAirSupply`; players and guests return
`false`, and the client bubble bar still uses the species default. See
`examples/consumer/src/max_air_demo.rs`.

### Sound events

`sound::SoundEvent::create_variable_range_event("demo:bell")` creates an identifier
descriptor, **not** a registry entry. `sound::play` broadcasts using SDK
`LevelRef::play_sound`: the return value means queued, not heard.
Package `assets/demo/sounds.json` with an event `bell`, for example
`{"bell":{"sounds":["demo:bell"]}}`, and its audio at
`assets/demo/sounds/bell.ogg`. Clients must have the resources. Sound
registration via Java `Registry`/`DeferredRegister` is not implemented.
Build-only, not game-verified.

### Simple particles

Request a key in the consumer's `Hooks::register` with
`Registrar::particle_key("demo:spark")`, retain it, then use
`fabric::FabricParticleTypes::simple(key)` for SDK `ParticleOptions`.
This is not server registry insertion: the requested type must resolve to a
vanilla or resource-backed custom provider. Custom sprites live in
`assets/demo/particles/spark.json`; the SDK also exposes
`register_particle_providers` for client-side custom behaviour. This library
does not wrap the provider event. Build-only, not game-verified.

### Custom mob effects

Define category and RGB colour in
`data/<namespace>/horizon/mob_effect/<name>.json` (for example
`{"category":"harmful","color":16711680}`); request its SDK `EffectKey`
with `Registrar::effect_key` and match that key in callbacks registered once
with `mob_effect::{SHOULD_APPLY_EFFECT_TICK_THIS_TICK,APPLY_EFFECT_TICK,ON_EFFECT_STARTED}`.
The tick callback has a read-only host and queues `EffectTickChange`; it cannot
directly mutate the ticking mob. The start hook uses SDK `mob_effect_added`
(including repeated additions); its entity ID can be absent for a player.
Effect attribute modifiers are not supported by the declaration. These are
server-side content-effect hooks, not Java subclass instances. Build-only.

### Potions, brewing, enchantments and food

The pinned SDK has brewing start/complete and pre-brew hooks but no established
brewing-recipe insertion or potion registry adapter: `BUILD` / `add_mix` cannot
be implemented by replacing an already running brew. See `docs/api-gaps.md`.

Enchantments use `data/<namespace>/enchantment/<name>.json`. Register
`content_effects::ENCHANT_EFFECT` for custom namespaced `post_attack` effect
kinds. The SDK only dispatches attacker-to-victim player-weapon hits on mobs,
not player victims or nested `minecraft:all_of`. This is runtime dispatch,
not registration of an `EnchantmentEffectComponents` type or codec.

Food is represented by item `minecraft:food` and `minecraft:consumable`
components rather than `FoodProperties.Builder`. Register
`content_effects::CONSUME_EFFECT` to handle custom namespaced
`on_consume_effects` payloads for the acting player. The SDK also offers
`LivingRef::apply_consume_effect` to apply one loaded effect without eating.
Neither callback is game-verified.

`items::ItemStackExt::food_properties` reads the **effective** food of a
stack: the stack's own component patch first, otherwise the item's default
from the world's registry. A stack that removes the component
(`!minecraft:food`) and an item without food both give `None`. The engine's
component keeps an **absolute** saturation, not Java 1.21.1's
`saturation_modifier`; `items::FoodInfo::saturation_modifier` derives it as
`saturation / (nutrition * 2)`. `FoodInfo::portions` and
`FoodInfo::nutrition_for` count whole items: one item is one portion. The
values come from the world's registry, so they differ between worlds and data
packs. Cure effects, consume effects and the old Java "eat the whole stack"
weight are outside this contract. See
`examples/consumer/src/food_demo.rs`.

### Mob AI

`mob_ai` re-exports the SDK `Goal`, `GoalFlags`, `GoalContext` and
`GoalRegistrar`: implement `EntityPart::register_goals` in the **consumer**,
then call `add_goal` or `add_target_goal`. The engine constructs one goal per
mob and schedules it beside vanilla goals. `VanillaGoals` builds supported
`GoalSpec`s for `MobRef::add_goal` / `add_target_goal`; these are live-mob
operations, not construction-time `GoalRegistrar` entries.

`pure::goal::GoalSelector` is a separately testable model, **not connected**
to the engine. Goal contexts provide the ticking mob and a read-only world
snapshot; other entities may lack equipment/effects. Build-only.

`mob_ai::PathfinderMob` wraps an existing SDK `MobRef` with navigation, move,
look, jump and target methods. Refusals are preserved (`is_done` returns
`None` for an unavailable handle); normal AI can replace a path or movement
wish on its next tick.

`mob_ai::Navigation` adds `position`, `distance_to` and `arrived_at`: arrival is
a coordinate check, not a path check, because `is_done` only says that no path
is left. `mob_ai::MoveTask` repeats the request until the mob reaches the
target: it asks for a path at most once in twenty `update` calls, gives up
after three rejected requests, and stops asking once the coordinates are
reached. A started path is no promise that the mob walks there: its own goals
or another mod may replace it. See `examples/consumer/src/navigation_demo.rs`. Inside a goal use `GoalContext` operations instead of
trying to access a mob temporarily held out for ticking.
`TamableAnimal::tame` and the sit order persist in a library attachment;
`get_owner_uuid` falls back to the SDK's vanilla owner. This does not change
vanilla ownership, the sitting pose or collar rendering, nor does it run
advancements, attribute changes or taming particles. `set_tamed` separately
sets only the SDK tame bit; `tame` also sets this bit where the SDK supports it.
`FollowOwnerGoal` and `SitWhenOrderedToGoal` can be registered as custom goals.
Sitting stops navigation but does not change the pose. Following uses the goal
context's navigation; distant teleports are deferred to the level tick's end, use the
SDK's collision-checked random teleport and are not vanilla's exact search.

`FabricBrewingRecipeRegistryBuilder::BUILD` and
`forge::event::RegisterBrewingRecipesEvent` add fixed potion mixes through the
server data-pack overlay on load and reload. The engine orders recipes by ID,
lets world packs override them and replaces input stack components. Dynamic
brewing predicates/outputs and registration of new potion IDs are not exposed.
`mob_effect::MobEffect::register` binds a definition to an effect key; transient
scaled attribute modifiers are reconciled after effect changes and entity loads
at level tick end. A cancelled removal keeps the modifier. This is deferred,
and depends on the SDK reporting the change and exposing a live effect list.

### Render primitives

Bedrock model drawing and both Geo renderers use `DrawPoseStack` over the same
`PoseStack` as vertex transforms. Bone animation remains local to `ModelPart`.

`render_primitives::{PoseStack, Axis, Quaternionf, Matrix4f}` provide game-free
post-multiplied transform math. Normal matrices are inverse-transpose and
`None` for singular transforms. The pure stack does not change SDK draws.
`DrawPoseStack::new(draw)` mirrors operations to the SDK; `last()` is relative
to the unknown initial SDK pose. Use `draw()` for rendering only, never for
external transform changes. Unclosed pushes are popped on drop; changes at the
root remain on the SDK context. Quaternion rotations are normalized, and
non-finite or zero quaternions are rejected without changing either stack.
`LevelRenderer::render_line_box` submits twelve untextured world-space lines;
`ItemRenderer::render_static` and `BlockRenderDispatcher::render_single_block`
delegate to the SDK item and block helpers using its current pose. They do not
provide Java's general vertex buffers or all render-state semantics.
`LightTexture` uses Java bit placement; SDK draw light uses a different layout,
so do not pass the Java packed value directly to `draw.set_light`.
Pure math is tested; the draw adapters are build-only.
`MultiBufferSource` / `VertexConsumer` capture Java-shaped vertex attributes.
`submit_lines` supports only untextured line pairs with matching endpoint
colours; it refuses UV, normal, light, overlay, gradients and non-line
`RenderType`s rather than silently dropping them. Positions are transformed by
the supplied pure pose; submission uses world coordinates.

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

`UseBlockCallback::EVENT` and `UseItemCallback::EVENT` return `InteractionResult`;
`Pass` continues the callback list. NeoForge `RightClickBlock` and `RightClickItem`
then receive cancellation and result. `AttackEntityCallback` maps non-pass to server
cancellation. `EntityInteractSpecific` can only claim the server click.

Register `interaction::RIGHT_CLICK_ITEM`, `RIGHT_CLICK_BLOCK` or `ATTACK_ENTITY` from the consumer's registration hook. The first listener to return `mod_api::Flow::Cancel` (or set `event.cancelled`) stops this callback list. Item and block use run on client and server; restrict authoritative side effects to the server. For block use, set `*event.cancellation_result = mod_api::InteractionResult::Fail` before cancelling to prevent fall-through. Attack is server-only. The example consumer protects armor stands.

Client renderer registration callbacks are available as `fabric::EntityRendererRegistry::EVENT`,
`fabric::EntityModelLayerRegistry::EVENT`, and
`fabric::LivingEntityFeatureRendererRegistrationCallback::EVENT`. Register listeners during mod
registration; their arguments are the Horizon registration context and SDK event. Entity layers
are re-registered on every resource reload, after renderers resolve; they run after the vanilla
layers and receive posed parts only when available, not a Java renderer object. Only SDK-supported
living targets accept layers, and registered entity renderers only replace supported entity families.
Model layer IDs must be mod-namespaced and unique. The direct methods
`EntityRendererRegistry::register(id, factory)` and
`EntityModelLayerRegistry::register_model_layer(id, provider)` queue providers for the startup
hook; renderer factories take no Java context. NeoForge-shaped
`forge::event::client::EntityRenderersEvent::{RegisterRenderers, RegisterLayerDefinitions, AddLayers}`
are posted on `forge::ModBus::EVENT_BUS` after the Fabric callbacks. The bus is library-wide,
not one bus per mod; see `SUPPORT` for further limitations.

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

### GeckoLib controllers

Implement `geckolib::GeoEntity` and give each type an `AnimatableInstanceCache`. In `register_controllers`:

```rust
use horizon_core_api::geckolib::{AnimationController, DefaultAnimations as D};
manager.add(AnimationController::new("body", 4, |state| {
    state.set_and_continue(if state.is_moving() { D::WALK } else { D::IDLE })
}).triggerable_anim("hit", D::ATTACK_SWING));
```

`GeoEntityRenderer::new` bakes once. Call `submit` from the SDK renderer as in `examples/consumer/src/pig.rs`.
Controllers add their poses in registration order. A new selection blends to its first pose over the specified
ticks before playback. Sound, particle and custom instruction handlers receive `(entity_id, &KeyframeEvent)`
on render updates; enqueue effects rather than re-entering the locked manager. The SDK `play`/`apply` path
for native clips does not use these Bedrock features.

Call `entity.trigger_anim(id, "body", "hit")` locally, or register `TriggerChannel::register_entity` on both
sides with a mod-specific payload ID and the same client-side cache used for rendering. Retain the channel
and call `channel.send(host, player, id, "body", "hit")` per recipient. Playback starts on the next render.
Cache entries expire after 30 seconds of inactivity on subsequent accesses or on age rollback over one tick.
Use `remove(id)` on despawn and `clear()` on world changes when available; IDs alone cannot detect every reuse.
The renderer is limited to SDK-supported entity types (native-owned types: Horizon #21564).

### Opening content menus

Declare `data/demo/horizon/menu/machine.json` with e.g. `{"slots":3}`. Use
`menu::open_block_menu(host, player, pos, |buf| buf.push(tier))` for an existing
block provider. Its mod menu receives up to 32 KiB via the first answering
`menu_extra_data` hook. Read with `fabric::ExtendedScreenHandlerType::create("demo:machine",
|bytes| bytes.first().copied()).opening_data(host)` (Forge: `IMenuTypeExtension`).
For a standalone window, `menu::open_menu` takes a `SimpleMenuProvider` and writer.
Its `pos` is a client hint only; slots are initially empty, not bound to a block.

`menu::AbstractContainerMenu` is a local slot model. `add_slot` does not resize the
JSON declaration. `menu::quick_move_stack(host, menu, machine_slots, index)` applies
one chest-style transfer to a live `MenuRef` transactionally. `menu::CLICKED` is for
standalone clicks the game did not move; filter by window and menu type before handling
mode 1. `menu::CLOSED` observes close. Block menus retain the engine's own routing
and validity. `menu::register_block_reach(r, "demo:machine", 8.0)` applies
`menu::still_valid` on each server tick and before clicks. It measures from the
eye to the block center and never overrides an engine refusal.
Initialize `ContainerData::publish` on block-entity creation/load, then `DataSlot(i).write`
for changes. Horizon broadcasts up to 256 transient integers to viewers.

Use `forge::MenuScreens::register` or `fabric::HandledScreens::register` in
registration for a standalone menu's layout (see `examples/consumer`).
Use `register_block` with the machine's block entity type for a block-owned layout.
The machine factory also runs on the server to determine slot visibility.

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

### Scheduled ticks

Import `ticks::ScheduledTicks` on a level with a tick queue and call
`level.schedule_tick(pos, block, delay)`. Attach `ticks::Block(callback)` as
the block's SDK part. Horizon checks that the scheduled block still matches
before calling `tick_block`. `Flow::Cancel` replaces the normal tick.
`ServerTickEvents::START_SERVER_TICK` runs at `ServerTickStart`, before
NeoForge `ServerTickEvent::Pre`; it is independent of the block queue.

### Data-driven damage

Define `example:frost` in `data/example/damage_type/frost.json`:
`{"message_id":"frost","scaling":"never","exhaustion":0.1}`.
Add it to a tag in `data/example/tags/damage_type/cold.json` with
`{"replace":false,"values":["example:frost"]}`. Import `damage::LevelDamage`;
`level.damage_sources().source("example:frost", Some(attacker)).hurt(host, target, 2.0)`
uses the target's registry. `LivingDamageEvent::Pre` follows armor and magic;
`Post` observes the result. Earlier, `ServerLivingEntityEvents::ALLOW_DAMAGE`
can veto a hit before `LivingIncomingDamageEvent`. Runtime damage tag lookup is unavailable.

### Advancements and statistics

`progress::Stats::register(r, "steps")` declares a custom stat. Use
`Stats::award_custom(host, player, "example:steps", 1)` or SDK `player.award_stat`.
`progress::CriteriaTriggers::register(id)` binds a trigger handle without a
separate SDK registry. `trigger(host, player, predicate)` tests loaded mod
criteria; success means reached. `PlayerProgress::get_advancements` returns
the player's JSON snapshot. Direct award by advancement/criterion is unavailable.

### Game rules

In `register`, use `r.game_rule_category("machines")?` and
`GameRules::register(r, "enabled", Category("example:machines"), BooleanValue::create(true))?`
for mod `example`. Fabric uses `GameRuleRegistry` and `GameRuleFactory::create_boolean_rule`.
Import `LevelRules` for `level.get_game_rules(host).get_boolean(key)` or `get_int(key)`.
The SDK returns `None` if the level or key cannot be resolved.

### Persistent attachments

`cca::ComponentRegistry::get_or_create::<T>("mod:key")` is server-only.
Use `get_or_create_synced` for `AutoSyncedComponent` to send full NBT to
tracking clients. In `register`, call `EntityComponentInitializer::register_entity_component_factories`
with `|r| r.register_for_players(&key, T::default, policy)`. `key.get((host, uuid))`
returns a snapshot; commit with `set`, resend with `sync`. Factories take no player.
`INVENTORY` falls back to `LOSSLESS_ONLY` even with keepInventory; `NEVER_COPY`
also removes the component on a lossless `player_clone`.

### SavedData and PersistentState

Import `forge::LevelData` and use `host.get_data_storage().compute_if_absent(Factory(new, load), "mod:name")?`
on the current server level. Implement `SavedData::save` on the value. Edit
`entry.value` then call `entry.set_dirty()?` to publish a snapshot immediately.
Fabric aliases: `PersistentState`, `PersistentStateManager::get_or_create`.


`attachments::saved` constructs a persistent typed attachment; `Audience::ServerOnly` keeps private player data server-side.

Status (2026-12-13): game-verified with `tools/attach-test.sh` (player login count survives a world restart).

### Mod configuration

Use `config::ModConfigSpec` (`ForgeConfigSpec` is an alias) and retain the typed handles:

```rust
use horizon_core_api::config::*;
use std::sync::LazyLock;

static OPTIONS: LazyLock<(ModConfig, ConfigValue<i32>)> = LazyLock::new(|| {
    let mut b = ModConfigSpec::builder();
    let count = b.push("display").comment("Visible rows").translation("demo.rows")
        .define_in_range("rows", 5, 1, 20);
    b.pop();
    (ModConfig { mod_id: "demo", kind: ConfigType::CLIENT, spec: b.build() }, count)
});
// In the owning mod's Hooks::register_configs(&self, _, event): OPTIONS.0.register(event);
// Later: OPTIONS.1.get()
```

Horizon checks ownership, so call `register` on every collection from the consumer's hook.
Horizon creates missing `config/<modid>-{client,common,server,startup}.toml` files.
SERVER prefers an existing `<world>/serverconfig/<modid>-server.toml` before world startup.
STARTUP loads with COMMON and ignores reloads. SERVER values are public to peers:
the optional play channel sends a snapshot at `player_logged_in` and on successful
file reload (up to 256 KiB TOML per mod, subject to SDK limits). A remote client
validates it against its SERVER schema and uses it read-only until `client_player_logging_out`.
Local exports never include remote values. Integrated play shares the server's handles.
Listen for `ModConfigEvent::{Loading,Reloading,Unloading}` on `NeoForge::EVENT_BUS`;
filter by `args.config.mod_id` and kind. Invalid values revert to defaults in memory;
syntax errors retain the last snapshot without posting. `save_global(host.config_files())`
explicitly rewrites the owner's global file with schema comments, dropping unknown keys.

#### Fabric AutoConfig and MidnightConfig

```rust
use horizon_core_api::fabric::config::*;
struct Options { rows: ConfigValue<i32> }
impl ConfigData for Options {
    const MOD_ID: &'static str = "demo";
    fn define(b: &mut Builder) -> Self {
        Self { rows: b.define_in_range("rows", 5, 1, 20) }
    }
}
// In the owner's register_configs:
// AutoConfig::register::<Options>(Toml).register(event);
// In an owner hook:
// let holder = AutoConfig::get_config_holder::<Options>();
// holder.get_config().rows.set(8);
// holder.save(host.config_files())?;
```

Choose `Toml` or `Json` for `config/demo.toml` or `config/demo.json`. For static
fields, keep `MidnightConfig::init("demo", |b| { let _ = SHOW.set(b.define("show", true)); })`
in a `LazyLock`, with `SHOW: OnceLock<ConfigValue<bool>>`. Call `.register(event)`
on that file each collection. Both adapters use COMMON load/reload and require the
owner's file service for explicit saves. MidnightConfig uses JSON. Use one schema per file.

### Typed networking

`network::register` declares typed payload handlers during registration; retain their tokens to send or reply.

`fabric::{ServerPlayNetworking,ClientPlayNetworking}::send` and
`forge::PacketDistributor` send through those same SDK tokens. `forge` also
re-exports the SDK's `RegisterPayloadHandlersEvent` and `IPayloadContext`.
Registration happens during `Hooks::register`; the SDK context supplies the
connection-derived player, `enqueue_work` and `reply`.
Create `fabric::PayloadTypeRegistry::default()`, retain endpoints returned by
`play_c2s()/play_s2c().register(ty, codec)` for `send_frame`, then call
`register_global_receiver(&mut registry, ty, handler)` and `registry.install(r, version)`.
Missing, duplicate and late receivers return errors. Direct SDK registration
uses `register_typed_receiver` (formerly `register_global_receiver`).

`network::{FriendlyByteBuf,ByteBufCodecs,StreamCodec}` are game-free packet
primitives. Use `network::receiver(codec, handler)` and `codec.encode_frame(&value)`
with typed `Vec<u8>` SDK tokens (4096 bytes maximum, exact consumption).
Only the envelope is fingerprinted: bump the protocol version on layout changes.
UTF uses Java UTF-16 code-unit limits. `Composite`
supports tuples of one to six field codecs. See `docs/api-gaps.md`.
`write_nbt/read_nbt` use SDK network tags. `COMPOUND_TAG` and
`TRUSTED_COMPOUND_TAG` require compound roots and cap bytes and decode heap
at 2 and 8 MiB respectively. Import `network::ItemStackCodecs` for
`ItemStack::{STREAM_CODEC,OPTIONAL_STREAM_CODEC}`. Like `write_item/read_item`
these take a host, resolve names via NBT and omit provenance; empty is End.
This is not the vanilla numeric stack wire layout.

`forge::NetworkRegistry::new_simple_channel` accepts local version checks;
SDK negotiation requires an exact match. Register unique message types and
VarInt IDs before `install(r)` (see `examples/consumer/src/network_demo.rs`).
Handlers run on the main thread for both directions; check context before acting.
Retain the channel for `send(host, PacketDistributor::PLAYER.with(player), &msg)`
and `send_to_server(host, &msg)`. The ID counts toward the 4096-byte limit.
These adapters are build-only; the existing
SDK typed ping/pong remains the only game-verified networking fixture.
`network::{CustomPacketPayload,PayloadType}` provide typed channel identifiers;
they do not themselves register, negotiate or send a payload.

Status (2026-12-13): game-verified with `tools/net-test.sh` (client ping 41 and server pong 42).

### Server tasks and data-pack events

`server::MinecraftServer(host)` exposes players, loaded levels and the observed
tick count. `server::execute` queues work for the next tick start until stopping.
`ServerAboutToStartEvent` runs before levels exist. `SYNC_DATA_PACK_CONTENTS`
and `OnDatapackSyncEvent` run per recipient at join or reload. `END_DATA_PACK_RELOAD`
reports successful applies on the next tick only; failed prepares never apply.

### Server and client resource reload

Register `IdentifiableResourceReloadListener` via `ResourceManagerHelper::get(SERVER_DATA)`
or `CLIENT_RESOURCES`. During prepare, `ResourceManager` lists and reads converted IDs
in the selected directory. Use `published` for a full resource ID outside reload.
`SimpleJsonResourceReloadListener` skips malformed files unless `.strict()` is set.
`SyncedJson::register` opts a public directory into per-player play snapshots at
`datapack_sync` (256 KiB maximum, optional channel, cleared at disconnect). Use
its `listener()` for server registration. Validate remote data before using it.

See `examples/consumer/src/rewards_demo.rs` for `RecordCodecBuilder` validation
of `data/<namespace>/hca_rewards/*.json` with per-resource diagnostics.

Register a listener through `resources::SERVER_RELOAD_LISTENERS` to prepare and publish data-pack resources on server reload.

Status (2026-12-13): game-verified with `tools/reload-test.sh` (packaged greeting loaded on join and read again on `/reload`).

### Local containers and world storage

`forge::ItemStackHandler` / `SimpleContainer` and `fabric::SimpleInventory`
share fixed-size slots. Wrap a local inventory with `fabric::LocalInventoryStorage::of`
for amount-based operations. Local simulation makes no writes. Use
`transfer::item_stack(host, &stack)` to preserve item identity, components and
stack limits. `serialize_nbt` and `deserialize_nbt` on an `ItemResource` inventory
use `Size` and sparse `Items`; the receiving layout must match. Local containers
are not part of Horizon's transaction journal. For live SDK capabilities use
`transfer::HandlerStorage` or `transfer::move_exact`.

### World fluids

In the owning mod's `register` hook, use `let mut oil = fluids::FlowingFluid::new("demo", "oil");`
then `oil.drop_off = 2; oil.register(r)?;` (use your own manifest namespace).
Horizon creates the liquid block, source, flowing form and, unless `bucket = false`,
the filled bucket. `fabric::FluidRenderHandlerRegistry::register(&oil, handler)`
supplies still, flowing and overlay sprites on client resource loads. Set world
tint in `data/demo/horizon/fluid/oil.json`. `fluid_type.0.can_swim` controls player
swimming. Other properties and handler tint are metadata; `can_be_replaced_with`
is a local predicate, not an override of world spread.

`forge::FluidTank` holds one component-aware `FluidVariant` in mB. Use
`IFluidHandler::fill(&mut tank, &stack, true)` to simulate and `false` to commit.
`fluids::HandlerTank` exposes the same interface over a journalled SDK capability.
`fabric::SingleFluidStorage` keeps exact droplets (81,000 per bucket, 81 per mB).
`fluids::to_millibuckets` rounds down and rejects overflow. Keep the remainder
when bridging units. Local storage supports simulation, not SDK rollback.

Horizon handles source pickup and placement with its generated bucket. For a
capability-backed container use `fluids::try_pickup_world_fluid` or `try_place_fluid`;
both operate on one whole bucket transactionally. `fluids::can_be_replaced_with`
queries the world's actual replacement decision. For explicit contact checks use
`forge::FluidInteractionRegistry::add_interaction("demo:oil", "minecraft:lava", "demo:tar")`
on a registry instance, then call `try_interact` from a server callback. It checks
two adjacent standalone liquid blocks and replaces the first. No automatic spread hook.

### Transactional transfers

`transfer` operates on handlers supplied by the caller. The pinned SDK has no
`RegisterCapabilitiesEvent` equivalent for publishing item, fluid or energy
providers on block entities, entities or items. See [required fork hooks](../../docs/api-gaps.md#capability-providers-needed-from-the-fork).
`fabric::ItemStorage::SIDED.find(host, level, pos, side)` resolves SDK `ITEMS`.
`InventoryStorage::of(host, (level, pos), side)` accepts block containers only.
Use `ItemVariant::of(&stack)` and `StorageUtil::r#move(&from, &to, filter, max, &mut tx)?`
with `Transaction::open_outer(host)`. Call `tx.commit()` on success; dropping
rolls back. Inside an existing SDK transaction the journal nests.

With `forge::{Capabilities, LevelCapabilities, IItemHandler}`, use
`level.get_capability(host, &Capabilities::ItemHandler::BLOCK, pos, side)`.
The same lookup accepts `FluidHandler::BLOCK` and `EnergyStorage::BLOCK`.
`insert_item` returns the remainder (`None` if fully inserted); `extract_item`
returns the extracted stack. `ItemHandlerHelper::insert_item_stacked` tries
compatible slots first. Simulation aborts the entire journal.

`forge::IEnergyStorage` adds simulated receive/extract to SDK energy handlers.
Wrap an energy capability in `fabric::EnergyStorage(cap)` for transactional
`insert`, `extract` and `EnergyStorageUtil::r#move`. Units are SDK `u32`.
For a block's local state use `forge::EnergyStorage::new(capacity, max_receive, max_extract)`
and save `serialize_nbt()` in its NBT. `deserialize_nbt` clamps to capacity.
Local buffers are separate from SDK journalled handlers.

Consumer fixture: put a diamond block at `174 150 164` in the Overworld
with chests directly above and below. `item_relay.rs` moves one item down
every 20 game ticks while the marker is present.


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
| `geckolib` | Pure tests cover controllers, events, trigger routing and pig poses. The migrated `tools/geckolib-test.sh` fixture and network triggering need in-game verification. |
| `client` | game-verified: diamond tooltip and registered GUI-layer drawing via `tools/client-test.sh`; render-post remains builds only, with no game scenario. |
| `curios` | attachment-backed slots and callbacks; inventory UI needs fork support, and no in-game scenario has been verified yet. |
| `pure` | game-free core: covered by `pure-tests`; its individual game integrations are scoped in the rows above. |

`ServerEntityEvents::EQUIPMENT_CHANGE` and `forge::event::entity::living::LivingEquipmentChangeEvent`
observe per-slot changes for mobs, armor stands and connected players, excluding
the integrated host and player body/saddle. `CanContinueSleepingEvent` in the same
module checks sleeping server players, villagers and wandering traders each tick:
leave `may_continue` as `None` for vanilla, or set `Some(true)` / `Some(false)`.

### Interaction phase limitations

The command and message adapters are partial: SDK command registrations use flat usages,
integer limits are checked only at execution. `entity()`/`player()` expose resolved
runtime IDs and UUIDs via `get_entity_id`/`get_player_uuid` (decimal strings via
the original getters); `entities()`/`players()` preserve selector order. For suggestions
register `r.register_command_argument("mode", commands::ChoiceArgument::new(["low", "high"]))`
in the owning mod, then use `argument("mode", custom("demo:mode"))` and `get_string`.
Dynamic providers implement `CommandArgumentType::suggest`.
Chat callbacks see SDK pre-delivery phases, not a confirmed
post-delivery notification; client send callbacks do not cover command sends.
Client receive GAME callbacks cover server system/overlay messages before display;
disguised messages are routed as CHAT.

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

### Reload resource indexes

`resources::ResourceIndexHandle` builds a listener for a single directory and
extension. Register it with `ResourceManagerHelper::get(SERVER_DATA)` (or
`CLIENT_RESOURCES`). `current()` returns `None` before the first successful
reload, then a cloned snapshot of the IDs selected by the engine's pack stack,
with overrides applied. Preparation only lists IDs, not file contents. Apply
replaces the snapshot; if reload preparation fails, the previous snapshot stays
in place. This is not a live filesystem listing or a history of pack layers.
Use `resource_id` to reconstruct a full ID for `Host::resource`, choosing the
same pack type as the listener. A separate handle is needed for each converter.
See `examples/consumer/src/resource_index_demo.rs`.

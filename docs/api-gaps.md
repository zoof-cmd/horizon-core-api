# Java mod API gaps: survey and priorities

### Flower pots — fork registration hook needed

`FlowerPotBlock.addPlant(plant, potted)` needs a mod-owned mapping before
`FlowerPotBlock.useItemOn` resolves the held block. At SDK commit `83fb8bb`,
[`level/data.rs`](https://github.com/zoof-cmd/horizon/blob/83fb8bb8165b996689d031a7b962da7b6cabf180/crates/horizon-world/src/level/data.rs)
constructs `potted_by_content` from the `fields.potted` links in the engine's
`block-behaviours.json`; [`level/interact.rs`](https://github.com/zoof-cmd/horizon/blob/83fb8bb8165b996689d031a7b962da7b6cabf180/crates/horizon-world/src/level/interact.rs)
looks up the held item's bound block in that table. The public block declaration
only copies a vanilla template and has no field to assign a new potted content
link. A potted-dandelion template retains its template link; merely generating
a content block JSON is not an `addPlant` mapping. The fork needs a validated
mod-owned plant-to-potted registration (or content schema field) before this
table is built, and matching unpot/clone behavior. The post-action
`player_flower_pot_manipulate` observation cannot register or redirect it.

`BabyEntitySpawnEvent.setChild` additionally needs an unspawned child handle
and a replacement operation at `Animal.spawnChildFromBreeding`; the pinned
SDK exposes only the proposed type. Egg-laying and other excluded animal
paths need corresponding hooks. No Fabric-named equivalent is claimed here.

## Item and world facade: pinned SDK boundaries

- Item-scoped `finish_using_item`: `hooks/living_entity_use_item_finish.rs`
  is a global post-completion event, not the item's override; it has different
  timing and dispatch. Add a scoped `ItemPart` at `LivingEntity.completeUsingItem`
  where `Item.finishUsingItem` runs, before the final hand result is applied.
- Computed `Item.isFoil`: `content/resource.rs::ItemResource::foil` reads the
  effective item state, but no scoped per-item foil decision exists in
  `hooks/`; add one at the item model glint query. `hooks/item_bar.rs` and
  `hooks/use_animation.rs` are available and now forwarded.
- `mine_block`: add a scoped item Part at the tool's `Item.mineBlock` call
  after block destruction. `block_tool_modification` is a different transformation.
  `hurt_enemy`, `inventory_tick`, `use_duration` and `tooltip` are scoped SDK
  hooks with their existing server/mob/user-context limitations.
- `world::Player`: `host/players.rs::player_give_stack` drops overflow, rather
  than returning it, and `player_give_experience_points` performs Mending and
  takes unsigned points. Add a journalled live inventory insertion with
  remainder and a signed direct `Player.giveExperiencePoints` operation.
  `player_give_levels` already supports signed level changes.
- `ItemStack.hurtAndBreak`: `host/living.rs::living_hurt_and_break` targets a
  live equipped slot, not an arbitrary detached stack. Add an authoritative
  stack-damage operation carrying break callback and owner context.
- `Level.addFreshEntity`: `host/levels.rs::level_spawn_mob` and
  `level_spawn_item` construct specific entities; `host/entities.rs::summon`
  creates by type and NBT. Add an operation accepting a constructed entity.
  `level_play_sound` has no excluded player; `level_explode` is already used
  by the facade.

### Rendering — fork hooks needed

`GeoItem` / `GeoItemRenderer` need a per-stack draw callback that accepts animated
`ModelPart` geometry. The pinned [register_special_model_renderer hook](https://github.com/zoof-cmd/horizon/blob/83fb8bb8165b996689d031a7b962da7b6cabf180/crates/horizon-mod-vocab/src/hooks/register_special_model_renderer.rs#L14-L34)
only returns `SpecialModelPart` references to pack models. No GeoItem stub is provided.
`GeoBlockEntity` uses [on_chunk_unloaded](https://github.com/zoof-cmd/horizon/blob/83fb8bb8165b996689d031a7b962da7b6cabf180/crates/horizon-mod-vocab/src/hooks/on_chunk_unloaded.rs#L4-L12);
individual client replacements and world exits need a dedicated client removal callback.

`BlockEntityWithoutLevelRenderer.renderByItem` / `IClientItemExtensions.getCustomRenderer`
need a per-stack callback during client item submission (GUI, dropped, held and
display contexts), with display transform, pose, buffers, packed light and overlay.
`register_special_model_renderer` only extracts posed/tinted pack models for a
JSON-selected type. `block_entity_submit` offers a combined drawing context for
placed entities but no separate overlay.
### Entity fields — fork hooks needed

`Entity.baseTick` runs inside engine bookkeeping before `general_entity_tick`.
General types need per-type `isPickable`, `isPushable` and `hurtServer` override
hooks during picking, collision and damage resolution. `entity_hurt` submits
damage; it cannot implement the receiving method.

`ThrowableItemProjectile.getDefaultItem` has no per-instance override on the spawn host;
pass a stack to `spawn_projectile_from_rotation`. `AbstractArrow` has no arbitrary custom
arrow constructor there. `projectile_impact` is a server veto before vanilla handling.

`SynchedEntityData.defineId` needs custom metadata registration to participate in vanilla
inheritance and packets. `onSyncedDataUpdated` needs a client attachment-received hook.
`Entity.addAdditionalSaveData/readAdditionalSaveData` require callbacks inside entity
serialization for root fields; attachment codecs only control a namespaced subtree.
### Curios / Trinkets — fork hooks needed

Inventory UI and cosmetic slots await `mod-inventory-slots`. The pinned SDK only
publishes `mod_slot_will_change` and `mod_slot_changed`. Attachment sync reaches the
owner and tracking Horizon clients, not vanilla clients. Slot definitions are server
resources; use `accessories::stack` for a known slot on a client. Death policy runs
at `living_drops`, not when that event is skipped. No arbitrary Java validators.
Death-time removal bypasses slot-change vetoes. Legacy Trinkets entries in a group
named `curios` cannot be distinguished from Curios entries and are not migrated.

### Block entities — fork hooks needed

`PlayerBlockBreakEvents.AFTER` needs a confirmed player break, not `break_block`
or loot generation. `EntityInteractSpecific` and attack need client hooks and
a full result channel instead of server claim/cancel.

`BlockEntity.loadAdditional/saveAdditional` have no independent disk callbacks. Horizon
persists the tick compound. `getUpdatePacket` has no custom packet constructor; the
engine sends `block_entity_update_tag` on chunk send and block updates.
## Enchantments, items and rewards: SDK boundaries

- `EnchantmentHelper.getItemEnchantmentLevel` now reads the stack's saved
  component patch, without inherited defaults or gameplay modifiers. Entity
  equipment level and effective gameplay reads need public host operations.
  `ItemStack.enchant` writes a component patch after compatibility checks, but
  `enchantment_supports` is client-only; a server-side check and immediate
  authoritative validation need SDK support. The SDK
  `get_enchantment_level` hook only edits a read already in progress; the
  owner-aware `enchantment_level_for` asks a distinct hook on a caller-supplied
  list and cannot substitute for the regular gameplay read.
- `ItemStack.hasAnyOf` needs an enchantment-tag membership query over the
  effective stack; the SDK's tag-based random enchanting operation is not such
  a query. Hooks are needed where Java reads an enchantment's holder/tag and
  the entity's equipment slots.
- `ItemStack.canPerformAction` needs a general host query and engine action-site
  coverage. The SDK's item-scoped part currently participates in shield
  blocking and shearing/carving; tool transformations use a separate block hook.
- `PlayerEvent.ItemPickupEvent` needs a player item-entity pickup hook at
  `ItemEntity.playerTouch` after successful inventory insertion, carrying the
  player, entity and inserted amount. `player_pickup_arrow`, hopper pickup and
  menu-slot pickup are different events and cannot substitute for it.
## Server UI: fork host operations needed

- Scoreboard objectives, scores, display slots and additional team options use
  console commands, not direct SDK scoreboard handles. Names are restricted to
  safe literal tokens. Score reads parse English command feedback and can fail
  if its format differs; `get_or_create_player_score` creates a facade, not an
  entry until a write.
- Server titles use console commands. Literal and translated components,
  siblings and the standard colour/decoration fields are supported; other
  content, metadata, click/hover actions and additional style fields are
  refused rather than silently flattened.
- The entity-bound boss-bar helper removes its saved custom bar on entity leave
  and orderly server stop. Registered namespaces are cleaned at server start;
  unregistered namespaces cannot be inferred safely. Handle drop does not remove
  a bar. Truly ephemeral mob-owned bars require an SDK transient operation.

Survey date: 2026-12-13. This is an engineering shortlist, not a representative popularity study or a Java compatibility promise. Compare the exact, scenario-scoped statuses in [java-porting.md](java-porting.md); SDK hooks and Core API adapters are different layers.

## Method and limitations

### Client visibility of native mod content in integrated game tests

On SDK `83fb8bb`, an immediate client inventory read raced the server update:
the next game-test run saw `hca_consumer:probe` after polling. Client reads of
mod content should use `hca_wait_client` rather than assume synchronous
propagation; server-side checks do not establish client visibility.
The fluid block needs its own recheck: the previous polling run hit a
locale-dependent timer error and did not actually assert client visibility.
Both client visibility checks now fail on timeout.
The ctl serializers read client state without a vanilla-only filter:
[`block_json`](https://github.com/zoof-cmd/horizon/blob/83fb8bb8165b996689d031a7b962da7b6cabf180/crates/horizon-client/src/game/runtime/agent/mod.rs#L392-L398),
[`stack_value`/`slot_value`](https://github.com/zoof-cmd/horizon/blob/83fb8bb8165b996689d031a7b962da7b6cabf180/crates/horizon-client/src/game/runtime/agent/mod.rs#L419-L444),
and [`inventory_value`](https://github.com/zoof-cmd/horizon/blob/83fb8bb8165b996689d031a7b962da7b6cabf180/crates/horizon-client/src/game/runtime/agent/mod.rs#L843-L857).

### Capability providers: needed from the fork

NeoForge posts `RegisterCapabilitiesEvent` on the mod bus during loading.
The fork needs a registration sink for `register_block_entity`, `register_entity`
and `register_item` and must consult those providers at `Level.getCapability`,
`Entity.getCapability` and `ItemStack.getCapability` equivalents. Resolve by
target type and context (including the requested block face), in registration
order until a provider returns a handler. Invalidate cached block lookups when
the provider changes. This applies to `ItemHandler`, `FluidHandler` and `EnergyStorage`.

On SDK `83fb8bb`, `ResourceHandler` and `host/fluids_energy.rs` allow operations
on existing storage. Neither supplies a callback for engine discovery of arbitrary
mod providers. A private map in `transfer` would be invisible to game lookups.

### Player components: needed from the fork

Expose the actual inventory retention decision at `ServerPlayer.restoreFrom`
for CCA `RespawnCopyStrategy.INVENTORY` (including spectators). `player_clone`
only distinguishes death from a lossless clone; `copy_on_death` is static.

### Loader metadata: needed from the fork

The SDK's `Host::on(id)` reports the player's toggle, not whether an id was
installed; the runtime's installed list is private. Expose a public installed
mod lookup for Fabric `FabricLoader.isModLoaded` and NeoForge `ModList.isLoaded`,
which Java mods query during initialization. Expose a development-environment
flag for `FabricLoader.isDevelopmentEnvironment`. The public wrappers currently
return false for these queries and must not be used to infer absence.

`Host::instance_dir` is World-only. Expose the actual configuration directory
and process paths during registration for `FabricLoader.getConfigDir`,
`getGameDir`, and `FMLPaths.CONFIGDIR`; the `instance_dir/config` fallback
cannot account for a relocated player directory.

### Damage tags: needed from the fork

Expose merged damage-type tag membership for `DamageSource.is(TagKey)` at
damage handling time, including datapack extensions and replacements.

### Advancement progress: needed from the fork

Expose `PlayerAdvancements.award(advancement, criterion)` with normal reward,
toast and listener processing. `PlayerRef::trigger_criterion` grants matching
mod criteria; replacing the entire player's advancement JSON is not an
equivalent operation. Expose a typed single-advancement progress lookup too.
### Container wrapping: needed from the fork

Fabric `InventoryStorage.of(container, side)` can wrap a detached Java inventory.
For non-block inventories the fork needs a sided journal adapter from a container
handle to a resource handler. Block inventories use `LevelRef::capability`.

We selected 15 recognizable content mods, including accessory users, with permitted root `LICENSE` terms. Selection is purposive, not random or weighted by downloads; some smaller projects are included to cover Fabric and accessories. The table below fixes each repository and revision. We inspected the root license, not a legal clearance for all assets, dependencies or subdirectories: **check those rights separately before porting**. Supplementaries and Team Abnormals candidates had custom restrictions; Aether and Create had separately restricted assets and were excluded.

For each revision we enumerated the complete GitHub tree and fetched Java files through `raw.githubusercontent.com`. Excluded test, generated, disabled and separate `src/data` source sets, not ordinary Java packages named `data`. All 7,060 selected files were fetched successfully; no tree was truncated. Common, Fabric and NeoForge source sets are pooled per repository: a mod counts **once per row**, regardless of matches or number of loaders. Versions differ, so comparisons are approximate. Comments and imports were stripped before regex matching. This is lexical detection, not an AST, dependency resolution or proof of runtime use; strings, similarly named symbols and imperfect comment stripping can cause false positives. Kotlin, static-import forms and alternative registrations can be missed. Categories overlap and cannot be added together. Counts do not measure implementation effort or functional coverage.

### Revisions and checked root licenses

| Mod / repository | Root license at scanned revision | Java files |
| --- | --- | ---: |
| [Artifacts](https://github.com/ochotonida/artifacts/tree/4b67278df94e4d3669119f1abb24a1c3a758afe1) | [MIT](https://github.com/ochotonida/artifacts/blob/4b67278df94e4d3669119f1abb24a1c3a758afe1/LICENSE) | 290 |
| [Comforts](https://github.com/TheIllusiveC4/Comforts/tree/6d9dca0cd83e3dac71768e501f8e848c2c6ec7a0) | [LGPL-3.0-or-later](https://github.com/TheIllusiveC4/Comforts/blob/6d9dca0cd83e3dac71768e501f8e848c2c6ec7a0/LICENSE) | 93 |
| [Farmer's Delight](https://github.com/vectorwing/FarmersDelight/tree/dd8b9b0bfec916a2da88a6d64e3a37f4a02c3259) | [MIT](https://github.com/vectorwing/FarmersDelight/blob/dd8b9b0bfec916a2da88a6d64e3a37f4a02c3259/LICENSE) | 246 |
| [The Twilight Forest](https://github.com/TeamTwilight/twilightforest/tree/f14866440cb69d6bff11a028223ff5779621dd28) | [LGPL-2.1-or-later](https://github.com/TeamTwilight/twilightforest/blob/f14866440cb69d6bff11a028223ff5779621dd28/LICENSE) | 1,600 |
| [Dynamic Trees](https://github.com/DynamicTreesTeam/DynamicTrees/tree/8bf66d83ac3a707fe482782fe21d2cb732527c66) | [MIT](https://github.com/DynamicTreesTeam/DynamicTrees/blob/8bf66d83ac3a707fe482782fe21d2cb732527c66/LICENSE) | 633 |
| [Tech Reborn](https://github.com/TechReborn/TechReborn/tree/6c8932be879323b08aebef45b39c689c968f825d) | [MIT](https://github.com/TechReborn/TechReborn/blob/6c8932be879323b08aebef45b39c689c968f825d/LICENSE.md) | 694 |
| [Hex Casting](https://github.com/FallingColors/HexMod/tree/5d0bcd60da5fa960ec8c498c5dbd6196531c0a9c) | [MIT](https://github.com/FallingColors/HexMod/blob/5d0bcd60da5fa960ec8c498c5dbd6196531c0a9c/LICENSE.txt) | 417 |
| [Infernal Expansion](https://github.com/infernalstudios/Infernal-Expansion/tree/5d9ecd72b51de70efea7b6550752fc58c6322c6f) | [Apache-2.0](https://github.com/infernalstudios/Infernal-Expansion/blob/5d9ecd72b51de70efea7b6550752fc58c6322c6f/LICENSE) | 225 |
| [Rings of Ascension](https://github.com/focamacho/RingsOfAscension/tree/78d4a09d9ef47d6af757ebc403d21e254a9f6868) | [MIT](https://github.com/focamacho/RingsOfAscension/blob/78d4a09d9ef47d6af757ebc403d21e254a9f6868/LICENSE) | 28 |
| [Galacticraft](https://github.com/TeamGalacticraft/Galacticraft/tree/e376ae38234c0464d70319610c9a57abd0d8d8c3) | [MIT](https://github.com/TeamGalacticraft/Galacticraft/blob/e376ae38234c0464d70319610c9a57abd0d8d8c3/LICENSE) | 999 |
| [Ice and Fire](https://github.com/AlexModGuy/Ice_and_Fire/tree/02b2922003cbce3c67dad55dfea79acf1721e0db) | [LGPL-3.0](https://github.com/AlexModGuy/Ice_and_Fire/blob/02b2922003cbce3c67dad55dfea79acf1721e0db/LICENSE) | 685 |
| [Automobility](https://github.com/FoundationGames/Automobility/tree/e43f78b12786fd0c490b4fa2356a324b57290994) | [MIT](https://github.com/FoundationGames/Automobility/blob/e43f78b12786fd0c490b4fa2356a324b57290994/LICENSE) | 182 |
| [inmis](https://github.com/Draylar/inmis/tree/bc6615ec5e3561d4e6ad4b53dd2ea9a72447c811) | [MIT](https://github.com/Draylar/inmis/blob/bc6615ec5e3561d4e6ad4b53dd2ea9a72447c811/LICENSE) | 29 |
| [Paradise Lost](https://github.com/devs-immortal/Paradise-Lost/tree/78aeb7d96af299f2d593878afe02c73a70bd11b1) | [MIT](https://github.com/devs-immortal/Paradise-Lost/blob/78aeb7d96af299f2d593878afe02c73a70bd11b1/LICENSE.md) | 444 |
| [Astromine](https://github.com/Mixinors/Astromine/tree/1b664392e2b005e67fed3ff058a84bb64cb5aab8) | [MIT](https://github.com/Mixinors/Astromine/blob/1b664392e2b005e67fed3ff058a84bb64cb5aab8/LICENSE) | 495 |

## Frequency and Horizon mapping

Numbers are distinct repositories out of 15 containing at least one listed marker. `Library` below means work in Core API on top of the stated SDK boundary, not necessarily a finished or tested adapter. `Investigate` means hook sufficiency has not been established; it is not a claim that a hook is absent.

| Java API / exact marker family | Mods | Core API / Horizon boundary | Needed |
| --- | ---: | --- | --- |
| Registration: `DeferredRegister`, `RegistryObject`, `RegistrySupplier`, `Registry.register`, `RegisterEvent`, `DeferredHolder` | 15 | Pure catalog exists; actual SDK registration depends on registry type. No claim of generic Java registry parity. | Library adapters per registry; investigate host registration gaps. |
| `@Mixin` | 14 | No general Mixin equivalent; some decisions have named hooks. | Library where phase exists; fork hook for each missing phase, not a generic tick substitute. |
| Network: `NetworkRegistry`, `PayloadRegistrar`, `CustomPacketPayload`, `ServerPlayNetworking`, `ClientPlayNetworking`, `SimpleChannel`, `PacketDistributor`, `RegisterPayloadHandlersEvent` | 13 | `network::register`, SDK payload registrar; play ping/pong verified; other protocols build only. | Library for wider semantics where SDK supports them; investigate unsupported phases. |
| Entity renderer: `EntityRenderers`, `EntityRenderer`, `RegisterRenderers`, `EntityRendererRegistry`, `RenderLivingEvent` | 13 | SDK `register_entity_renderers`; Bedrock helpers; vanilla pig verified. Native-owned entity rendering blocked on [#21564](https://github.com/horizon-rust/horizon/issues/21564). | Fork fix for native-owned types; library renderer helpers, verify other render phases. |
| Armor / equipment rendering: Fabric `ArmorRenderer.register`, NeoForge `IClientItemExtensions.getHumanoidArmorModel` / `getArmorTexture`, `EquipmentClientInfo`, GeckoLib `GeoArmorRenderer` | — | `render_worn_equipment` can hide/tint slots, but has no per-stack renderer, replacement model or texture selection. Entity layers lack the worn stack and the exact vanilla equipment phase. | Fork hook needed in humanoid armor / equipment layer submission at each worn stack, with slot, stack, posed model, texture selection and drawing context, including suppression of vanilla rendering. |
| Block entity and item renderer registration / GeckoLib `GeoBlockRenderer`, `GeoItemRenderer` | — | `block_entity_submit` is scoped to the owning mod's blocks, not a shared registration registry; Bedrock baking alone cannot hook item drawing. | Fork hooks needed at block entity renderer registry construction and item model submission with item stack, display context and draw context, respectively. |
| Entity renderer event parity | — | SDK has entity-renderer and model-layer registration plus living-layer registration; callbacks, direct Fabric-shaped methods and library-wide NeoForge mod-bus events use SDK rather than Java contexts. Layers lack renderer objects and exclude armor stands / dragons; several entity families ignore registered renderers. | Fork support for the missing families and renderer context; per-mod event-bus ownership. |

### Worn armor: missing fork hook

At pinned SDK `83fb8bb`, `render_worn_equipment` receives an `EntityRenderState` and mutable
`EquipmentRender`. The latter contains only per-slot hidden bits and RGB tints: it can suppress
the base, glint or trim, but cannot set a model or texture or submit geometry. `EntityRenderState`
contains no worn item stacks; the hook has no stack, posed armor model, texture selector or draw
context. Thus hiding vanilla here and adding an unrelated entity layer cannot implement
item-specific `ArmorRenderer`, `IClientItemExtensions`, or a Bedrock `GeoArmorRenderer`.

The fork needs an equipment submission hook at the `HumanoidArmorLayer` /
`EquipmentLayerRenderer` per-slot draw (including the player path), with the actual item stack,
slot, entity render state, posed parent/armor parts, draw context, and model and texture override
or full custom submission plus a way to suppress that piece's vanilla draw. It must preserve
the equipment render phase and expose the information needed for dye, trim and glint; a
post-model entity layer alone cannot reproduce these semantics.
| Ticks: `ServerTickEvents`, `ClientTickEvents`, `PlayerTickEvent`, `LevelTickEvent`, `ServerTickEvent`, `ClientTickEvent` | 11 | Server/client pre/post adapters; selected end ticks verified. Player/level semantics are not implied. | Library for covered phases; investigate player/level hooks and phase parity. |
| Interaction: `PlayerInteractEvent`, `AttackEntityEvent`, `UseItemCallback`, `UseBlockCallback`, `AttackEntityCallback`, `EntityInteractEvent` | 10 | Attack verified; item/block use builds only; SDK `entity_interact` exists. | Library adapter and tests where hooks suffice; investigate exact result/side/phase gaps. |
| `DataComponentType`, `DataComponents` | 10 | SDK `component_types` exists; do not infer complete Core API registration, persistence or synchronization from hook name. | Investigate SDK contract; library adapter where sufficient, fork only for missing capability. |
| `@SubscribeEvent` | 9 | Explicit `NeoForge::EVENT_BUS.add_listener*`; attack/damage paths verified, not annotation discovery. | Library explicit adapters per event; fork only for missing event phases. |
| Menus: `MenuType`, `AbstractContainerMenu`, `ScreenHandler`, `ContainerScreen`, `MenuProvider` | 9 | `entity_menu` verified for cow; SDK menu/screen registration and menu hooks exist. | Library generalization and tests where SDK supports it; investigate unsupported menus. |
| UI: `ItemTooltipEvent`, `RenderGuiLayerEvent`, `RegisterGuiLayersEvent`, `ScreenEvents`, `HudRenderCallback`, `ItemTooltipCallback` | 9 | Tooltip and registered HUD text verified; screen post-render builds only. | Library adapters/tests for matching hooks; investigate screen phase gaps. |
| Fabric `*Events.*.register` | 8 | Several callbacks and lifecycle adapters exist; no generic correspondence. | Library per callback; fork only if matching engine phase is missing. |
| Reload: `AddReloadListenerEvent`, `AddServerReloadListenersEvent`, `ResourceManagerHelper`, `SimplePreparableReloadListener` | 8 | Server reload listener verified; SDK client reload hook exists. | Library client adapter and tests if hook suffices; verify threading and apply semantics. |
| `AttachmentType`, `CardinalComponents`, `PersistentState` | 7 | `attachments::saved`; player login count survives restart; other holders/death/tracking build only. | Library completion/testing on existing store; investigate missing holder/sync capabilities. |
| Living/damage/death: `LivingDamageEvent`, `LivingHurtEvent`, `LivingDeathEvent`, `LivingEntityTickEvent`, `LivingEvent`, `LivingAttackEvent`, `LivingFallEvent`, `LivingEquipmentChangeEvent` | 6 | Damage pre/post verified, with limited host; not all these event types covered. | Library per exposed event; investigate matching death/equipment/fall hooks and contexts. |
| Storage: `ItemCapability`, `IItemHandler`, `ItemStorage`, `Capabilities` | 6 | Transfer simulation/rollback between chests verified; SDK `ResourceHandler` / `HostTransaction`. | Library provider discovery and adapters where available; investigate missing capabilities. |
| Curios: `CuriosApi`, `ICurioItem`, `ICurio`, `SlotContext`, `CuriosCapability` | 4 | Attachment-backed provider and callbacks; no in-game verification or inventory UI. | Validate real equipment and reload; UI needs fork support. |
| Trinkets: `TrinketsApi`, `TrinketItem`, `TrinketComponent` | 3 | Attachment-backed provider and callbacks; no in-game verification or inventory UI. | Validate real equipment and reload; UI needs fork support. |
| GeckoLib: `GeoEntity`, `GeoItem`, `GeoArmorRenderer`, `GeoEntityRenderer`, `GeoItemRenderer`, `GeoModel`, `GeoAnimatable`, `AnimatableInstanceCache`, `GeckoLibUtil` | 0 | Bedrock model/animation helpers and a controller exist; scoped fixtures verified, not full GeckoLib parity. | Do not infer ecosystem demand from 0/15; separately sample GeckoLib users. Native entity blocker above still applies. |

The prospective `feature/mod-inventory-slots`, `feature/render-state-data` and `feature/camera-detached` branches of `zoof-cmd/horizon` are **not** capabilities of the pinned SDK. Recheck merge and version before relying on them.

## Command and message boundaries in the pinned SDK

`register_commands` collects `Command` usages each time the server rebuilds its
tree; `run_mod_command` receives already-resolved arguments and the command
source. A usage consists of literal words followed by arguments, so it cannot
represent a literal after an argument. An executable usage has an operator
level, but not a general source predicate or bounded integer parser. A library
can validate a bound after parsing, but that is not equivalent to Brigadier:
client suggestions and parse errors still use the SDK's unrestricted integer.

`command/mod.rs::CommandArgumentValue` supplies single and plural selectors.
`command/command_argument.rs::CommandArgumentType::suggest` handles completions
for registered custom arguments, including `ChoiceArgument`. No fork needed for either.

**Fork hooks needed for full command-tree parity:** extend `command/types.rs::Command` and
`hooks/register_commands.rs::register_commands` to expose registration of
arbitrary Brigadier-shaped nodes, including literals after arguments, parser
bounds, per-node requirements and suggestions on built-in nodes at the server
command-tree construction phase (`Commands` construction, also on reload);
evaluate source predicates at the corresponding traversal/execution phase.
The existing flat usages are sufficient for a restricted adapter, not proof of
full `CommandRegistrationCallback` / `RegisterCommandsEvent` parity.

For messages, `server_chat` is a cancellable, mutable player-chat hook before
broadcast; it explicitly excludes command messages. `client_chat` intercepts
outgoing chat and `client_chat_received` intercepts server-delivered chat and
system messages before display, after chat delay (`hooks/server_chat.rs`,
`hooks/client_chat.rs`, `hooks/client_chat_received.rs`). Fabric receive
`ALLOW_GAME`, `MODIFY_GAME`, and `GAME` run in that order for system messages,
including overlays; non-system messages route to CHAT, including disguised
messages. Notifications precede the NeoForge bus and are not proof of delivery;
modifying the displayed text does not change the SDK narrator's original.
**Fork hooks needed:** server-side command-message and general game-message
delivery phases, including recipients and signed-message context, at the
corresponding message send/broadcast sites; client outgoing-command and
message-accepted notification phases at the send sites. A player-command
interception is not a replacement for a delivered command message, and
`broadcast_message` is not a substitute for every per-recipient game message.

## Entity event gaps requiring fork hooks

The following are gaps in the pinned SDK's documented coverage, not claims that
the corresponding event is entirely absent. None of these adapters is currently
implemented in Core API.

| Java event and call site | Existing Horizon boundary | Fork work needed for parity |
| --- | --- | --- |
| Fabric `ServerLivingEntityEvents.ALLOW_DEATH` / `AFTER_DEATH`, NeoForge `LivingDeathEvent` in `LivingEntity.die` | `living_death` and `living_death_post` cover ordinary server mobs and players, but explicitly exclude the ender dragon. | Invoke the respective pre-death and post-death phases for the dragon's separate death sequence, with the killing source and cancellation semantics. |
| Fabric `ServerEntityEvents.EQUIPMENT_CHANGE`, NeoForge `LivingEquipmentChangeEvent` | Wired to `hooks/living_equipment_change.rs` for mobs, armor stands and connected players. `hooks/on_equip.rs` reports new equipment before sound and cannot supply an equivalent old stack. | Extend `LivingEntity.collectEquipmentChanges` dispatch to the integrated host and applicable player body/saddle slots. |
| Fabric `EntitySleepEvents.START_SLEEPING` | `hooks/player_bed_enter.rs` is cancellable before entry; `hooks/can_continue_sleeping.rs` is now wired to NeoForge's later `CanContinueSleepingEvent`. Neither proves the instant of entry. | Notify successful `LivingEntity.startSleeping` with entity, bed position and logical side. |

Other requested entity, player and world events still need individual adapter
and phase analysis; the presence of a similarly named SDK hook alone does not
establish Java parity.

## Small content: fork hooks needed

| Java API and phase | Pinned SDK boundary / missing hook |
| --- | --- |
| `Registry.register(SOUND_EVENT, …)` / NeoForge deferred sound registration at registry initialization | Mod sound events are resolved from `assets/<namespace>/sounds.json` and can be broadcast by ID. No sound-event registry insertion phase is exposed by the inspected SDK; add a server/client sound registry declaration and synchronization hook for registry parity. |
| `FabricParticleTypes.simple()` followed by particle-type registry insertion at mod registration | `Registrar::particle_key` requests an existing vanilla or custom sprite-provider key, resolving it when content loads; it does not insert an arbitrary server particle type. Add a synchronized server-side particle-type declaration, including Java's always-show setting. The SDK separately has client `register_particle_providers`; it is not wrapped here. |
| `MobEffect.addAttributeModifier` during effect registration | Register the library definition with its `EffectKey`; it reconciles transient, amplifier-scaled modifiers after add, remove and expiry, and restores active modifiers on entity load. Reconciliation is deferred to level tick end, not synchronous, and relies on the SDK's effect notifications and live entity/effect-list availability. |
| `Registry.register(POTION, …)` at registry initialization | No potion-registration API has been identified in the pinned SDK. Add a synchronized potion definition/registry phase with effect instances, before ingredients and recipes resolve. Existing item components can supply consumable effects but are not potion registry entries. |
| Fabric `FabricBrewingRecipeRegistryBuilder.BUILD` / NeoForge `RegisterBrewingRecipesEvent` | The library contributes generated `minecraft:brewing` recipes through `data_pack_files`, including unknown mixes; this is limited to fixed potion mixes, not arbitrary Java predicates or output callbacks. `potion_brew_pre` runs only after a known recipe starts, so cannot register an otherwise unbrewable pair. The SDK sorts by recipe ID and world's packs override contributions; output replaces the input stack and does not preserve its custom components. |
| `EnchantmentEffectComponents` / `enchantment_effect_component_type` registry setup | SDK `enchant_effect` dispatches namespaced custom `minecraft:post_attack` entries only for player-weapon hits on mobs; it is runtime dispatch, not component-type or codec registration. Add component-type registration and dispatch for other contexts, player victims and nested `minecraft:all_of`. |
| Java `FoodProperties.Builder.effect` at item definition | SDK uses `minecraft:food` and `minecraft:consumable` item components and `consume_effect` at execution, not a Java `FoodProperties` builder. Add a typed builder/registration bridge if Java builder parity is required; runtime custom consumption currently covers acting players, not every living consumer. |

## Java networking adapters: remaining work

| Java API | Boundary and needed work |
| --- | --- |
| Fabric `PayloadTypeRegistry.play_s2c/play_c2s` and global receivers | Separate registration before `install` → `Registrar::payload_handlers`. SDK freezes declarations at startup; runtime receiver replacement is unsupported. |
| `StreamCodec` / `FriendlyByteBuf` item and NBT | Typed SDK byte-list envelope; bounded SDK network NBT. Stacks use `to_nbt/from_nbt` with explicit Host. Java `ItemStack.STREAM_CODEC` parity needs SDK access to synchronized numeric item and component packet codecs at packet encode/decode. |
| Legacy `SimpleChannel` | VarInt discriminator inside one bidirectional typed play declaration. Exact SDK protocol version only; arbitrary remote acceptance predicates would need a handshake hook. |
| `ServerPlayNetworking` context `server().execute` | SDK `IPayloadContext::enqueue_work` exists and handles network/main executor differences. A Fabric-shaped context wrapper is not yet provided; do not call world hosts from the network executor. |

## Mob AI: fork boundaries needed

| Java API and phase | Missing SDK boundary |
| --- | --- |
| `FollowOwnerGoal` / `GoalSelector.addGoal` | Library code goals can follow an owner and stop for a sit order, using `GoalContext` navigation. The deferred collision-checked teleport differs from vanilla; the sit goal does not set the vanilla pose. Construction-time `GoalRegistrar` accepts code goals, not `GoalSpec`. |
| `Animal.isFood` / `Animal.getBreedOffspring` | Expose overridable per-animal food and child-creation decisions at interaction and `Animal.spawnChildFromBreeding`; existing `Breed` goal is not a custom offspring factory. |
| `TamableAnimal.tame(player)` / `setOrderedToSit` | Library attachments persist owner and sit order for library goals, but do not update vanilla ownership, sitting pose, client rendering or taming side effects. SDK `LivingRef::set_tamed` only changes the bit and retains the existing owner. |
| `Brain`, `MemoryModuleType`, `Sensor` | Expose scoped memory registration/read/write, expiry and sensor evaluation around the mob brain's tick. `mob_set_brain_target` is only a target operation, not a general brain or sensor API. |
| Custom `PathfinderMob`, `Animal`, `Monster` subclasses | SDK entity definitions copy supported vanilla templates; general arbitrary mob factories and behavior overrides need construction, spawn/category and lifecycle hooks. Existing `EntityPart::register_goals` attaches behavior to supported mob types, not a Java subclass. |

## Render primitive gaps: fork hooks needed

| Java API | Required SDK boundary |
| --- | --- |
| `MultiBufferSource`, `VertexConsumer`, entity `RenderType` | Arbitrary vertex submission with per-vertex position, color, UV, normal, packed overlay and light, plus material/texture, blending and ordering. `BlockEntityDrawContext::quad` accepts only four corners, one sprite/UV rectangle and one RGB tint; world lines/quads have separate untextured semantics. Do not silently drop attributes. |
| `RenderType.create`, `RegisterShadersEvent`, `CoreShaders` | Arbitrary Java shader stages, vertex formats and pipeline state are not exposed. SDK `register_render_pipelines` is a restricted WGSL fragment pipeline with fixed vertex stage/primitive and no depth writes; add the missing engine-owned vertex/pipeline capabilities for parity. |
| `PoseStack` used with renderer buffers | `DrawPoseStack` mirrors transforms to SDK draws, but its readable matrices are relative to the unknown initial SDK pose. Arbitrary existing matrices and full initial pose/normal readback need SDK matrix access; general vertex buffers remain unavailable. |
| `ItemRenderer.renderStatic`, `BlockRenderDispatcher.renderSingleBlock` | SDK `draw.item` and `draw.block` cover narrower contexts; add full Java item model context/lighting/overlay and block-state render data where required. |

## Extracted event registrations

Simple regex extracted `@SubscribeEvent` method parameter types and `*Events.*.register` calls, counting each mod once per event. These are recognized examples, not a complete event inventory: `addListener`, static imports, alternative method signatures and Kotlin can be missed. Setup events describe registration, not gameplay activity.

| Recognized NeoForge/Forge event | Mods |
| --- | ---: |
| `FMLClientSetupEvent` | 5 |
| `EntityRenderersEvent.RegisterRenderers` | 5 |
| `RegisterParticleProvidersEvent` | 4 |
| `EntityRenderersEvent.RegisterLayerDefinitions` | 3 |
| `PlayerInteractEvent.RightClickBlock`, `PlayerInteractEvent.EntityInteract`, `ItemTooltipEvent`, `RegisterCapabilitiesEvent`, `VillagerTradesEvent` | 2 each |
| `LivingEntityUseItemEvent.Finish`, `RegisterPayloadHandlersEvent`, `PlayerEvent.Clone`, `PlayerEvent.StartTracking`, `ServerStartingEvent`, `AddReloadListenerEvent`, `BlockEvent.BreakEvent`, `LivingDeathEvent` | 2 each |

| Recognized Fabric registration | Mods |
| --- | ---: |
| `ClientTickEvents.END_CLIENT_TICK` | 5 |
| `LootTableEvents.MODIFY`, `EntitySleepEvents.ALLOW_SLEEPING`, `EntitySleepEvents.ALLOW_BED`, `EntitySleepEvents.STOP_SLEEPING` | 2 each |
| `ServerLifecycleEvents.SERVER_STARTING`, `SERVER_STARTED`, `SERVER_STOPPING`, `SERVER_STOPPED` | 2 each |

SDK vocabulary contains `register_particle_providers`, `loot_table_load`, `can_player_sleep`, `can_continue_sleeping`, `player_clone` and `player_start_tracking`; these names are starting points for contract inspection, **not** evidence that their arguments, timing and cancellation match the Java events. For examples in source, see [Artifacts' Curios provider](https://github.com/ochotonida/artifacts/blob/4b67278df94e4d3669119f1abb24a1c3a758afe1/neoforge/src/main/java/artifacts/neoforge/integration/curios/CuriosSlotProvider.java) and [Farmer's Delight tooltip events](https://github.com/vectorwing/FarmersDelight/blob/dd8b9b0bfec916a2da88a6d64e3a37f4a02c3259/src/main/java/vectorwing/farmersdelight/client/event/TooltipEvents.java).

## Fork hooks needed: configuration

Mod Menu `ModMenuApi.getModConfigScreenFactory` / NeoForge `IConfigScreenFactory`
need a per-mod factory invoked by the Mods list's Configure button with a parent
screen. The SDK offers `register_setting` for individual controls and `mod_screen_open`
over a world, but no such factory or return-to-parent hook.

NeoForge STARTUP needs an early config kind before ordinary registration. Horizon
`register_configs` only supports Common, Client and Server. For world-local creation
and correction at SERVER load, expose a scoped writable `serverconfig` file at
`config_loading` before `server_about_to_start`; the current world override is read-only
and missing files are created in `config/`. `instance_dir` and `world_dir` are World
phase paths, not Config-phase services. SERVER sync uses play join and file reload;
it does not guarantee delivery before play as a configuration-phase task would.

## Menu boundaries needing fork support

`AbstractContainerMenu.addDataSlot` needs a synced integer vector also for standalone
provider windows. The pinned SDK exposes it on mod block entities only. A general
`AbstractContainerMenu.clicked` override needs a cancellable hook before movement
on every window: `menu_clicked` observes otherwise unmoved standalone clicks,
while `menu_quick_move` is scoped to mod block entities.

## Fluid hooks needed in the fork

Expose a writable fluid-type declaration for density, viscosity, temperature,
light and drowning; `HostFluidStates::type_properties` is read-only. The player
swim check does not control breathing. Add a replacement callback at
`FluidState.canBeReplacedWith` during spread and a model tint callback at
`IClientFluidTypeExtensions.getTintColor`; `register_fluid_models` supplies sprites only.
Automatic `FluidInteractionRegistry` reactions need a contact hook at
`LiquidBlock.shouldSpreadLiquid` with both fluid states and positions.
`fluid_place_block` only sees block placements the engine has already proposed;
`fluid_tick` has a read-only level context and cancelling it suppresses rescheduling.

## World generation — fork hooks needed

- Fabric arbitrary biome selectors require a callback during biome generation settings construction,
  before freeze, with the resolved biome holder. SDK declarations accept only IDs and tags.
- Java `StructureTemplate.placeInWorld` needs an SDK server operation at the template placement
  phase with processor list, entity spawning and shape/liquid settings. `structure_template` returns
  transformed blocks and block-entity NBT only. Replaying those writes is not the full placement pipeline.
## Server reload and execution: fork hooks needed

Expose `MinecraftServer.reloadResources` completion with success/failure and
server host, including failures before apply. `datapack_sync` lacks a join flag
and the NeoForge broadcast call with no player on reload. `MinecraftServer.execute`
and `getTickCount` need access to the real executor and server counter for exact timing.
## Registry hooks needed in the fork

`DeferredHolder.get()` can currently expose the submitted declaration only.
For a live registry value the SDK needs a successful admission notification
after namespace validation, with an owner and resolved entry. Code registration
for menus, sounds, particles, effects, potions and tabs needs per-kind collection
hooks before registry freeze. Attachment descriptors have no registry lookup.
See [registry phases](registry-phases.md) for current alternatives.

## Recommended next ten tasks

### World facade: fork hooks needed

| Java call | Missing host operation |
|---|---|
| `Level.playSound(except, ...)` | `level_play_sound` cannot exclude a listener. `Some` is refused. |
| `Level.getEntitiesOfClass` / `getEntities` | No Java class hierarchy or complete spatial walk (e.g. paintings); filter returned handles instead. |
| `ServerLevel.addFreshEntity` | No general insertion of an already constructed entity; use `level_spawn_mob` for mobs. |
| `ServerLevel.sendParticles` | Host returns submission status, not recipient count. |
| `Level.setBlock` | No client write or arbitrary update bits (e.g. 8). |
| `Player.getInventory` / `addItem` / `drop` | Slot snapshots with per-slot reads, count and removal; no live insertion returning leftovers; `player_give_stack` drops overflow. Toss exposes refusal, not the spawned entity. |
| `Player.giveExperiencePoints` | No signed direct point delta: unsigned grant uses orb-style Mending. Signed `giveExperienceLevels` is available. |
| `ItemStack.has` / `hurtAndBreak` | Typed decoding does not establish effective default component presence. `living_hurt_and_break` takes an equipped slot, not an arbitrary detached stack. |

### Content registry follow-up (pinned SDK 83fb8bb)

* `FabricItemGroup.builder`: new tabs can instead be declared at
  `data/<namespace>/horizon/creative_tab/<name>.json` with `title`, `icon`
  and ordered `items`. This does not expose Java's builder.
  `ItemGroupEvents.modifyEntriesEvent`: the SDK
  `build_creative_mode_tab_contents` hook supplies only additions, not the
  original entries. For Fabric insertion/removal and visibility parity, the
  fork needs a mutable full tab-entry view during `CreativeModeTabs.buildAllTabContents`.
  `FabricItemGroup.builder` itself has no wrapper.
* `LootTableEvents.MODIFY` / NeoForge `LootTableLoadEvent`: SDK
  `loot_table_load` already exposes mutable JSON on server data load/reload.
  Core API wraps replacement, modification and the NeoForge event, with
  JSON rather than Java builders. Fabric `ALL_LOADED` needs a complete-registry phase
  checked; do not infer them from a per-table callback. `IGlobalLootModifier`
  needs a post-roll mutable generated-loot hook with loot context, not a
  table-load callback.
* NeoForge `DataMapType`: SDK `data_map_types` registers types and reads
  `data/<namespace>/data_maps/<registry folder>/<name>.json` during server
  reload; values are not client-synchronized. The Core API exposes the SDK
  contract and a NeoForge registration event, not client synchronization.
* `FuelRegistry` uses `modify_default_components` to set
  `minecraft:cooking_fuel` on existing item defaults. `CompostingChanceRegistry`
  writes the item default component
  `minecraft:compostable.layers`, a value provider. A mod-owned item's
  `data/<namespace>/horizon/item/<name>.json` can declare `components`;
  editing an existing item's defaults requires `modify_default_components`.
  `compost_item` is a notification and cannot register the chance. The
  conditional/binomial provider wrapper still needs in-game parity validation.
* `FlammableBlockRegistry` uses an SDK `fire_odds` block Part attached through
  the consumer's registrar. The SDK's Part ordering and duplicate-kind rules
  differ from a global mutable registry; its own fixture attaches to vanilla glass.
  A data pack can instead use `data/neoforge/data_maps/block/flammable.json`
  with `{"values":{"example:block":{"ignite_odds":5,"burn_odds":20}}}`.
* `StrippableBlockRegistry` uses `tool_modified_state` as a scoped Part; it
  preserves axis only. `TillableBlockRegistry` uses the same SDK Part with a
  consumer-supplied predicate and fixed destination; additional Java actions
  and drops are not available. The engine also reads
  `data/minecraft/block_transformer/axe.json` and `hoe.json`; these are whole
  transformer rule lists, not an additive registry. The global
  `block_tool_modification` and scoped `tool_modified_state` hooks also exist.
  `OxidizableBlocksRegistry`: the engine reads NeoForge's
  `neoforge:oxidizables` block data map
  (`data/neoforge/data_maps/block/oxidizables.json`) including its inverse for
  scraping. A value has the form `{"next_oxidation_stage":"example:next"}`.
  This is a data-pack alternative, not a Core API registration adapter.
* `TradeOfferHelper`, `VillagerTradesEvent` and `WandererTradesEvent` need
  the offer-list construction phase, not the SDK's `player_trade` or
  `trade_select` notifications. The engine loads data-pack
  `data/<namespace>/villager_trade/<name>.json`,
  `data/<namespace>/trade_set/<name>.json` and
  `data/<namespace>/tags/villager_trade/<name>.json`: trade and set files
  replace by id, while tags merge unless `replace` is true. Prefer tags where
  the desired existing set references one. Dynamic Java offer-list callbacks
  still need a fork hook at the offer-list construction phase.
* `BiomeModifications` / `BiomeModifier` can use SDK
  `Registrar::declare_biome_modifier` or
  `data/<namespace>/neoforge/biome_modifier/<name>.json`. Built-in operations
  are available, not arbitrary Java selector callbacks or custom modifiers.
* `FabricDefaultAttributeRegistry` and NeoForge attribute creation/modification
  use the consumer's registrar during its own registration, not a shared
  event phase. The initial set starts from a required vanilla template;
  existing live entities are not updated. Generic `DeferredRegister` /
  `Registry.register` cannot be backed by the pure catalog alone. The
  `forge::DeferredRegister` helper creates ordered declarations, which the
  consumer must add to its own SDK event. SDK
  `BlocksEvent` / `ItemsEvent` collect each mod's own declarations, and
  files at `data/<namespace>/horizon/block/<name>.json` and
  `data/<namespace>/horizon/item/<name>.json` provide an alternative.
  These declaration batches are mod-owned: Core API's batch cannot safely
  impersonate a consumer's namespace. Use the consumer's own hooks or
  content files; arbitrary registry suppliers and holders remain unsupported.

### Priorities

### Item, entity and recipe ports: pinned SDK 83fb8bb

`items::Item` delegates use, use-on, inventory tick, hurt-enemy, use duration,
use animation, item bar and tooltip to an SDK ItemPart. Other callbacks can be implemented directly on
`items::ItemPart`; the SDK `horizon_part` macro requires `impl ItemPart`.
Scoped `use_item`, `use_on`, `inventory_tick`, `hurt_enemy`, `use_duration`,
`use_animation`, `item_bar` and `tooltip` exist; each has SDK-specific arguments and sides. The global
`living_entity_use_item_finish` occurs after vanilla completion and may replace
the result; it is not a per-item `finishUsingItem` override. A fork-scoped
finish hook is needed for equivalent item overrides; item foil and mining
behavior need their own matching scoped decisions if no equivalent exists.
`ItemResource::foil` reads effective stack components; a fixed glint can use
the `minecraft:enchantment_glint_override` item component. A dynamically
computed `Item.isFoil` override still needs a matching scoped client decision.
`player_destroyed_block` observes a successful block removal before drops,
but is not the item-scoped `Item.mineBlock` call and cannot establish its
return/wear semantics; a fork item hook at that call is needed.
Tool and armor materials are not Java `Tier`/`ArmorMaterial` objects in the
SDK. The `items::ToolMaterial` and `ArmorMaterial` helpers apply caller-supplied
components and durability rather than deriving material rules.
`items::set_component` can set the SDK item's raw NBT component patch,
and `data/<namespace>/horizon/item/<name>.json` can declare `components` such
as `minecraft:tool`, `minecraft:equippable` and
`minecraft:attribute_modifiers`. These are lower-level declarations, not a
validated material builder; custom material behavior needs corresponding SDK
item/equipment hooks.

The SDK general entity declaration exposes only `Misc`, not a Java entity
factory or arbitrary mob categories. A full `EntityType.Builder.of(factory,
category)` needs fork support for instance construction and category-aware
natural spawning. Native-owned entity rendering is separately affected by
horizon-rust/horizon#21564. Spawn eggs require an item whose use actually
constructs the target type, not a pure descriptor; investigate the general
entity spawn boundary before claiming parity.
`ServerHost::summon` can create a supported kind at explicit coordinates, but
does not itself implement `SpawnEggItem.useOn`: collision-aware placement,
spawner configuration, offspring, stack-component transfer, consumption and
client prediction still need the matching engine behavior. An SDK hook that
performs the whole spawn-egg action for a chosen entity type is needed; a
plain summon is not a drop-in replacement.

`data/<namespace>/recipe/<name>.json` is the server data-pack recipe path.
SDK `register_crafting_recipe_serializer` supports custom crafting kinds with
Wire codecs and owned crafting grids. SDK `register_recipe_type` plus
`register_read_only_recipe_serializer` exposes custom machine recipe JSON and
sync, but the engine does not match those types: the mod must do so.
`LevelRef::recipe_for` matches SDK-supported types; it is not arbitrary Java
`RecipeManager.getRecipeFor`. Arbitrary custom machine matching needs a fork
hook into recipe selection and assembly with the relevant level/input context.

### Villager and content data: SDK 83fb8bb

`wood::sign_blocks` makes standing/wall or ceiling/wall hanging sign
declarations from vanilla templates; an equivalent content file is
`data/<namespace>/horizon/block/<name>.json` with `template`, `wood_type`
and `wall_block` (the wall block has `item: false`). Backgrounds live at
`assets/<namespace>/textures/gui/signs/<wood>.png` and
`assets/<namespace>/textures/gui/hanging_signs/<wood>.png`. `wood::wood_block`
builds SDK declarations with oak door, trapdoor, button and pressure plate
templates. It is a convenience for `Block::new`, not a Java block-set
registration; it does not override block-set interaction sounds or implement
different button timings or pressure-plate sensitivities. The SDK documents
separate `open_sound`/`close_sound` overrides for fence gates, not a general
block-set registry.

**Fork hooks needed:** a `BlockSetType` registry and per-block assignment at
block construction and interaction (door/trapdoor opening, button and plate
activation and their sounds); a `WoodType` registry used by sign and gate
construction and rendering. Fabric `WoodTypeBuilder`/`BlockSetTypeBuilder` and
Java `WoodType.register` cannot have their registration semantics emulated by
declaring blocks. `Boat.Type`/`TerraformBoatType` need boat-type registration
at entity/item creation, persistence, network identity and client rendering;
sign `wood_type` is not that registry.

Profession registration is owner-sensitive: SDK
`register_villager_professions` records the active mod, so the consumer must
invoke `villagers::VillagerProfession::register` from its own hook. A
`ProfessionDefinition` can declare workstation blocks and properties, POI
references, work sound and trade sets. `PointOfInterestHelper::register`
constructs a workstation belonging to a profession; the SDK does not expose an
independent POI registration matching Fabric's ticket and search distance.
`extend_poi_types` separately extends vanilla POIs after block resolution and
at reload; it does not create an independent POI. The Core API does not proxy
either owner-sensitive hook.

`VillagerType.byBiome` in the pinned engine maps biome facts to the fixed
vanilla type numbers in `horizon-client/src/mobs/spawning.rs::villager_type`;
there is no exposed custom biome-to-type registration in the inspected SDK.
A fork registry and lookup hook at spawn/finalize and client synchronization of
the type identity are needed for custom villager types. Profession texture
resources alone do not create one.

`resource_key::ResourceKey<T>` represents a resource identity, not an engine
registration. The conventional data locations are
`data/<namespace>/painting_variant/<path>.json`,
`data/<namespace>/jukebox_song/<path>.json`,
`data/<namespace>/banner_pattern/<path>.json`,
`data/<namespace>/trim_material/<path>.json`,
`data/<namespace>/trim_pattern/<path>.json`,
`data/<namespace>/wolf_variant/<path>.json` and
`data/<namespace>/cat_variant/<path>.json`. Horizon's content documentation
explicitly supports trim materials and patterns; support for loading and using
every other listed registry has not yet been verified. Assets and any client
registry synchronization are separate requirements.

For trims the SDK specifically documents server datapack replacement and
registry IDs on join; clients additionally need the palette and equipment
layer textures, and item icons need atlas and item-definition entries.
For jukebox songs, the inspected playback path consumes a song definition
and the remote client resolves server registry IDs, but that alone does not
establish mod-namespace data loading. Wolf and cat custom variant loading,
spawn selection, persistence and client synchronization remain unverified;
fork loader/registry and selection hooks are needed wherever those boundaries
do not admit mod entries. No key here supplies those hooks.

The pinned engine's painting loader reads only
`data/minecraft/painting_variant` and the vanilla placeable tag, and its
banner loader reads only `data/minecraft/banner_pattern` and vanilla tags.
Do not assume a mod-namespace `ResourceKey` makes these entries load. Supporting
mod namespaces and pack overlays at painting and banner registry load is fork
work. The keys' `data_path` reports the conventional Java path, not evidence
that Horizon admits that namespace.
### Client sound, particles and UI: SDK 83fb8bb

`ClientHost::play_local_sound` queues a `SoundPlay` at the next audio update;
`SoundRef` controls one play (state, stop, fade, pitch and position), including
waiting and stale handles. `SimpleSoundInstance` helpers here are explicit
requests, not full Java constructors; the consumer must retain the handle and
use client ticks to follow an entity, handle despawn/world changes and choose
volume updates. Fades to zero stop, so they are not a general zero-volume
setter. Fork work for full `AbstractTickableSoundInstance`: a sound-owned tick
and removal lifecycle, entity attachment and arbitrary live volume updates.
`music` chooses the situational `Music` and `music_layers` supplies loops;
direct Java `MusicManager` start/stop/status parity is not exposed by these
hooks. Sound resources are `assets/<namespace>/sounds.json` and Ogg assets.

`register_particle_providers` is asked once on the client and resolves on
resource load. Use the consumer's registrar and register particle keys with
its own `Registrar`; Core API does not forward a different mod's ownership.
`assets/<namespace>/particles/<path>.json` lists sprite textures and may
declare `horizon:behaviour` spawn values; textures are under
`assets/<namespace>/textures/particle/`. An SDK `ParticleProvider` receives
`ModParticle` after age and previous-position updates; no automatic motion
is applied for a provider. It cannot access the world in `tick`, runs shared
provider code with four per-particle state numbers, and cannot select arbitrary
Java render types. The SDK's group registration controls supported blend groups.
Fork hooks for full `TextureSheetParticle` and `SpriteSet` parity need
per-instance construction, sprite atlas access, custom rendering and world
context at the appropriate particle-engine phases. `add_particle` is local
and its boolean means submitted, not rendered.

Client tick pre/post already dispatch through `ClientTickEvents`; unlike a
world-only tick they also run on the title screen and while paused.
`ClientHost::show_action_bar` is the local `set_overlay_message` equivalent.
The inspected SDK exposes toast admission/edit/cancel (`toast_add`), not a
general custom toast producer; reading `client_titles` is not a local title
setter. Full `SystemToast`/custom `Toast` needs queue creation, lifetime and
render hooks; local `set_title` needs a title setter with fade/timing controls.
Do not substitute the server player title or toast mechanisms for a local
client operation. Screen shake and flash need appropriate camera/overlay
phases, not just a tick callback.

Order combines measured marker frequency with engineering impact and dependencies; it is not a strict frequency sort. Estimates are relative engineering size, not calendar commitments: **S** = one narrow adapter/test, **M** = several related contracts/tests, **L** = cross-layer work or unresolved engine dependency. No estimate assumes an existing game test proves broader parity.

1. **Accessory inventory completion — L, fork + library.** Curios 4 and Trinkets 3 (overlap possible): the attachment-backed provider exists; validate equipment, persistence and reload in game, address lifecycle limitations above, and add UI when the fork supplies slots.
2. **Native-owned entity rendering — L, fork + library validation.** Renderer markers 13; resolve/verify #21564 before promising custom mobs. Test a native entity rather than extrapolating from the vanilla pig; document the exact fix and SDK version.
3. **Registration adapters — M, library; investigate host gaps.** Registry markers 15. Inventory supported registry types and provide typed mappings with duplicate/error handling; avoid claiming one generic catalog registers engine content.
4. **Data components — M, library if SDK contract suffices.** Markers 10; inspect `component_types` and expose registration, typed access and persistence with round-trip tests; request fork work only for identified missing operations.
5. **Interaction and entity use — M, library; investigate phase gaps.** Interaction markers 10. Map `entity_interact` and item/block hooks to explicit side, pass/fail and cancellation contracts; test both sides and fallback behavior.
6. **Attachments across lifecycle — M, primarily library.** Markers 7. Expand beyond one player-login counter to death/clone, holders and tracker synchronization; check SDK store and `player_clone`/`player_start_tracking` contracts first.
7. **Renderer/model adapters and render state — M–L, library; fork if required.** Markers 13. Build reusable model/renderer wiring and test registration; investigate layer definitions and per-entity state. Candidate render-state branch is not pinned; separate from task 2's blocker.
8. **Network registration and lifecycle — M, library; investigate SDK gaps.** Markers 13. Extend typed play examples to direction, connection lifecycle and invalid payload tests, then evaluate configuration protocols without assuming SDK support.
9. **Menus and item storage — M–L, primarily library.** Menus 9, storage 6. Generalize beyond entity-bound cow menu; add handler discovery and transaction tests, checking screen registration and provider boundaries before requesting fork hooks.
10. **Targeted event adapters and reload — M, library where hooks match.** Ticks 11, reload 8; exact particle registration 4 and several sleep/loot/clone events 2 each. Prioritize client reload and concrete sleep/loot/particle use cases; inspect each SDK phase and add a fork hook only for a demonstrated missing semantic.

GeckoLib Bedrock controllers now blend poses and dispatch keyframes during rendering. For exact cache invalidation
the renderer needs client entity removal and world replacement notifications at Java `ClientLevel.removeEntity`
and `Minecraft.setLevel` (ID plus world identity); submit alone only allows age and inactivity heuristics.
The corpus contains no recognized GeckoLib markers. A Mixin count of 14 motivates case-by-case phase analysis,
not a blanket hook or generic injection facility.

## Client input and screen phases requiring a fork hook

### Pinned SDK audit (83fb8bb): messages and screen phases

Each row below corresponds to one Partial/Stub support-matrix row. Paths are
relative to `crates/horizon-mod-vocab/src/` at the pinned SDK commit.

| Support row | Checked SDK boundary and remaining requirement |
| --- | --- |
| `ServerMessageEvents / ClientReceiveMessageEvents / ClientSendMessageEvents` | `hooks/server_chat.rs`, `client_chat.rs`, `client_chat_received.rs`, `broadcast_message.rs`: mutable/vetoable pre-delivery hooks, not accepted/delivered notification. Server command and per-recipient game-message paths and client outgoing commands need separate matching hooks; disguised-message classification also needs an explicit discriminator. |
| `ScreenEvent input Post` | `hooks/screen_input_post.rs`: key/character post excludes handled input; mouse post lacks handled and double-click fields and reports the screen after processing. Need the original screen and result at each Java input return, including the closed-screen case. |
| `ScreenEvent::{Opening,Render}` | `hooks/screen_opening.rs` has `answered_by = "mod"`; the library cannot redirect on behalf of another owner. `hooks/screen_render_stages.rs` and `screen_render_post.rs` fire Post even after cancelled Pre. Need delegated screen ownership and Java-equivalent render phase context/order. |
| `ScreenEvents::{AFTER_INIT,REMOVE,AFTER_RENDER}` | `hooks/screen_init_post.rs` is a frame observation, `screen_closing.rs` precedes replacement, and `screen_render_post.rs` runs after tooltips. Need actual init/remove sites and stable per-instance identity for Fabric's per-screen event lifecycle. |

### Pinned SDK audit: input and standalone widgets

| Support row | Checked SDK boundary and remaining requirement |
| --- | --- |
| `ScreenKeyboardEvents / ScreenMouseEvents` | `hooks/screen_*_pre.rs` and `screen_input_post.rs` use global screen snapshots and omit some screens and handled post events. Need original per-instance screen and complete Java input-phase coverage. |
| `KeyBindingHelper::register_key_binding` | `host/client_input.rs` supplies owner-bound `is_down` and `consume_click`; presses/repeats queue only without a screen and opening one clears them. Need equivalent GUI click semantics and implicit consumer-owned registration. `host/keys.rs` addresses registry keys, not controls. |
| `screens::Screen / ButtonBuilder / EditBox` | `host/screens.rs::mod_screen_open` and `client/widgets.rs::{Widgets,Button,TextField}` provide a shell and separately routed widget group. `WidgetActions` adds button actions for an explicitly routed group; arbitrary existing screen widget insertion and automatic callbacks still need screen-owned widget access and input routing at initialization. |
| `screens::AbstractSliderButton` | `client/widgets.rs::Widget` admits only Button and TextField; `host/draw.rs` offers drawing, not insertion of a custom widget into focus/navigation/narration. Need an SDK extensible widget/slider boundary. |

### Pinned SDK audit: tooltips and drawing

| Support row | Checked SDK boundary and remaining requirement |
| --- | --- |
| `RenderTooltipEvent::{GatherComponents,Pre}` | `hooks/render_tooltip_gather_components.rs` orders all text before images, and `render_tooltip_pre.rs::place` is an anchor before the positioner offsets it. Need arbitrary interleaved component rendering and the final positioned box at the renderer's draw boundary. |
| `ItemTooltipCallback / ItemTooltipEvent / register_image` | `hooks/item_tooltip.rs` skips hidden tooltips and crossbow loaded-projectile sub-tooltips; `tooltip_component.rs` and `tooltip_component_draw.rs` are item-scoped. Need invocation at the missing tooltip construction sites and an independent payload-to-component registry. |
| `HudRenderCallback / RenderGuiLayerEvent` | `hooks/gui_render_post.rs` follows the full GUI, even with F1; `gui_layer_post.rs` also fires after a hidden layer. Need the post-HUD, pre-screen boundary and Java-equivalent individual layer coverage/cancellation. |
| `gui::GuiGraphics` | `host/draw.rs::{gui_paint,gui_tooltip,push_translation,gui_draw_item_decorations_with}` and `host/text.rs`: styled text and count decorations are available separately; normal draw/clip/tooltip calls share only a translation stack and `gui_tooltip` accepts text only. Need a shared scale/rotation pose and arbitrary image components for ordinary calls. |

### Pinned SDK audit: menu screens and HUD registry

| Support row | Checked SDK boundary and remaining requirement |
| --- | --- |
| `forge::MenuScreens / fabric::HandledScreens` | `hooks/menu_screen.rs` lays out a content-owned blockless menu and requires every server slot; `hooks/screen_draw.rs` is block-scoped. Need an independent client screen factory and layout, without imposing server slot registration or exposing additional slots. |
| `HandledScreens::register / RegisterMenuScreensEvent` | `hooks/menu_screen.rs` is a menu-scoped Part registered by its owner; `host/screens.rs` opens only the SDK's mod-screen shell. Need a client-side factory registration event with consumer ownership and Java screen construction context for both block and blockless menus. |
| `fabric::HudElementRegistry` | `hooks/register_gui_layers.rs` collects namespaced layers with owner validation and ordering, while `gui_layer_pre.rs` supplies cancellation and drawing, not registry removal. Need delegated registration under the consumer's identity, and registry-level replace/remove preserving exact Java ordering and callbacks. |

- SDK evidence: `hooks/screen_init_post.rs` observes opening or rectangle changes;
  `hooks/screen_closing.rs` runs before replacement; `hooks/screen_render_stages.rs`
  and `screen_render_post.rs` provide render phases but Post still fires after
  cancelled Pre. They are not exact per-instance Fabric init/remove phases.
- `host/screens.rs` offers snapshots and a mod-screen shell, not a mutable
  current-screen widget collection. `client/widgets.rs` implements standalone
  `Widgets`, `Button`, and `TextField` with explicit input routing and outcomes;
  it has no general `AbstractWidget` or arbitrary screen `addRenderableWidget`
  boundary. A fork must expose that screen-owned collection during init, plus
  callback/focus/narration integration for arbitrary widgets.
- `host/client_input.rs` provides owner-bound `is_down` and `consume_click`:
  the latter queues repeats only while no screen is open, and opening a screen
  clears the queue. `host/keys.rs` is for registry keys, not key mappings.
- `hooks/item_tooltip.rs`, `render_tooltip_gather_components.rs`,
  `render_tooltip_pre.rs`, `tooltip_component*.rs`, and `host/draw.rs`
  expose the narrower tooltip boundaries described below; arbitrary component
  factories and full crossbow/hidden tooltip coverage require fork support.
- Fabric `ScreenEvents.BEFORE_INIT` and NeoForge `ScreenEvent.Init.Pre` need a
  pre-initialization hook at the screen's init call, before its widgets are built;
  the pinned SDK's `screen_init_post` observes opening or rectangle changes at most
  once per frame and cannot provide this phase.
- `Screens.getButtons` / screen initialization widget editing needs a host boundary
  exposing the current screen's widget collection with insertion and removal at
  initialization. `ScreenView` supplies identity and bounds, not the widget list.
- Fabric `ClientLifecycleEvents.CLIENT_STOPPING` needs a hook before the integrated
  server stops. SDK `client_stopping` instead runs after the world is left and saved.

Client hooks including keyboard, mouse, screen pre-input, world render stages,
particle providers and fog exist in the pinned SDK. Their adapters and limitations
are documented in the support matrix; an SDK hook alone is not an adapter.

### Further client boundaries in the pinned SDK

- Fabric `WorldRenderEvents.AFTER_ENTITIES` needs a world render extraction/draw
  phase after entity and block-entity rendering. The SDK stages jump from
  `AfterOpaqueBlocks` (before entities) to `AfterTranslucentBlocks`; neither
  is that phase. `BLOCK_OUTLINE` can suppress the eligible default highlight via
  `block_highlight`, but custom outline drawing needs its draw context.
- Fabric `BlockRenderLayerMap.putBlock/putBlocks` needs an owner-accessible block
  render-layer registration applied when terrain models are baked and routed to
  solid/cutout/translucent passes. The SDK exposes model `render_type` data and
  terrain draw APIs, not an equivalent dynamic block-to-layer map.
- Fabric `ColorProviderRegistry.ITEM` dispatches `item_tint_source` but
  registration under a consumer's own namespace needs SDK delegation. The SDK validates the
  source id against the registering mod; Core API's own collection hook has
  Core API's identity, not its consumer's.
- `ScreenEvent.Opening.setNewScreen` needs SDK replacement ownership to be
  delegated to the actual consuming mod. `screen_opening` attributes
  `ModScreen` to the answering mod (Core API here), so the adapter only cancels.
- Fabric play-connection `INIT` needs a pre-join client play-handler creation
  phase with handler/connection context. The SDK login notification fires after
  player and level identity have been initialized; it cannot substitute for INIT.
- Fabric `ScreenKeyboardEvents.AFTER_KEY_PRESS`, `AFTER_KEY_RELEASE` and
  `AFTER_CHAR_TYPED` need a post-handler hook for both handled and unhandled
  input, retaining the original screen even if it closes. The SDK's matching
  post hooks only run for input no screen handled; those are exposed as the
  narrower NeoForge-shaped post events instead.
- NeoForge `ViewportEvent.ComputeCameraAngles` needs a single hook carrying
  mutable yaw, pitch and roll together after vanilla camera positioning. The SDK
  exposes `camera_pose` and then `camera_roll` as separate phases, exposed
  separately in Core API rather than pretending they are one event.

GeckoLib animation blending and event keyframes remain legitimate gaps, but their rank needs a separate open-license GeckoLib-dependent sample: this corpus contains no recognized GeckoLib markers. Similarly, a Mixin count of 14 motivates case-by-case phase analysis, not a blanket hook or generic injection facility.

## GUI: fork hooks and host boundaries needed

- `GuiGraphics.pose().scale` / rotation across ordinary draw calls needs an SDK
  GUI pose stack shared by text, items, sprites, clipping and tooltips. The pinned
  `DrawContext` has a shared translation stack; `GuiDraw::Push` can scale a
  single `gui_paint` command buffer but does not scale subsequent direct calls.
- Fabric `HudRenderCallback` needs a post-HUD, pre-screen callback respecting HUD
  visibility; SDK `gui_render_post` fires after the entire GUI, including screens,
  and still fires with F1. The adapter exposes that later phase explicitly.
- A generic `ClientTooltipComponent` factory for arbitrary payloads needs an SDK
  component registry independent of item identity. The SDK image component
  hooks are item-scoped Parts and carry the item stack; `gui_tooltip` accepts
  only text lines.
- A Java-style `Screen.init` hook before initialization and stable per-instance
  screen handles need SDK support at the screen's initialization call. The SDK
  `screen_init_post` observes an open or rectangle change at most once per frame.
  The SDK supplies buttons and text fields, but no `AbstractSliderButton`;
  Core API's slider uses existing draw/input hooks but cannot join `Widgets`
  focus and narration without an SDK slider/widget-extension boundary.
- Legacy `ItemProperties.register(item, property, getter)` and direct per-item
  item color registration need equivalent per-item bindings in the model resolver.
  The SDK instead has resource-defined named range/select/condition properties
  and item tint source types, which Core API exposes.

The pinned SDK's `horizon-assets/src/item_model/mod_properties.rs` checks that
registered range/select/tint ids are valid namespaced ids outside `minecraft:`
and unique; it does **not** associate the id with the registering mod. Its
callbacks are global. Therefore consumer-namespaced tint sources can be
registered through Core API; each consumer must use a unique id, and a collision
with a separate mod is only detectable by the SDK. The SDK's global value
callback does not report whether this library's registration was accepted:
an evaluator can still run for a colliding id registered by another mod.
# Fabric names: remaining boundaries

- Fabric attachments: SDK attachments use an explicit host/holder and one codec
  for storage/sync; recipient predicates and an independent network codec
  need further adaptation or SDK support.
- `HudElementRegistry.replace_element/remove_element` cancel through
  `gui_layer_pre`; the SDK retains the ordering slot, and replacement draws in
  pre rather than substituting the original registry callback.
- `DynamicRegistries.register/register_synced` use SDK datapack schemas and
  required-client sync, not arbitrary Java codecs; full codec parity needs an
  SDK extension.
- `ModelLoadingPlugin.register`: Java model loading/rewriting callbacks need
  an SDK model-load extension point; specialised model loaders are not equivalent.

# Model loading: fork hooks needed

Fabric `ModelLoadingPlugin` runs when the client model manager loads/reloads:
`add_models` adds model identifiers to its load set, while `modify_model_on_load`
can alter a model as it loads. The pinned SDK's
`crates/horizon-mod-vocab/src/hooks/register_model_loaders.rs` registers only
named loaders, and `hooks/bake_model_loader.rs` runs only for a model whose
JSON selects one of them; neither extends the model load set or intercepts
arbitrary models. Add reload-phase discovery/enqueue and model-load mutation
hooks to expose those APIs without pretending a loader is equivalent.

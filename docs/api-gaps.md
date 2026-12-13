# Java mod API gaps: survey and priorities

Survey date: 2026-12-13. This is an engineering shortlist, not a representative popularity study or a Java compatibility promise. Compare the exact, scenario-scoped statuses in [java-porting.md](java-porting.md); SDK hooks and Core API adapters are different layers.

## Method and limitations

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
| Curios: `CuriosApi`, `ICurioItem`, `ICurio`, `SlotContext`, `CuriosCapability` | 4 | `curios` callbacks build only; no accessory storage provider. | Fork slot host boundary is prospective, then library provider and lifecycle. |
| Trinkets: `TrinketsApi`, `TrinketItem`, `TrinketComponent` | 3 | Pure definitions/merge tested without game; no inventory host adapter. | Fork slot host boundary is prospective, then library inventory integration. |
| GeckoLib: `GeoEntity`, `GeoItem`, `GeoArmorRenderer`, `GeoEntityRenderer`, `GeoItemRenderer`, `GeoModel`, `GeoAnimatable`, `AnimatableInstanceCache`, `GeckoLibUtil` | 0 | Bedrock model/animation helpers and a controller exist; scoped fixtures verified, not full GeckoLib parity. | Do not infer ecosystem demand from 0/15; separately sample GeckoLib users. Native entity blocker above still applies. |

The prospective `feature/mod-inventory-slots`, `feature/render-state-data` and `feature/camera-detached` branches of `zoof-cmd/horizon` are **not** capabilities of the pinned SDK. Recheck merge and version before relying on them.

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

## Recommended next ten tasks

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

Order combines measured marker frequency with engineering impact and dependencies; it is not a strict frequency sort. Estimates are relative engineering size, not calendar commitments: **S** = one narrow adapter/test, **M** = several related contracts/tests, **L** = cross-layer work or unresolved engine dependency. No estimate assumes an existing game test proves broader parity.

1. **Accessory inventory provider — L, fork + library.** Curios 4 and Trinkets 3 (overlap possible): establish slot storage, placement/pickup, persistence and lifecycle; use candidate fork branch only after it lands in the pinned SDK. Wire existing pure definitions and equip callbacks; test real equipment and reload.
2. **Native-owned entity rendering — L, fork + library validation.** Renderer markers 13; resolve/verify #21564 before promising custom mobs. Test a native entity rather than extrapolating from the vanilla pig; document the exact fix and SDK version.
3. **Registration adapters — M, library; investigate host gaps.** Registry markers 15. Inventory supported registry types and provide typed mappings with duplicate/error handling; avoid claiming one generic catalog registers engine content.
4. **Data components — M, library if SDK contract suffices.** Markers 10; inspect `component_types` and expose registration, typed access and persistence with round-trip tests; request fork work only for identified missing operations.
5. **Interaction and entity use — M, library; investigate phase gaps.** Interaction markers 10. Map `entity_interact` and item/block hooks to explicit side, pass/fail and cancellation contracts; test both sides and fallback behavior.
6. **Attachments across lifecycle — M, primarily library.** Markers 7. Expand beyond one player-login counter to death/clone, holders and tracker synchronization; check SDK store and `player_clone`/`player_start_tracking` contracts first.
7. **Renderer/model adapters and render state — M–L, library; fork if required.** Markers 13. Build reusable model/renderer wiring and test registration; investigate layer definitions and per-entity state. Candidate render-state branch is not pinned; separate from task 2's blocker.
8. **Network registration and lifecycle — M, library; investigate SDK gaps.** Markers 13. Extend typed play examples to direction, connection lifecycle and invalid payload tests, then evaluate configuration protocols without assuming SDK support.
9. **Menus and item storage — M–L, primarily library.** Menus 9, storage 6. Generalize beyond entity-bound cow menu; add handler discovery and transaction tests, checking screen registration and provider boundaries before requesting fork hooks.
10. **Targeted event adapters and reload — M, library where hooks match.** Ticks 11, reload 8; exact particle registration 4 and several sleep/loot/clone events 2 each. Prioritize client reload and concrete sleep/loot/particle use cases; inspect each SDK phase and add a fork hook only for a demonstrated missing semantic.

GeckoLib animation blending and event keyframes remain legitimate gaps, but their rank needs a separate open-license GeckoLib-dependent sample: this corpus contains no recognized GeckoLib markers. Similarly, a Mixin count of 14 motivates case-by-case phase analysis, not a blanket hook or generic injection facility.

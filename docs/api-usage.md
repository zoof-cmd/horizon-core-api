# Java API usage: code-search survey

Survey: 2026-12-13. This is a discovery aid, not an estimate of the number of mods or a Java compatibility guarantee. For scenario details see [java-porting.md](java-porting.md), [api-gaps.md](api-gaps.md), and `mod/src/pure/support.rs`; source takes precedence where the documents lag.

## Method

GitHub code search REST `GET /search/code`, `q=<name> language:java`, `per_page=1`; the table records `total_count`, the estimated number of matching **files**, not projects, users, or calls. Forty Fabric markers came from the existing `/tmp/api-counts.json` (described as 50 in the request, but it contains 40); the others were searched for this survey. Quoted dotted names are exact phrase queries. Queries otherwise search bare names, including imports, declarations, comments and unrelated projects. Indexed copies and eligible forks can inflate counts; GitHub does not necessarily index every fork. Search coverage, versions and results change, and counts are approximate. Ordering is more useful than absolute numbers, but even ordering is unreliable for ambiguous names. Counts for overlapping names are not additive.

In particular `AutoConfig`, `ModConfig`, `InputEvent`, `RegisterEvent`, `ComponentRegistry`, `AttachmentType`, `DynamicRegistries`, `ScreenEvent` and `GeoEntity` are not unique to the intended Minecraft API. `ComponentRegistry` is **not** a Cardinal Components-specific measurement; `GeoEntity` can match unrelated projects. Minecraft source copies also inflate counts. Other names can collide too. Treat these as weak lexical signals, not proven usage of that API. The extra markers were chosen from the already surveyed mod corpus in [api-gaps.md](api-gaps.md), not inferred from download rankings.

**Status** describes the closest Core API implementation, not full parity: `game-verified` means only the named fixture; `builds only` includes partial adapters, stubs and game-free code; `нет` means no corresponding Core API adapter identified. `SDK` alone is not library coverage. **Fork**: `нет` means the indicated narrow path already has a pinned SDK boundary; `да` means a documented missing boundary; `проверить` means inspect exact phase, arguments and SDK before deciding. Even `game-verified` rows may need additional fork work for full Java semantics.

| API marker | Files | Core API / scope | Fork |
| --- | ---: | --- | --- |
| `AutoConfig` | 3,129,344 | нет; ambiguous | проверить |
| `InputEvent` | 176,640 | нет; ambiguous | проверить |
| `RegisterEvent` | 169,472 | builds only: component-types subset, `components` | проверить |
| `ModConfig` | 111,488 | нет; ambiguous | проверить |
| `DeferredRegister` | 98,176 | builds only: pure catalog, not host registration | проверить |
| `PlayerInteractEvent` | 86,784 | builds only: entity and left-click-block subsets | проверить |
| `RegistryObject` | 73,216 | builds only: pure catalog only | проверить |
| `FabricLoader` | 44,480 | нет; loader services differ | проверить |
| `DataComponentType` | 42,048 | builds only: NBT descriptors and explicit patch; defaults absent | проверить |
| `ServerTickEvent` | 38,336 | game-verified: post only | нет |
| `DeferredHolder` | 34,016 | builds only: pure catalog only | проверить |
| `ComponentRegistry` | 31,424 | нет: Cardinal Components adapter; ambiguous | проверить |
| `AttachmentType` | 31,040 | game-verified: player login counter survives restart | проверить |
| `FMLCommonSetupEvent` | 29,216 | нет: Java setup lifecycle | проверить |
| `FMLClientSetupEvent` | 29,120 | нет: Java setup lifecycle | проверить |
| `GeoEntity` | 28,512 | game-verified: pig model/controller fixtures, not GeoEntity parity | проверить |
| `PlayerTickEvent` | 24,896 | нет: player-specific tick | проверить |
| `ScreenEvent` | 24,896 | builds only: screen post-render subset | проверить |
| `ClientTickEvents` | 23,808 | game-verified: end tick; start builds only | нет |
| `ClientPlayNetworking` | 19,072 | game-verified: typed play ping/pong via `network`; other phases builds only | проверить |
| `ServerPlayNetworking` | 18,880 | game-verified: typed play ping/pong via `network` | проверить |
| `ModConfigSpec` | 18,400 | нет: config schema | проверить |
| `ServerStartingEvent` | 16,992 | builds only: NeoForge adapter; Fabric lifecycle fixture verified | нет |
| `ItemStorage` | 16,256 | game-verified: two-chest transfer; provider discovery absent | проверить |
| `ForgeConfigSpec` | 16,160 | нет: config schema | проверить |
| `RegisterCommandsEvent` | 15,488 | нет: command registration adapter | проверить |
| `EntityRenderersEvent` | 14,944 | game-verified: vanilla pig renderer, not native-owned types | да: native-owned renderer blocker #21564 |
| `CommandRegistrationCallback` | 14,464 | нет: command registration adapter | проверить |
| `LivingDeathEvent` | 13,984 | нет: death adapter | проверить |
| `ServerTickEvents` | 12,736 | game-verified: end; start builds only | нет |
| `ServerLifecycleEvents` | 11,824 | game-verified: integrated-server lifecycle | нет |
| `BuildCreativeModeTabContentsEvent` | 11,296 | нет: creative tab adapter | проверить |
| `RenderLevelStageEvent` | 11,168 | нет: world render stages | проверить |
| `RegisterPayloadHandlersEvent` | 11,152 | game-verified: typed play ping/pong via `network` | проверить |
| `GeoItem` | 10,384 | нет: item animation/render adapter | проверить |
| `LivingDamageEvent` | 9,712 | game-verified: pre/post damage, narrow host | нет |
| `EntityJoinLevelEvent` | 8,656 | нет: join-level adapter | проверить |
| `BlockEvent.BreakEvent` | 8,400 | builds only: pre-destruction adapter | проверить: earlier phase/context |
| `RegisterCapabilitiesEvent` | 8,384 | builds only: transfer helper, no general provider registration | проверить |
| `ServerPlayConnectionEvents` | 8,320 | game-verified: join; disconnect builds only | нет |
| `RegisterKeyMappingsEvent` | 8,240 | нет: key mapping adapter | проверить |
| `PayloadTypeRegistry` | 7,968 | game-verified: typed play ping/pong via `network` | проверить |
| `EntityAttributeCreationEvent` | 7,840 | нет: attribute registration adapter | проверить |
| `ItemTooltipEvent` | 7,712 | game-verified: diamond tooltip line | нет |
| `ModMenuApi` | 7,488 | нет: mod-menu/config integration | проверить |
| `BiomeModifier` | 7,280 | нет: biome modifier adapter | проверить |
| `CuriosApi` | 6,800 | builds only: callbacks, no accessory storage provider | да: prospective slot host boundary |
| `KeyBindingHelper` | 6,672 | нет: key mapping adapter | проверить |
| `ArmorRenderer` | 6,464 | нет: armor renderer adapter | проверить |
| `LivingIncomingDamageEvent` | 6,072 | нет: incoming phase; later damage pre is not equivalent | проверить |
| `ScreenEvents` | 5,968 | builds only: screen post-render subset | проверить |
| `LevelTickEvent` | 5,872 | нет: level-specific tick | проверить |
| `EntityRendererRegistry` | 5,680 | game-verified: vanilla pig renderer, not native-owned types | да: #21564 |
| `ItemGroupEvents` | 5,648 | нет: creative tab adapter | проверить |
| `HudRenderCallback` | 5,544 | game-verified: registered HUD text, not all HUD phases | проверить |
| `IGlobalLootModifier` | 5,528 | нет: global loot modifier adapter | проверить |
| `ExplosionEvent` | 4,568 | нет | проверить |
| `PlayerEvent.Clone` | 4,488 | нет: clone adapter; attachment death copy builds only | проверить |
| `LivingDropsEvent` | 4,456 | нет | проверить |
| `HudElementRegistry` | 4,344 | game-verified: registered HUD text, ordering parity unverified | проверить |
| `ClientLifecycleEvents` | 4,256 | нет: client lifecycle | проверить |
| `ViewportEvent` | 4,248 | нет: viewport/camera adapter | проверить |
| `RegisterMenuScreensEvent` | 4,176 | game-verified: cow menu; screen registration is SDK/consumer | проверить |
| `RegisterParticleProvidersEvent` | 4,120 | нет: library adapter; SDK hook named in api-gaps | проверить |
| `RegisterColorHandlersEvent` | 4,064 | нет | проверить |
| `AddReloadListenerEvent` | 4,016 | game-verified: server reload via `resources` | нет |
| `RenderPlayerEvent` | 3,976 | нет: player render phases | проверить |
| `UseBlockCallback` | 3,892 | builds only: `interaction::RIGHT_CLICK_BLOCK` | нет |
| `WorldRenderEvents` | 3,888 | нет: world render phases | проверить |
| `BlockEvent.EntityPlaceEvent` | 3,880 | нет | проверить |
| `BlockRenderLayerMap` | 3,832 | нет | проверить |
| `ServerLivingEntityEvents` | 3,820 | нет: family not covered by damage alone | проверить |
| `BiomeModifications` | 3,720 | нет | проверить |
| `DynamicRegistries` | 3,576 | нет: dynamic registry adapter; ambiguous | проверить |
| `RegisterClientReloadListenersEvent` | 3,512 | нет: client adapter; SDK hook named in api-gaps | проверить |
| `RegisterGuiLayersEvent` | 3,420 | game-verified: registered HUD text | нет |
| `LivingEntityUseItemEvent` | 3,272 | нет | проверить |
| `ResourceManagerHelper` | 3,192 | game-verified: server reload; client path not covered | проверить |
| `FabricDefaultAttributeRegistry` | 3,176 | нет: attribute registration adapter | проверить |
| `FabricBlockEntityTypeBuilder` | 3,144 | нет: Java builder | проверить |
| `PlayerBlockBreakEvents` | 3,104 | builds only: BEFORE; AFTER/CANCELED are stubs | да: confirmed outcome hooks |
| `AttachmentRegistry` | 3,016 | game-verified: player login counter survives restart | проверить |
| `LivingFallEvent` | 2,900 | нет | проверить |
| `MobEffectEvent` | 2,720 | нет | проверить |
| `ServerPlayerEvents` | 2,548 | нет: full family; login is a different event | проверить |
| `ProjectileImpactEvent` | 2,512 | нет | проверить |
| `OnDatapackSyncEvent` | 2,512 | нет: datapack sync adapter | проверить |
| `EntityModelLayerRegistry` | 2,356 | нет: model-layer registration adapter | проверить |
| `ServerEntityEvents` | 2,308 | нет: full entity lifecycle family | проверить |
| `LivingJumpEvent` | 2,212 | нет | проверить |
| `UseItemCallback` | 2,172 | builds only: `interaction::RIGHT_CLICK_ITEM` | нет |
| `ClientReceiveMessageEvents` | 2,168 | нет | проверить |
| `TagsUpdatedEvent` | 2,100 | нет | проверить |
| `LootTableEvents` | 2,096 | нет: loot-table adapter | проверить |
| `UseEntityCallback` | 2,052 | builds only: `interaction::USE_ENTITY`; FAIL can fall through | да: stop interaction on FAIL |
| `FuelRegistry` | 1,964 | нет | проверить |
| `LootTableLoadEvent` | 1,960 | нет: SDK hook named in api-gaps | проверить |
| `VillagerTradesEvent` | 1,928 | нет | проверить |
| `FabricEntityTypeBuilder` | 1,880 | нет: Java builder | проверить |
| `AttackEntityCallback` | 1,864 | game-verified: attack cancellation | нет |
| `ItemTooltipCallback` | 1,764 | game-verified: diamond tooltip via `client::ITEM_TOOLTIP` | нет |
| `ColorProviderRegistry` | 1,680 | нет | проверить |
| `ClientChatEvent` | 1,630 | нет | проверить |
| `DataMapType` | 1,592 | нет | проверить |
| `HandledScreens` | 1,590 | game-verified: cow menu; consumer registers screen | проверить |
| `LivingEquipmentChangeEvent` | 1,588 | нет | проверить |
| `AttackBlockCallback` | 1,534 | builds only: server dig-start, partial semantics | проверить |
| `TrinketsApi` | 1,496 | builds only: pure definitions, no accessory inventory | да: prospective slot host boundary |
| `AnvilUpdateEvent` | 1,492 | нет | проверить |
| `CriticalHitEvent` | 1,470 | нет | проверить |
| `RenderGuiLayerEvent` | 1,416 | game-verified: registered HUD text; other layers not established | проверить |
| `ParticleFactoryRegistry` | 1,414 | нет: library adapter | проверить |
| `MidnightConfig` | 1,306 | нет | проверить |
| `ModelLoadingPlugin` | 1,304 | нет | проверить |
| `ExtendedScreenHandlerType` | 1,220 | game-verified: cow entity menu with extra data, not general parity | проверить |
| `ServerMessageEvents` | 1,126 | нет | проверить |
| `PlayerXpEvent` | 1,058 | нет | проверить |
| `FlammableBlockRegistry` | 1,038 | нет | проверить |
| `ComputeFovModifierEvent` | 984 | нет | проверить |
| `BlockEntityRendererFactories` | 891 | нет: block-entity renderer adapter | проверить |
| `ScreenKeyboardEvents` | 866 | нет | проверить |
| `ServerWorldEvents` | 766 | нет | проверить |
| `TradeOfferHelper` | 662 | нет | проверить |
| `StrippableBlockRegistry` | 629 | нет | проверить |
| `LivingEntityFeatureRendererRegistrationCallback` | 548 | нет | проверить |
| `LivingEvent.LivingVisibilityEvent` | 424 | нет | проверить |
| `CompostingChanceRegistry` | 420 | нет | проверить |
| `EntityTrackingEvents` | 409 | нет: tracking adapter | проверить |
| `RegisterRenderStateModifiersEvent` | 371 | нет: candidate branch not pinned | да: render-state data boundary |
| `ItemStackedOnOtherEvent` | 370 | нет | проверить |
| `EntitySleepEvents` | 347 | нет: SDK sleep hooks named in api-gaps | проверить |

## Next 15 uncovered or materially partial tasks

Ordered by actionability and estimated impact, informed by counts but not blindly sorted; generic names and overlapping APIs do not determine priority. S = one narrow adapter and tests, M = several contracts/tests, L = cross-layer or unresolved host boundary. Fork decisions marked investigate require contract inspection before implementation.

1. **Typed registration** — L; `DeferredRegister`, `RegistryObject`, `DeferredHolder`, `RegisterEvent`: bridge actual registry types, not just catalog; investigate host phases.
2. **Player and level ticks** — M; `PlayerTickEvent`, `LevelTickEvent`: match side, object and pre/post phase; investigate SDK hooks.
3. **Config schema and persistence** — M; `ModConfigSpec`, `ForgeConfigSpec`, `MidnightConfig`: typed defaults, validation, persistence; investigate host config location. Ignore ambiguous `AutoConfig` ranking.
4. **Commands** — M; `RegisterCommandsEvent`, `CommandRegistrationCallback`: registration, permissions, execution and reload; inspect SDK boundary.
5. **Native entity renderers** — L; `EntityRenderersEvent`, `EntityRendererRegistry`: resolve fork #21564 and test a native-owned entity.
6. **Death and drops** — M; `LivingDeathEvent`, `LivingDropsEvent`: inspect distinct phases, mutability and cancellation; investigate host hooks.
7. **Creative tabs** — M; `BuildCreativeModeTabContentsEvent`, `ItemGroupEvents`: registration and ordering; inspect host support.
8. **World rendering** — L; `RenderLevelStageEvent`, `WorldRenderEvents`: exact render phases, draw context and side; investigate SDK.
9. **Entity join and lifecycle** — M; `EntityJoinLevelEvent`, `ServerEntityEvents`: identify and test add/remove phases; inspect hooks.
10. **Capability provider registration** — L; `RegisterCapabilitiesEvent`, `ItemStorage`: provider discovery, lifetime and transactions beyond existing chest transfer; investigate SDK.
11. **Key mappings** — M; `RegisterKeyMappingsEvent`, `KeyBindingHelper`: registration, input contexts and rebinding; inspect host boundary.
12. **Entity attributes** — M; `EntityAttributeCreationEvent`, `FabricDefaultAttributeRegistry`: typed definitions and registration; inspect host boundary.
13. **Incoming damage** — M; `LivingIncomingDamageEvent`: distinct earlier phase, cancellation and source; don't substitute verified later damage pre; inspect SDK.
14. **Biome modifications** — L; `BiomeModifier`, `BiomeModifications`: data-driven ordering and registry lifecycle; inspect SDK and datapack integration.
15. **Accessories** — L; `CuriosApi`, `TrinketsApi`: fork slot boundary first, then inventory, placement, persistence and equip callbacks; candidate branch is not pinned.

Additional high-impact gaps such as attachments across clone/tracking, data-component defaults, screen phases, network configuration and player interaction semantics remain partial despite a narrow verified fixture. Reprioritize against concrete target mods rather than assuming equal difficulty or distinct users from these counts.

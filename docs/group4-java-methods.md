# Группа 4: инвентаризация методов Java

Автоматическая инвентаризация объявленных непосредственно в классах public-методов
и protected override; конструкторы, вложенные классы и унаследованные методы не включены.
Совпадение имени не доказывает перенос: все строки ниже требуют ручной проверки
поведения и игровой интеграции. Перегрузки приведены отдельно.

| Класс | Метод Java | Статус |
|---|---|---|
| `structurize.items.ItemBuildTool` | `useOn(final UseOnContext context)` (стр. 32) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.items.ItemBuildTool` | `use(final Level worldIn, final Player playerIn, final InteractionHand handIn)` (стр. 42) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.items.ItemBuildTool` | `getCraftingRemainingItem(final ItemStack itemStack)` (стр. 55) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.items.ItemBuildTool` | `hasCraftingRemainingItem(final ItemStack itemStack)` (стр. 66) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `confirmClicked()` (стр. 194) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `onOpened()` (стр. 266) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `cancelClicked()` (стр. 290) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `hideOtherGuiForPlacement()` (стр. 304) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `handlePlacement(final BuildToolPlacementMessage.HandlerType type, final String id)` (стр. 319) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `onUpdate()` (стр. 340) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `settingsClicked()` (стр. 456) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `updateFolders(final List<StructurePacks.Category> inputCategories, final String prevCat)` (стр. 484) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `updateBlueprints(final List<Blueprint> inputBluePrints, final String depth)` (стр. 569) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `updateAlternatives(final Map<String, List<Blueprint>> bluePrintMapping, final String depth)` (стр. 701) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `updateLevels(final List<Blueprint> blueprints, final String depth, final boolean hasAlternatives)` (стр. 746) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.client.gui.WindowExtendedBuildTool` | `onButtonClicked(final Button button)` (стр. 943) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.network.messages.BuildToolPlacementMessage` | `toBytes(final FriendlyByteBuf buf)` (стр. 124) | TODO(Port) группа 4; совпадение имени: `examples/ports/domum_ornamentum/src/structurize-blueprint/src/lib.rs` |
| `structurize.network.messages.BuildToolPlacementMessage` | `getExecutionSide()` (стр. 138) | TODO(Port) группа 4; совпадений имени нет |
| `structurize.network.messages.BuildToolPlacementMessage` | `onExecute(final NetworkEvent.Context ctxIn, final boolean isLogicalServer)` (стр. 144) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.placementhandlers.main.SurvivalHandler` | `getId()` (стр. 57) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.placementhandlers.main.SurvivalHandler` | `getDisplayName()` (стр. 63) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.placementhandlers.main.SurvivalHandler` | `canHandle(final Blueprint blueprint, final ClientLevel clientLevel, final Player player, final BlockPos blockPos, final PlacementSettings placementSettings)` (стр. 70) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.placementhandlers.main.SurvivalHandler` | `handle(final Blueprint blueprint, final String packName, final String blueprintPath, final boolean clientPack, final Level world, final Player player, final BlockPos blockPos, final PlacementSettings placementSettings)` (стр. 82) | TODO(Port) группа 4; совпадение имени: `examples/ports/structurize/src/structurize-placement/src/handlers.rs` |
| `minecolonies.api.util.CreativeBuildingStructureHandler` | `triggerSuccess(final BlockPos pos, final List<ItemStack> list, final boolean placement)` (стр. 95) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.util.CreativeBuildingStructureHandler` | `isStackFree(@Nullable final ItemStack itemStack)` (стр. 132) | TODO(Port) группа 4; совпадение имени: `examples/ports/structurize/src/structurize-placement/src/colony.rs` |
| `minecolonies.api.util.CreativeBuildingStructureHandler` | `loadAndPlaceStructureWithRotation(final Level worldObj, @NotNull final Future<Blueprint> future, @NotNull final BlockPos pos, final Rotation rotation, @NotNull final Mirror mirror, final boolean fancyPlacement, @Nullable final ServerPlayer player)` (стр. 152) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.util.CreativeBuildingStructureHandler` | `onCompletion()` (стр. 177) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.blocks.AbstractBlockHut` | `onBlockPlacedByBuildTool(@NotNull final Level worldIn, @NotNull final BlockPos pos, final BlockState state, final LivingEntity placer, final ItemStack stack, final boolean mirror, final String style, final String blueprintPath)` (стр. 103) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.blocks.AbstractBlockHut` | `isVisible(@Nullable final CompoundTag beData)` (стр. 125) | TODO(Port) группа 4; совпадение имени: `examples/ports/blockui/src/blockui/src/layout.rs` |
| `minecolonies.api.blocks.AbstractBlockHut` | `getRequirements(final ClientLevel level, final BlockPos pos, final LocalPlayer player)` (стр. 133) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.blocks.AbstractBlockHut` | `areRequirementsMet(final ClientLevel level, final BlockPos pos, final LocalPlayer player)` (стр. 166) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.blocks.AbstractBlockHut` | `getDesc()` (стр. 176) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.blocks.AbstractBlockHut` | `getBlueprintDisplayName()` (стр. 185) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.blocks.AbstractBlockHut` | `getLevel(final CompoundTag beData)` (стр. 191) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.blocks.AbstractBlockHut` | `getStructureHandler(final Level level, final BlockPos blockPos, final Blueprint blueprint, final PlacementSettings placementSettings, final boolean b)` (стр. 210) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.blocks.AbstractBlockHut` | `setup(final ServerPlayer player, final Level world, final BlockPos pos, final Blueprint blueprint, final PlacementSettings settings, final boolean fancyPlacement, final String pack, final String path)` (стр. 216) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/colony.rs` |
| `minecolonies.api.blocks.AbstractBlockHut` | `getBlueprintName()` (стр. 345) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.blocks.AbstractBlockHut` | `registerBlockItem(final IForgeRegistry<Item> registry, final Item.Properties properties)` (стр. 351) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.blocks.AbstractBlockHut` | `canRightClickWithoutPermissions()` (стр. 360) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.api.blocks.AbstractBlockHut` | `canPlaceAt(final BlockPos pos, final Player player)` (стр. 372) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `read(@NotNull final CompoundTag compound)` (стр. 129) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/block_entities.rs` |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `write(@NotNull final CompoundTag compound)` (стр. 249) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/block_entities.rs` |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `clearDirty()` (стр. 275) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `sendPackets(final Set<ServerPlayer> closeSubscribers, final Set<ServerPlayer> newSubscribers)` (стр. 283) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `onColonyTick(final IColony colony)` (стр. 292) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `clearPendingPrestigeCalc(final IBuilding building)` (стр. 315) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getColonyPrestige()` (стр. 321) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `markBuildingsDirty()` (стр. 332) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `cleanUpBuildings(@NotNull final IColony colony)` (стр. 338) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getLeisureSites()` (стр. 380) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getRandomLeisureSite()` (стр. 386) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `addLeisureSite(final BlockPos pos)` (стр. 440) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `removeLeisureSite(final BlockPos pos)` (стр. 452) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getClosestWarehouseInColony(final BlockPos pos)` (стр. 465) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `keepChunkColonyLoaded(final LevelChunk chunk)` (стр. 486) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getHouseWithSpareBed()` (стр. 493) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getBuildings()` (стр. 515) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getTownHall()` (стр. 522) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getMysticalSiteMaxBuildingLevel()` (стр. 528) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `hasWarehouse()` (стр. 545) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `hasMysticalSite()` (стр. 551) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `hasTownHall()` (стр. 557) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `addNewBuilding(@NotNull final AbstractTileEntityColonyBuilding tileEntity, final Level world)` (стр. 563) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `removeBuilding(@NotNull final IBuilding building, final Set<ServerPlayer> subscribers)` (стр. 623) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `hasGuardBuildingNear(final IBuilding building)` (стр. 690) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `guardBuildingChangedAt(final IBuilding guardBuilding, final int newLevel)` (стр. 713) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `setTownHall(@Nullable final ITownHall building)` (стр. 727) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getWareHouses()` (стр. 733) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `removeWareHouse(final IWareHouse wareHouse)` (стр. 739) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getMysticalSites()` (стр. 745) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `removeMysticalSite(final IMysticalSite mysticalSite)` (стр. 751) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `markBuildingExtensionsDirty()` (стр. 757) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `canPlaceAt(final Block block, final BlockPos pos, final Player player)` (стр. 837) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `onBuildingUpgradeComplete(@Nullable final IBuilding building, final int level)` (стр. 848) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getBuildingExtensions(Predicate<IBuildingExtension> matcher)` (стр. 860) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getMatchingBuildingExtension(Predicate<IBuildingExtension> matcher)` (стр. 868) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `addBuildingExtension(IBuildingExtension extension)` (стр. 876) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `removeBuildingExtension(Predicate<IBuildingExtension> matcher)` (стр. 887) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getMatchingBuildingExtension(final IBuildingExtension.ExtensionId extensionId)` (стр. 899) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `addBuildingExtensionIfMissing(final BuildingExtensionRegistries.BuildingExtensionEntry buildingExtensionEntry, final BlockPos pos, final Player player)` (стр. 905) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | `getColony()` (стр. 915) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getColonyId()` (стр. 150) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getColony()` (стр. 161) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getPosition()` (стр. 215) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getPositionOfChestWithItemStack(@NotNull final Predicate<ItemStack> itemStackSelectionPredicate)` (стр. 228) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `setColony(final IColony c)` (стр. 263) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `setChanged()` (стр. 271) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getUpdatePacket()` (стр. 281) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getUpdateTag()` (стр. 288) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `handleUpdateTag(final CompoundTag tag)` (стр. 294) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `onDataPacket(final Connection net, final ClientboundBlockEntityDataPacket packet)` (стр. 300) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `onLoad()` (стр. 308) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getBuilding()` (стр. 322) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `setBuilding(final IBuilding b)` (стр. 337) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getDisplayName()` (стр. 344) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getBuildingView()` (стр. 355) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `load(@NotNull final CompoundTag compound)` (стр. 362) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-research/src/local.rs` |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `saveAdditional(@NotNull final CompoundTag compound)` (стр. 439) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `tick()` (стр. 453) | TODO(Port) группа 4; совпадение имени: `examples/ports/blockui/src/runtime.rs` |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `isUsableByPlayer(@NotNull final Player player)` (стр. 527) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `hasAccessPermission(final Player player)` (стр. 539) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `setMirror(final boolean mirror)` (стр. 551) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `isMirrored()` (стр. 562) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getStructurePack()` (стр. 573) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `setStructurePack(final StructurePackMeta style)` (стр. 583) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `setBlueprintPath(final String path)` (стр. 589) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `setPackName(final String packName)` (стр. 595) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getPackName()` (стр. 601) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getBlueprintPath()` (стр. 607) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getBuildingName()` (стр. 613) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `updateBlockState()` (стр. 623) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `getCapability(@NotNull final Capability<T> capability, @Nullable final Direction side)` (стр. 630) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `createMenu(final int id, @NotNull final Inventory inv, @NotNull final Player player)` (стр. 672) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | `reactivate()` (стр. 681) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `hashCode()` (стр. 124) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `equals(final Object o)` (стр. 130) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `isDeconstructed()` (стр. 136) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `setDeconstructed()` (стр. 142) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `getBlueprintPath()` (стр. 148) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `setBlueprintPath(final String path)` (стр. 154) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `serializeNBT()` (стр. 163) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `deserializeNBT(final CompoundTag compound)` (стр. 189) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `getColony()` (стр. 255) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `getPosition()` (стр. 261) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `setCorners(final BlockPos pos1, final BlockPos pos2)` (стр. 267) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `getCorners()` (стр. 274) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `getID()` (стр. 290) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `getParent()` (стр. 297) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `hasParent()` (стр. 303) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `setParent(final BlockPos pos)` (стр. 309) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `getChildren()` (стр. 324) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `getRotation()` (стр. 333) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `safeUpdateTEDataFromSchematic()` (стр. 345) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `onColonyTick(final IColony colony)` (стр. 376) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `asyncPrestigeRecalc()` (стр. 408) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `getStructurePack()` (стр. 449) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `setStructurePack(final String pack)` (стр. 465) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `getBuildingLevel()` (стр. 474) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `setBuildingLevel(final int level)` (стр. 480) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `setIsMirrored(final boolean isMirrored)` (стр. 493) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `isMirrored()` (стр. 499) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `isInBuilding(@NotNull final BlockPos positionVec)` (стр. 505) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `upgradeBuildingLevelToSchematicData()` (стр. 524) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `onUpgradeSchematicTo(final String oldSchematic, final String newSchematic, final IBlueprintDataProviderBE blueprintDataProvider)` (стр. 569) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `getBuildingType()` (стр. 575) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | `setBuildingType(final BuildingEntry buildingType)` (стр. 581) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getModules()` (стр. 178) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getClassType()` (стр. 185) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `hasModule(final BuildingEntry.ModuleProducer<?, ?> producer)` (стр. 191) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getModule(final BuildingEntry.ModuleProducer<M,V> producer)` (стр. 197) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getModule(final int id)` (стр. 203) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `registerModule(@NotNull final IBuildingModule module)` (стр. 209) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getCustomName()` (стр. 227) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getBuildingDisplayName()` (стр. 240) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `onWakeUp()` (стр. 253) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/population.rs` |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `onCleanUp(final ICitizenData citizen)` (стр. 262) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `onRestart(final ICitizenData citizen)` (стр. 273) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `onPlayerEnterBuilding(final Player player)` (стр. 283) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `onPlayerEnterNearby(final Player player)` (стр. 289) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `onPlacement()` (стр. 306) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `isMatchingBlock(@NotNull final Block block)` (стр. 321) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `deserializeNBT(final CompoundTag compound)` (стр. 327) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `serializeNBT()` (стр. 369) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `destroy()` (стр. 400) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `onDestroyed()` (стр. 417) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `canDeconstruct()` (стр. 522) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `canBeBuiltByBuilder(final int newLevel)` (стр. 533) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `markDirty()` (стр. 539) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `isDirty()` (стр. 549) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `clearDirty()` (стр. 562) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `processOfflineTime(final long time)` (стр. 572) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `isPendingConstruction()` (стр. 583) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `removeWorkOrder()` (стр. 609) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getAllAssignedCitizen()` (стр. 636) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getClaimRadius(final int newLevel)` (стр. 653) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `serializeToView(@NotNull final FriendlyByteBuf buf, final boolean fullSync)` (стр. 675) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `onColonyTick(final IColony colony)` (стр. 734) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `setCustomBuildingName(final String name)` (стр. 746) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `canBeGathered()` (стр. 771) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `requestUpgrade(final Player player, final BlockPos builder)` (стр. 783) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `requestRemoval(final Player player, final BlockPos builder)` (стр. 817) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `pickUp(final Player player)` (стр. 830) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `requestRepair(final BlockPos builder)` (стр. 860) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `isBuilt()` (стр. 874) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `deconstruct()` (стр. 883) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getTileEntity()` (стр. 899) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `onUpgradeComplete(@Nullable final Blueprint blueprint, final int newLevel)` (стр. 939) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `calculatePrestige(final Blueprint blueprint)` (стр. 978) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `calculateCorners()` (стр. 993) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `isGuardBuildingNear()` (стр. 1030) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `resetGuardBuildingNear()` (стр. 1041) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `buildingRequiresCertainAmountOfItem(final ItemStack stack, final List<ItemStorage> localAlreadyKept, final boolean inventory, final JobEntry jobEntry)` (стр. 1049) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getRequiredItemsAndAmount()` (стр. 1101) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getPrestige()` (стр. 1147) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getMaxBuildingLevel()` (стр. 1153) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getHandlers()` (стр. 1159) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getSetting(@NotNull final ISettingKey<T> key)` (стр. 1183) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getSettingValueOrDefault(@NotNull final ISettingKey<T> key, @NotNull final S def)` (стр. 1189) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getCraftingModuleForRecipe(final IToken<?> token)` (стр. 1201) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `forceTransferStack(final ItemStack stack, final Level world)` (стр. 1232) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `isItemStackInRequest(@Nullable final ItemStack stack)` (стр. 1266) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getOpenRequestsByRequestableType()` (стр. 1336) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `createRequest(@NotNull final ICitizenData citizenData, @NotNull final R requested, final boolean async)` (стр. 1366) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `createRequest(@NotNull final R requested, final boolean async)` (стр. 1401) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `registerBlockPosition(@NotNull final BlockState blockState, @NotNull final BlockPos pos, @NotNull final Level world)` (стр. 1414) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `hasWorkerOpenRequests(final int citizenId)` (стр. 1445) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getOpenRequests(final int citizenId)` (стр. 1451) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `hasWorkerOpenRequestsFiltered(final int citizenId, @NotNull final Predicate<IRequest<?>> selectionPredicate)` (стр. 1474) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `hasOpenSyncRequest(@NotNull final ICitizenData citizen)` (стр. 1487) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `hasWorkerOpenRequestsOfType(final int citizenId, final TypeToken<R> requestType)` (стр. 1506) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getOpenRequestsOfType(final int citizenId, final TypeToken<R> requestType)` (стр. 1513) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `createPickupRequest(final int qty, final boolean force)` (стр. 1524) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `hasCitizenCompletedRequests(@NotNull final ICitizenData data)` (стр. 1558) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `hasCitizenCompletedRequestsToPickup(@NotNull final ICitizenData data)` (стр. 1564) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getCompletedRequestsOfCitizenOrBuilding(@Nullable final ICitizenData data)` (стр. 1583) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getCompletedRequestsOfType(@NotNull final ICitizenData citizenData, final TypeToken<R> requestType)` (стр. 1616) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getCompletedRequestsOfTypeFiltered(@NotNull final ICitizenData citizenData, final TypeToken<R> requestType, final Predicate<IRequest<? extends R>> filter)` (стр. 1626) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `markRequestAsAccepted(@NotNull final ICitizenData data, @NotNull final IToken<?> token)` (стр. 1639) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `cancelAllRequestsOfCitizenOrBuilding(@Nullable final ICitizenData data)` (стр. 1657) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `overruleNextOpenRequestWithStack(@NotNull final ItemStack stack)` (стр. 1701) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getOpenRequestsOfTypeFiltered(@NotNull final ICitizenData citizenData, final TypeToken<R> requestType, final Predicate<IRequest<? extends R>> filter)` (стр. 1784) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `overruleNextOpenRequestOfCitizenWithStack(@NotNull final ICitizenData citizenData, @NotNull final ItemStack stack)` (стр. 1797) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getId()` (стр. 1895) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getResolvers()` (стр. 1901) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `createResolvers()` (стр. 1927) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getRequester()` (стр. 1938) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getLocation()` (стр. 1945) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `onRequestedRequestComplete(@NotNull final IRequestManager manager, @NotNull final IRequest<?> request)` (стр. 1951) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `onRequestedRequestCancelled(@NotNull final IRequestManager manager, @NotNull final IRequest<?> request)` (стр. 1994) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getRequesterDisplayName(@NotNull final IRequestManager manager, @NotNull final IRequest<?> request)` (стр. 2027) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getCitizenForRequest(@NotNull final IToken<?> token)` (стр. 2051) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `reservedStacksExcluding(@NotNull final IRequest<? extends IDeliverable> excluded)` (стр. 2068) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getOpenRequestsOfCitizenOrBuilding(final int citizenId, final Predicate<IRequest<?>> selectionPredicate)` (стр. 2088) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `getCompletedRequestsOfCitizenOrBuilding(@Nullable final ICitizenData citizenData, final Predicate<IRequest<?>> selectionPredicate)` (стр. 2116) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.buildings.AbstractBuilding` | `moveToSyncCitizen(final ICitizenData citizenData, final IRequest<?> request)` (стр. 2143) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `removeWorkOrder(@Nullable final IServerWorkOrder order)` (стр. 80) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `removeWorkOrder(final int orderId)` (стр. 95) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `getWorkOrder(final int id, @NotNull final Class<W> type)` (стр. 130) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `getWorkOrder(final int id)` (стр. 148) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `getUnassignedWorkOrder(@NotNull final Class<W> type)` (стр. 162) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `getWorkOrdersOfType(@NotNull final Class<W> type)` (стр. 183) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `getWorkOrders()` (стр. 194) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `clearWorkForCitizen(@NotNull final ICitizenData citizen)` (стр. 205) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `write(@NotNull final CompoundTag compound)` (стр. 226) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/block_entities.rs` |
| `minecolonies.core.colony.workorders.WorkManager` | `read(@NotNull final CompoundTag compound)` (стр. 246) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/block_entities.rs` |
| `minecolonies.core.colony.workorders.WorkManager` | `addWorkOrder(@NotNull final IServerWorkOrder order, final boolean readingFromNbt)` (стр. 286) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `onColonyTick(@NotNull final IColony colony)` (стр. 387) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `getOrderedList(Class<W> type, BlockPos builder)` (стр. 490) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `getOrderedList(@NotNull Predicate<IServerWorkOrder> predicate, final BlockPos builder)` (стр. 506) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `isDirty()` (стр. 521) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `setDirty(final boolean dirty)` (стр. 532) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkManager` | `getColony()` (стр. 538) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `createFromNBT(@NotNull final CompoundTag compound, final WorkManager manager)` (стр. 232) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `createWorkOrderView(final FriendlyByteBuf buf)` (стр. 290) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getID()` (стр. 362) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `setID(int id)` (стр. 368) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getPriority()` (стр. 374) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `setPriority(int priority)` (стр. 380) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getClaimedBy()` (стр. 392) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `setClaimedBy(BlockPos claimedBy)` (стр. 398) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `isClaimed()` (стр. 414) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getStructurePath()` (стр. 420) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getStructurePack()` (стр. 426) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `loadBlueprint(final Level world, final Consumer<Blueprint> afterLoad)` (стр. 432) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getTranslationKey()` (стр. 454) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getWorkOrderType()` (стр. 460) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getLocation()` (стр. 466) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getRotation()` (стр. 472) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `isMirrored()` (стр. 478) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getCurrentLevel()` (стр. 484) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getTargetLevel()` (стр. 490) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getAmountOfResources()` (стр. 496) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `setAmountOfResources(int newQuantity)` (стр. 502) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getIteratorType()` (стр. 509) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `setIteratorType(String iteratorType)` (стр. 515) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `isCleared()` (стр. 522) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `setCleared(boolean cleared)` (стр. 528) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `isRequested()` (стр. 535) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `setRequested(final boolean requested)` (стр. 541) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `isDirty()` (стр. 548) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `resetChange()` (стр. 554) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getDisplayName()` (стр. 565) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `setBlueprint(final Blueprint blueprint, final Level world)` (стр. 571) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getBlueprint()` (стр. 589) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `clearBlueprint()` (стр. 595) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getBoundingBox()` (стр. 602) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getColony()` (стр. 613) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `setColony(final IColony colony)` (стр. 619) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `canBuild(final IBuilding citizen)` (стр. 630) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `isValid(final IColony colony)` (стр. 642) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `read(@NotNull final CompoundTag compound, final IWorkManager manager)` (стр. 654) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/block_entities.rs` |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `write(@NotNull final CompoundTag compound)` (стр. 710) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/block_entities.rs` |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `serializeViewNetworkData(@NotNull final FriendlyByteBuf buf)` (стр. 750) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `onAdded(final IColony colony, final boolean readingFromNbt)` (стр. 798) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `onCompleted(final IColony colony, ICitizenData citizen)` (стр. 814) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/requests.rs` |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `onRemoved(final IColony colony)` (стр. 868) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `canBeResolved(final IColony colony, final int level)` (стр. 883) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `tooFarFromAnyBuilder(final IColony colony, final int level)` (стр. 900) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `getStage()` (стр. 906) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | `setStage(final BuildingProgressStage stage)` (стр. 912) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `create(@NotNull final WorkOrderType type, @NotNull final IBuilding building)` (стр. 47) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/population.rs` |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `getCustomName()` (стр. 103) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `getCustomParentName()` (стр. 108) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `getParentTranslationKey()` (стр. 113) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `setCustomName(@NotNull final IBuilding building)` (стр. 118) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `getDisplayName()` (стр. 136) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `canBuild(final IBuilding building)` (стр. 154) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `canBuildIgnoringDistance(@NotNull IBuilding building, @NotNull final BlockPos builderLocation, final int builderLevel)` (стр. 175) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `tooFarFromAnyBuilder(final IColony colony, final int level)` (стр. 185) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `isValid(@NotNull final IColony colony)` (стр. 202) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `read(@NotNull final CompoundTag compound, final IWorkManager manager)` (стр. 214) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/block_entities.rs` |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `write(@NotNull final CompoundTag compound)` (стр. 228) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/block_entities.rs` |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `serializeViewNetworkData(@NotNull FriendlyByteBuf buf)` (стр. 237) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `onCompleted(final IColony colony, ICitizenData citizen)` (стр. 246) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/requests.rs` |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `onAdded(final IColony colony, final boolean readingFromNbt)` (стр. 262) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | `onRemoved(final IColony colony)` (стр. 275) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderDecoration` | `create(@NotNull final WorkOrderType type, final String packName, final String path, final String translationKey, final BlockPos location, final int rotation, final boolean mirror, final int currentLevel)` (стр. 22) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/population.rs` |
| `minecolonies.core.colony.workorders.WorkOrderDecoration` | `canBuild(final IBuilding building)` (стр. 80) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderDecoration` | `canBuildIgnoringDistance(@NotNull IBuilding building, final BlockPos position, final int level)` (стр. 93) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderDecoration` | `isValid(final IColony colony)` (стр. 99) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderDecoration` | `onAdded(final IColony colony, final boolean readingFromNbt)` (стр. 105) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderDecoration` | `onRemoved(final IColony colony)` (стр. 116) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderPlantationField` | `create(@NotNull final WorkOrderType type, final String packName, final String path, final String translationKey, final BlockPos location, final int rotation, final boolean mirror, final int currentLevel)` (стр. 36) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/population.rs` |
| `minecolonies.core.colony.workorders.WorkOrderPlantationField` | `canBuild(final IBuilding building)` (стр. 65) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderPlantationField` | `canBuildIgnoringDistance(final @NotNull IBuilding building, final BlockPos position, final int level)` (стр. 80) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderPlantationField` | `isValid(final IColony colony)` (стр. 86) | TODO(Port) группа 4; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderPlantationField` | `onAdded(final IColony colony, final boolean readingFromNbt)` (стр. 92) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderPlantationField` | `onRemoved(final IColony colony)` (стр. 103) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderMiner` | `loadBlueprint(final Level world, final Consumer<Blueprint> afterLoad)` (стр. 64) | TODO(Port) группа 5; совпадений имени нет |
| `minecolonies.core.colony.workorders.WorkOrderMiner` | `canBuild(IBuilding building)` (стр. 90) | TODO(Port) группа 5; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderMiner` | `canBuildIgnoringDistance(@NotNull IBuilding building,final BlockPos position, final int level)` (стр. 105) | TODO(Port) группа 5; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderMiner` | `isValid(final IColony colony)` (стр. 111) | TODO(Port) группа 5; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/workorders.rs` |
| `minecolonies.core.colony.workorders.WorkOrderMiner` | `read(@NotNull final CompoundTag compound, final IWorkManager manager)` (стр. 123) | TODO(Port) группа 5; совпадение имени: `examples/ports/minecolonies/src/block_entities.rs` |
| `minecolonies.core.colony.workorders.WorkOrderMiner` | `write(@NotNull final CompoundTag compound)` (стр. 135) | TODO(Port) группа 5; совпадение имени: `examples/ports/minecolonies/src/block_entities.rs` |
| `minecolonies.core.colony.workorders.WorkOrderMiner` | `getMinerBuilding()` (стр. 146) | TODO(Port) группа 5; совпадений имени нет |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | `getSchematicName()` (стр. 85) | TODO(Port) группа 5; совпадений имени нет |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | `onWakeUp()` (стр. 91) | TODO(Port) группа 5; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/population.rs` |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | `deserializeNBT(final CompoundTag compound)` (стр. 97) | TODO(Port) группа 5; совпадений имени нет |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | `serializeNBT()` (стр. 104) | TODO(Port) группа 5; совпадений имени нет |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | `setPurgedMobsToday(final boolean purgedMobsToday)` (стр. 116) | TODO(Port) группа 5; совпадений имени нет |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | `hasPurgedMobsToday()` (стр. 126) | TODO(Port) группа 5; совпадений имени нет |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | `getManualMode()` (стр. 136) | TODO(Port) группа 5; совпадений имени нет |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | `setWorkOrder(int orderId, final NetworkEvent.Context ctxIn)` (стр. 146) | TODO(Port) группа 5; совпадений имени нет |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | `canBeBuiltByBuilder(final int newLevel)` (стр. 189) | TODO(Port) группа 5; совпадений имени нет |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | `canAssignCitizens()` (стр. 195) | TODO(Port) группа 5; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/buildings.rs` |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | `canEat(final ItemStack stack)` (стр. 201) | TODO(Port) группа 5; совпадение имени: `examples/ports/minecolonies/src/minecolonies-colony/src/citizen/needs.rs` |
| `minecolonies.core.client.gui.WindowBuildBuilding` | `canBeUpgraded()` (стр. 167) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.client.gui.WindowBuildBuilding` | `addNeededResource(@Nullable final ItemStack res, final int amount)` (стр. 363) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.client.gui.WindowBuildBuilding` | `onOpened()` (стр. 470) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.client.gui.WindowBuildBuilding` | `onUpdate()` (стр. 478) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.client.gui.WindowBuildBuilding` | `updateResourceList()` (стр. 487) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.building.BuildRequestMessage` | `fromBytesOverride(@NotNull final FriendlyByteBuf buf)` (стр. 63) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.building.BuildRequestMessage` | `toBytesOverride(@NotNull final FriendlyByteBuf buf)` (стр. 70) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.building.BuildRequestMessage` | `onExecute(final NetworkEvent.Context ctxIn, final boolean isLogicalServer, final IColony colony, final IBuilding building)` (стр. 77) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.building.BuildPickUpMessage` | `fromBytesOverride(@NotNull final FriendlyByteBuf buf)` (стр. 36) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.building.BuildPickUpMessage` | `toBytesOverride(@NotNull final FriendlyByteBuf buf)` (стр. 42) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.building.BuildPickUpMessage` | `onExecute(final NetworkEvent.Context ctxIn, final boolean isLogicalServer, final IColony colony, final IBuilding building)` (стр. 48) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.building.BuildingSetStyleMessage` | `fromBytesOverride(@NotNull final FriendlyByteBuf buf)` (стр. 42) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.building.BuildingSetStyleMessage` | `toBytesOverride(@NotNull final FriendlyByteBuf buf)` (стр. 48) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.building.BuildingSetStyleMessage` | `onExecute(final NetworkEvent.Context ctxIn, final boolean isLogicalServer, final IColony colony, final IBuilding building)` (стр. 54) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.WorkOrderChangeMessage` | `fromBytesOverride(@NotNull final FriendlyByteBuf buf)` (стр. 60) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.WorkOrderChangeMessage` | `toBytesOverride(@NotNull final FriendlyByteBuf buf)` (стр. 73) | TODO(Port) группа 4; совпадений имени нет |
| `minecolonies.core.network.messages.server.colony.WorkOrderChangeMessage` | `onExecute(final NetworkEvent.Context ctxIn, final boolean isLogicalServer, final IColony colony)` (стр. 81) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutAlchemist` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutAlchemist` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutArchery` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutArchery` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBaker` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBaker` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBarracks` | `getHutName()` (стр. 24) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBarracks` | `getBuildingEntry()` (стр. 30) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBarracksTower` | `isVisible(@Nullable final CompoundTag beData)` (стр. 25) | TODO(Port) группа 4; совпадение имени: `examples/ports/blockui/src/blockui/src/layout.rs` |
| `BlockHutBarracksTower` | `getHutName()` (стр. 32) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBarracksTower` | `getBuildingEntry()` (стр. 38) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBeekeeper` | `getHutName()` (стр. 18) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBeekeeper` | `getBuildingEntry()` (стр. 29) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBlacksmith` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBlacksmith` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBuilder` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutBuilder` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutChickenHerder` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutChickenHerder` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutCitizen` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutCitizen` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutCombatAcademy` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutCombatAcademy` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutComposter` | `getHutName()` (стр. 14) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutComposter` | `getBuildingEntry()` (стр. 20) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutConcreteMixer` | `getHutName()` (стр. 16) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutConcreteMixer` | `getBuildingEntry()` (стр. 22) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutCook` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutCook` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutCowboy` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutCowboy` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutCrusher` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutCrusher` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutDeliveryman` | `getHutName()` (стр. 22) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutDeliveryman` | `getBuildingEntry()` (стр. 28) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutDyer` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutDyer` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutEnchanter` | `getHutName()` (стр. 17) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutEnchanter` | `getBuildingEntry()` (стр. 23) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutEnchanter` | `newBlockEntity(@NotNull final BlockPos blockPos, @NotNull final BlockState blockState)` (стр. 30) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutFarmer` | `getHutName()` (стр. 22) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutFarmer` | `getBuildingEntry()` (стр. 28) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutFisherman` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutFisherman` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutFletcher` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutFletcher` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutFlorist` | `getHutName()` (стр. 12) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutFlorist` | `getBuildingEntry()` (стр. 18) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutGateHouse` | `getHutName()` (стр. 37) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutGateHouse` | `getBuildingEntry()` (стр. 43) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutGateHouse` | `canRightClickWithoutPermissions()` (стр. 49) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutGateHouse` | `use(final BlockState state, final Level worldIn, final BlockPos pos, final Player player, final InteractionHand hand, final BlockHitResult ray)` (стр. 56) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutGlassblower` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutGlassblower` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutGraveyard` | `getShape(final BlockState state, final BlockGetter worldIn, final BlockPos pos, final CollisionContext context)` (стр. 33) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutGraveyard` | `getHutName()` (стр. 40) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutGraveyard` | `getBuildingEntry()` (стр. 43) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutGuardTower` | `getHutName()` (стр. 24) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutGuardTower` | `getBuildingEntry()` (стр. 30) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutHospital` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutHospital` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutKitchen` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutKitchen` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutLibrary` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutLibrary` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutLumberjack` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutLumberjack` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutMechanic` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutMechanic` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutMiner` | `getHutName()` (стр. 22) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutMiner` | `getBuildingEntry()` (стр. 28) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutMysticalSite` | `getHutName()` (стр. 18) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutMysticalSite` | `getBuildingEntry()` (стр. 29) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutNetherWorker` | `getHutName()` (стр. 16) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutNetherWorker` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutPlantation` | `getHutName()` (стр. 16) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutPlantation` | `getBuildingEntry()` (стр. 22) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutRabbitHutch` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutRabbitHutch` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutSawmill` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutSawmill` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutSchool` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutSchool` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutShepherd` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutShepherd` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutSifter` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutSifter` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutSmeltery` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutSmeltery` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutStable` | `getHutName()` (стр. 24) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutStable` | `getBuildingEntry()` (стр. 30) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutStoneSmeltery` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutStoneSmeltery` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutStonemason` | `getHutName()` (стр. 15) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutStonemason` | `getBuildingEntry()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutSwineHerder` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutSwineHerder` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutTavern` | `getHutName()` (стр. 31) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutTavern` | `getBuildingEntry()` (стр. 37) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutTavern` | `canPlaceAt(final BlockPos pos, final Player player)` (стр. 50) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutTownHall` | `getDestroyProgress(final BlockState state, @NotNull final Player player, @NotNull final BlockGetter blockReader, @NotNull final BlockPos pos)` (стр. 75) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutTownHall` | `getRequirements(final ClientLevel level, final BlockPos pos, final LocalPlayer player)` (стр. 134) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutTownHall` | `getValidBreak()` (стр. 150) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutTownHall` | `getHutName()` (стр. 157) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutTownHall` | `getBuildingEntry()` (стр. 163) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutTownHall` | `use(final BlockState state, final Level worldIn, final BlockPos pos, final Player player, final InteractionHand hand, final BlockHitResult ray)` (стр. 181) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutTownHall` | `canPlaceAt(final BlockPos pos, final Player player)` (стр. 219) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutUniversity` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutUniversity` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutWareHouse` | `getHutName()` (стр. 28) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutWareHouse` | `newBlockEntity(@NotNull final BlockPos blockPos, @NotNull final BlockState blockState)` (стр. 35) | TODO(Port) группа 4; совпадений имени нет |
| `BlockHutWareHouse` | `getBuildingEntry()` (стр. 43) | TODO(Port) группа 4; совпадений имени нет |
| `BlockPostBox` | `getHutName()` (стр. 29) | TODO(Port) группа 4; совпадений имени нет |
| `BlockPostBox` | `getBuildingEntry()` (стр. 35) | TODO(Port) группа 4; совпадений имени нет |
| `BlockPostBox` | `getDestroyProgress(final BlockState state, @NotNull final Player player, @NotNull final BlockGetter world, @NotNull final BlockPos pos)` (стр. 41) | TODO(Port) группа 4; совпадений имени нет |
| `BlockPostBox` | `getShape(final BlockState state, final BlockGetter worldIn, final BlockPos pos, final CollisionContext context)` (стр. 48) | TODO(Port) группа 4; совпадений имени нет |
| `BlockStash` | `getHutName()` (стр. 43) | TODO(Port) группа 4; совпадений имени нет |
| `BlockStash` | `newBlockEntity(final @NotNull BlockPos blockPos, final @NotNull BlockState blockState)` (стр. 49) | TODO(Port) группа 4; совпадений имени нет |
| `BlockStash` | `getBuildingEntry()` (стр. 57) | TODO(Port) группа 4; совпадений имени нет |
| `BlockStash` | `getDestroyProgress(final BlockState state, @NotNull final Player player, @NotNull final BlockGetter world, @NotNull final BlockPos pos)` (стр. 63) | TODO(Port) группа 4; совпадений имени нет |
| `BlockStash` | `getShape(final BlockState state, final BlockGetter worldIn, final BlockPos pos, final CollisionContext context)` (стр. 70) | TODO(Port) группа 4; совпадений имени нет |
| `BlockStash` | `use(final BlockState state, final Level worldIn, final BlockPos pos, final Player player, final InteractionHand hand, final BlockHitResult ray)` (стр. 87) | TODO(Port) группа 4; совпадений имени нет |
| `LargeQuarry` | `getHutName()` (стр. 20) | TODO(Port) группа 4; совпадений имени нет |
| `LargeQuarry` | `getBuildingEntry()` (стр. 26) | TODO(Port) группа 4; совпадений имени нет |
| `MediumQuarry` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `MediumQuarry` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |
| `SimpleQuarry` | `getHutName()` (стр. 21) | TODO(Port) группа 4; совпадений имени нет |
| `SimpleQuarry` | `getBuildingEntry()` (стр. 27) | TODO(Port) группа 4; совпадений имени нет |

Всего методов: 491; подтверждено перенесённых: 0; требуют проверки/TODO: 491.

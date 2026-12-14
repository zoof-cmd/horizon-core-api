# Группа 5: инвентаризация методов

Автоматический список объявленных непосредственно методов. Совпадение имени — только ориентир, не доказательство переноса.

| Java-класс | Методы | Совпадения имён в Rust |
|---|---|---|
| `CitizenData` | `addChildren`, `addQuestParticipation`, `addSiblings`, `applyItemModifiers`, `applyResearchEffects`, `assignQuest`, `clearDirty`, `createRequest`, `createRequestAsync`, `decreaseSaturation`, `deserializeNBT`, `doesLiveWith`, `equals`, `generateName`, `getBedPos`, `getChildren`, `getCitizenDiseaseHandler`, `getCitizenFoodHandler`, `getCitizenHappinessHandler`, `getCitizenMournHandler`, `getCitizenSkillHandler`, `getColony`, `getCustomTexture`, `getDiseaseModifier`, `getEntity`, `getHeightModifier`, `getHomeBuilding`, `getHomePosition`, `getId`, `getInventory`, `getJob`, `getJobStatus`, `getLastPosition`, `getLeisureTime`, `getName`, `getParents`, `getPartner`, `getRandom`, `getRandomElement`, `getRandomLetter`, `getSaturation`, `getSiblings`, `getStatus`, `getStatusPosition`, `getTextureId`, `getTextureSuffix`, `getUUID`, `getVoiceProfile`, `getWorkBuilding`, `hasCustomTexture`, `hasQuestAssignment`, `hashCode`, `increaseSaturation`, `initEntityValues`, `initForNewCivilian`, `initHeight`, `isAsleep`, `isChild`, `isDirty`, `isFemale`, `isIdleAtJob`, `isParticipantOfQuest`, `isPaused`, `isRelatedTo`, `isRequestAsync`, `isWorking`, `justAte`, `loadFromNBT`, `markDirty`, `needsBetterFood`, `onBuildingLoad`, `onDeath`, `onGoSleep`, `onInteractionClosed`, `onQuestCompletion`, `onQuestDeletion`, `onRemoveBuilding`, `onRequestCancelled`, `onRequestCompleted`, `onResponseTriggered`, `onResurrect`, `openDialogue`, `restartDone`, `scheduleRestart`, `serializeNBT`, `serializeViewNetworkData`, `setAsleep`, `setBedPos`, `setCustomTexture`, `setEntity`, `setGender`, `setGenderAndGenerateName`, `setHeightModifier`, `setHomeBuilding`, `setIdleDays`, `setInteractedRecently`, `setIsChild`, `setJob`, `setJobStatus`, `setJustAte`, `setLastPosition`, `setName`, `setNextRespawnPosition`, `setParents`, `setPartner`, `setPaused`, `setSaturation`, `setStatusPosition`, `setSuffix`, `setVisibleStatus`, `setVoiceProfile`, `setWorking`, `shouldRestart`, `triggerInteraction`, `update`, `updateEntityIfNecessary` | `decreaseSaturation`, `equals`, `increaseSaturation`, `justAte`, `update` |
| `CitizenDataView` | `deserialize`, `equals`, `getChildren`, `getCitizenSkillHandler`, `getColony`, `getColonyId`, `getCustomTexture`, `getCustomTextureUUID`, `getDisplayArmor`, `getEntityId`, `getHappiness`, `getHappinessHandler`, `getHealth`, `getHeightModifier`, `getHomeBuilding`, `getId`, `getInventory`, `getJob`, `getJobComponent`, `getJobView`, `getMaxHealth`, `getName`, `getOrderedInteractions`, `getParents`, `getPartner`, `getPosition`, `getSaturation`, `getSiblings`, `getSpecificInteraction`, `getStatusIcon`, `getStatusPosition`, `getVisibleStatus`, `getWorkBuilding`, `hasBlockingInteractions`, `hasPendingInteractions`, `hasVisibleStatus`, `hashCode`, `isChild`, `isFemale`, `isPaused`, `isSick`, `setHomeBuilding`, `setJobView`, `setPaused`, `setWorkBuilding` | `deserialize`, `equals`, `isSick` |
| `CitizenManager` | `afterBuildingLoad`, `calculateMaxCitizens`, `checkCitizensForHappiness`, `clearDirty`, `createAndRegisterCivilianData`, `deserializeCitizen`, `getCitizens`, `getCivilian`, `getCivilianDataMap`, `getCurrentCitizenCount`, `getJoblessCitizen`, `getMaxCitizens`, `getPotentialMaxCitizens`, `getRandomCitizen`, `injectModifier`, `markDirty`, `maxCitizensFromResearch`, `onCitizenSleep`, `onColonyTick`, `onFlagChange`, `onWakeUp`, `read`, `registerCivilian`, `removeCivilian`, `resurrectCivilianData`, `sendPackets`, `setMaxCitizens`, `setPotentialMaxCitizens`, `spawnCitizenOnPosition`, `spawnOrCreateCitizen`, `spawnOrCreateCivilian`, `tickCitizenData`, `unregisterCivilian`, `updateCitizenMourn`, `updateCitizenSleep`, `write` | `onCitizenSleep`, `onWakeUp`, `read`, `write` |
| `ReproductionManager` | `checkForBioParents`, `onColonyTick`, `trySpawnChild` | `trySpawnChild` |
| `VisitorManager` | `clearDirty`, `createAndRegisterCivilianData`, `getCivilian`, `getCivilianDataMap`, `getVisitor`, `markDirty`, `onColonyTick`, `read`, `registerCivilian`, `removeCivilian`, `sendPackets`, `spawnOrCreateCivilian`, `unregisterCivilian`, `write` | `read`, `write` |
| `InventoryCitizen` | `damageInventoryItem`, `extractItem`, `forceArmorStackToSlot`, `forceClearArmorInSlot`, `getArmorInSlot`, `getDisplayName`, `getHeldItem`, `getHeldItemSlot`, `getIterableArmorAndHandInv`, `getName`, `getSlotLimit`, `getSlots`, `getStackInSlot`, `hasCustomName`, `hasSpace`, `insertItem`, `isEmpty`, `isFull`, `isItemValid`, `markDirty`, `moveArmorToInventory`, `read`, `resizeInventory`, `setCustomName`, `setHeldItem`, `setStackInSlot`, `shrinkInventoryItem`, `transferArmorToSlot`, `write` | `isEmpty`, `isFull`, `read`, `setCustomName`, `write` |
| `JobEntry` | `equals`, `getHandlerProducer`, `getJobViewProducer`, `getKey`, `getTranslationKey`, `hashCode`, `produceJob` | `equals` |
| `IJob` | `allowsAvoidance`, `assignTo`, `canAIBeInterrupted`, `clearActionsDone`, `createAI`, `generateAI`, `getActionsDone`, `getAsyncRequests`, `getBuildingPos`, `getCitizen`, `getColony`, `getDiseaseModifier`, `getIdleSeverity`, `getInactivityLimit`, `getJobRegistryEntry`, `getModel`, `getNameTagDescription`, `getSaturationFactor`, `getWorkBuilding`, `getWorkModule`, `getWorkerAI`, `hasCheckedForFoodToday`, `ignoresDamage`, `incrementActionsDone`, `initEntityValues`, `isGuard`, `isIdling`, `markRequestSync`, `onLevelUp`, `onRemoval`, `onStackPickUp`, `onWakeUp`, `pickupSuccess`, `processOfflineTime`, `resetAI`, `serializeToView`, `setCheckedForFood`, `setNameTag`, `setRegistryEntry`, `triggerActivityChangeAction`, `triggerDeathAchievement` | `isGuard`, `onWakeUp` |
| `AbstractJob` | `allowsAvoidance`, `assignTo`, `canAIBeInterrupted`, `clearActionsDone`, `createAI`, `deserializeNBT`, `equals`, `getActionsDone`, `getAsyncRequests`, `getBuildingPos`, `getCitizen`, `getColony`, `getDiseaseModifier`, `getJobRegistryEntry`, `getModel`, `getNameTagDescription`, `getWorkBuilding`, `getWorkModule`, `getWorkerAI`, `hasCheckedForFoodToday`, `hashCode`, `ignoresDamage`, `incrementActionsDone`, `isIdling`, `markRequestSync`, `onRemoval`, `onStackPickUp`, `onWakeUp`, `pickupSuccess`, `processOfflineTime`, `resetAI`, `serializeNBT`, `serializeToView`, `setCheckedForFood`, `setNameTag`, `setRegistryEntry`, `triggerDeathAchievement` | `equals`, `onWakeUp` |
| `AbstractBuildingWorker` | TODO: найдено файлов 0 | — |
| `WorkerBuildingModule` | `assignCitizen`, `canWorkDuringTheRain`, `createJob`, `createResolvers`, `deserializeNBT`, `getJobDisplayName`, `getJobEntry`, `getModuleMax`, `getModuleSerializationIdentifier`, `getPrimarySkill`, `getSecondarySkill`, `onAssignment`, `onColonyTick`, `onRemoval`, `onUpgradeComplete`, `serializeNBT`, `serializeToView` | — |
| `IRequestManager` | `assignRequest`, `createAndAssignRequest`, `createRequest`, `deserialize`, `getColony`, `getDataStoreManager`, `getFactoryController`, `getPlayerResolver`, `getRequestForToken`, `getResolverForRequest`, `getResolverForToken`, `getRetryingRequestResolver`, `isDirty`, `log`, `markDirty`, `onColonyUpdate`, `onProviderAddedToColony`, `onProviderRemovedFromColony`, `onRequesterRemovedFromColony`, `overruleRequest`, `reassignRequest`, `reset`, `serialize`, `setDirty`, `updateRequestState` | `deserialize`, `log`, `onColonyUpdate`, `reset`, `serialize` |
| `StandardRequestManager` | `assignRequest`, `createAndAssignRequest`, `createRequest`, `deserialize`, `deserializeNBT`, `executeDeserializationStepOrMarkForUpdate`, `getColony`, `getCurrentVersion`, `getDataStoreManager`, `getFactoryController`, `getPlayerResolver`, `getProviderHandler`, `getProviderResolverAssignmentDataStore`, `getRequestForToken`, `getRequestHandler`, `getRequestIdentitiesDataStore`, `getRequestResolverIdentitiesDataStore`, `getRequestResolverRequestAssignmentDataStore`, `getRequestableTypeRequestResolverAssignmentDataStore`, `getResolverForRequest`, `getResolverForToken`, `getResolverHandler`, `getRetryingRequestResolver`, `getTokenHandler`, `getUpdateHandler`, `isDirty`, `log`, `markDirty`, `markForUpdate`, `onColonyUpdate`, `onProviderAddedToColony`, `onProviderRemovedFromColony`, `onRequesterRemovedFromColony`, `overruleRequest`, `reassignRequest`, `registerDataStore`, `reset`, `serialize`, `serializeNBT`, `setCurrentVersion`, `setDirty`, `setup`, `tick`, `updateIfRequired`, `updateRequestState` | `deserialize`, `log`, `onColonyUpdate`, `reset`, `serialize`, `setup`, `tick` |
| `WarehouseRequestResolver` | `getWarehouseInternalCount` | — |
| `StandardPlayerRequestResolver` | `attemptResolveRequest`, `canResolveRequest`, `getAllAssignedRequests`, `getId`, `getLocation`, `getPriority`, `getRequestType`, `getRequesterDisplayName`, `isValid`, `onAssignedRequestBeingCancelled`, `onAssignedRequestCancelled`, `onColonyUpdate`, `onRequestedRequestCancelled`, `onRequestedRequestComplete`, `onSystemReset`, `resolveRequest`, `setAllAssignedRequests` | `isValid`, `onColonyUpdate`, `resolveRequest` |
| `AbstractBuildingDependentRequestResolver` | `attemptResolveForBuilding`, `attemptResolveRequest`, `canResolveForBuilding`, `canResolveRequest`, `isValid`, `resolveForBuilding`, `resolveRequest` | `isValid`, `resolveRequest` |
| `AbstractCraftingRequestResolver` | `attemptResolveForBuilding`, `attemptResolveForBuildingAndStack`, `attemptResolveRequest`, `canBuildingCraftRecipe`, `canResolveForBuilding`, `canResolveRequest`, `createNewRequestableForStack`, `createRequestsForRecipe`, `createsCraftingCycle`, `getBuilding`, `getJobEntry`, `getRequestType`, `getSuitabilityMetric`, `hasModuleForJob`, `isValid`, `onRequestedRequestComplete`, `resolveForBuilding`, `resolveRequest` | `isValid`, `resolveRequest` |
| `AbstractRequestResolver` | `getId`, `getLocation`, `getPriority`, `getRequesterDisplayName`, `getSuitabilityMetric` | — |
| `AbstractWarehouseRequestResolver` | `attemptResolveRequest`, `canResolveRequest`, `getFollowupRequestForCompletion`, `getPriority`, `getRequestType`, `getRequesterDisplayName`, `getSuitabilityMetric`, `getWarehouseInternalCount`, `isRequestChainValid`, `isValid`, `onAssignedRequestBeingCancelled`, `onAssignedRequestCancelled`, `onRequestedRequestCancelled`, `onRequestedRequestComplete`, `resolveRequest` | `isValid`, `resolveRequest` |
| `BuildingRequestResolver` | `attemptResolveForBuilding`, `canResolveForBuilding`, `getBuilding`, `getCapabilityProviders`, `getFollowupRequestForCompletion`, `getPriority`, `getRequestType`, `onAssignedRequestBeingCancelled`, `onAssignedRequestCancelled`, `onRequestedRequestCancelled`, `onRequestedRequestComplete`, `resolveForBuilding` | — |
| `DeliveryRequestResolver` | `canResolveRequest`, `getRequestType` | — |
| `DeliverymenRequestResolver` | `attemptResolveRequest`, `canResolveRequest`, `getFollowupRequestForCompletion`, `getRequesterDisplayName`, `getSuitabilityMetric`, `hasCouriers`, `isValid`, `onAssignedRequestBeingCancelled`, `onAssignedRequestCancelled`, `onRequestedRequestCancelled`, `onRequestedRequestComplete`, `resolveRequest` | `hasCouriers`, `isValid`, `resolveRequest` |
| `EntityAIWorkAlchemist` | `accelerateBrewingStand`, `addFuelToBrewingStand`, `checkBrewingStandFuel`, `checkForItems`, `checkIfAbleToSmelt`, `countOfBubblingBrewingStands`, `craft`, `decide`, `extractFromBrewingStandSlot`, `fillUpBrewingStand`, `getExpectedBuildingClass`, `getExtendedCount`, `getMaxUsableBrewingStands`, `getNetherwartDrops`, `getPositionOfBrewingStandToRetrieveFrom`, `getRecipe`, `harvestMistleToe`, `harvestNetherWart`, `hasWorkToDo`, `isFuelNeeded`, `retrieveBrewableFromBrewingStand`, `retrieveUsedFuel` | `craft`, `decide` |
| `EntityAIWorkBaker` | `craft`, `getCitizen`, `getExpectedBuildingClass`, `getSmeltingStatName`, `isAfterDumpPickupAllowed` | `craft` |
| `EntityAIWorkBeekeeper` | `breedAnimals`, `breedTwoAnimals`, `decideWhatToDo`, `equipBreedItem`, `equipItem`, `equipTool`, `getActionsDoneUntilDumping`, `getBeesInHives`, `getExpectedBuildingClass`, `getHiveToHarvest`, `getHoneyBottlesPerHarvest`, `getHoneycombsPerHarvest`, `getItemSlot`, `getToolSlot`, `harvestHoney`, `hasMaxAnimals`, `isReadyForBreeding`, `prepareForHerding`, `searchForAnimals`, `startWorkingAtOwnBuilding`, `walkingToAnimal` | — |
| `EntityAIWorkBlacksmith` | `getExpectedBuildingClass` | — |
| `EntityAIWorkChef` | `getCraftingStatName`, `getExpectedBuildingClass`, `getSmeltingStatName` | — |
| `EntityAIWorkChickenHerder` | `breedAnimals`, `butcherAnimal`, `butcherAnimals`, `getExpectedBuildingClass` | — |
| `EntityAIWorkComposter` | `accelerateBarrels`, `complain`, `decideWhatToDo`, `fillBarrels`, `getActionsDoneUntilDumping`, `getExpectedBuildingClass`, `getLootMultiplier`, `getMaterials`, `harvestBarrels` | — |
| `EntityAIWorkCook` | `canEat`, `checkForImportantJobs`, `extractFromFurnace`, `getActionsDoneUntilDumping`, `getExpectedBuildingClass`, `getSmeltAbleClass`, `isSmeltable`, `reachedMaxToKeep`, `requestSmeltable`, `serveFoodToCitizen`, `serveFoodToPlayer`, `shouldBeFed`, `startWorking` | `canEat` |
| `EntityAIWorkCowboy` | `breedAnimals`, `butcherAnimals`, `decideWhatToDo`, `getButcheringAttackDamage`, `getExpectedBuildingClass`, `getExtraItemsNeeded`, `milkCows`, `milkMooshrooms`, `updateRenderMetaData` | — |
| `EntityAIWorkCrusher` | `craft`, `crush`, `decide`, `getExpectedBuildingClass`, `hasWorkToDo` | `craft`, `decide` |
| `EntityAIWorkDeliveryman` | `cannotHoldMoreItems`, `checkIfExecute`, `decide`, `deliver`, `dump`, `gatherIfInTileEntity`, `getAndCheckWareHouse`, `getExpectedBuildingClass`, `pickup`, `pickupFromBuilding`, `prepareDelivery`, `updateRenderMetaData`, `workerRequiresItem` | `decide`, `dump`, `pickup` |
| `EntityAIWorkDyer` | `getExpectedBuildingClass` | — |
| `EntityAIWorkEnchanter` | `decide`, `enchant`, `gatherAndDrain`, `getActionsDoneUntilDumping`, `getCraftingStatName`, `getEnchantedBookLevel`, `getExpectedBuildingClass`, `hasWorkToDo`, `recordEnchantmentStats`, `resetDraining` | `decide` |
| `EntityAIWorkFarmer` | `canGoIdle`, `canGoPlanting`, `checkIfShouldExecute`, `createCorrectFarmlandForSeed`, `decide`, `equipHoe`, `findHarvestableSurface`, `findHoeableSurface`, `findPlantableSurface`, `getActionRewardForCraftingSuccess`, `getActionsDoneUntilDumping`, `getBreakSpeedLevel`, `getCitizen`, `getExpectedBuildingClass`, `getHoeSlot`, `getLargestCell`, `getLevelDelay`, `getSurfacePos`, `harvestIfAble`, `hasWorkToDo`, `hoeIfAble`, `increaseBlockDrops`, `isCompost`, `isRightFarmLandForCrop`, `nextValidCell`, `onBlockDropReception`, `plantCrop`, `prepareForFarming`, `tryToPlant`, `updateRenderMetaData`, `wantInventoryDumped`, `workAtField` | `decide` |
| `EntityAIWorkFisherman` | `caughtFish`, `doFishing`, `equipRod`, `findNewWater`, `findWater`, `generateBonusLoot`, `getActionsDoneUntilDumping`, `getCitizen`, `getExpectedBuildingClass`, `getRodSlot`, `getToWater`, `hasFish`, `hasRodButNotEquipped`, `isFishHookStuck`, `isReadyToFish`, `playCaughtFishSound`, `playNeedRodSound`, `prepareForFishing`, `retrieveRod`, `searchWater`, `setRandomWater`, `startWorkingAtOwnBuilding`, `testRandomChance`, `throwOrRetrieveHook`, `throwRod`, `tryDifferentAngles`, `updateRenderMetaData`, `walkToWater` | — |
| `EntityAIWorkFletcher` | `getExpectedBuildingClass` | — |
| `EntityAIWorkFlorist` | `areThereFlowersToGather`, `checkOrEquipShears`, `compost`, `decide`, `getActionsDoneUntilDumping`, `getBlockMiningTime`, `getExpectedBuildingClass`, `getFirstNotCompostedLand`, `getFlowerDropAtPos`, `harvest`, `holdEfficientTool`, `updateRenderMetaData` | `compost`, `decide` |
| `EntityAIWorkGlassblower` | `getExpectedBuildingClass` | — |
| `EntityAIWorkHealer` | `cure`, `curePlayer`, `decide`, `freeCure`, `getExpectedBuildingClass`, `getStateAfterPickUp`, `hasCureInInventory`, `recordTreatmentStats`, `requestCure`, `testRandomCureChance`, `wander` | `cure`, `decide` |
| `EntityAIWorkLumberjack` | `checkIfStuck`, `chopTree`, `chopWood`, `decide`, `fillItemsList`, `findSaplingSlot`, `findTree`, `findTrees`, `gathering`, `gathering2`, `getActionRewardForCraftingSuccess`, `getActionsDoneUntilDumping`, `getExpectedBuildingClass`, `getWorkingPosition`, `hasLogs`, `hasWorkToDo`, `increaseBlockDrops`, `isCorrectSapling`, `isItemWorthPickingUp`, `isOnSapling`, `isPassable`, `isStackLog`, `mineIfEqualsBlockTag`, `onBlockDropReception`, `placeSaplings`, `plantSapling`, `prepareForWoodcutting`, `setNewTree`, `startWorkingAtOwnBuilding`, `tryUnstuck`, `updateRenderMetaData`, `waitBeforeCheckingAgain`, `walkToTree` | `decide` |
| `EntityAIWorkMechanic` | `getExpectedBuildingClass` | — |
| `EntityAIWorkNether` | `attemptToEat`, `canBeInterrupted`, `checkAndRequestArmor`, `checkAndRequestFood`, `checkHeal`, `closePortal`, `decide`, `equipArmor`, `findItem`, `findTool`, `getEdiblesList`, `getExpectedBuildingClass`, `getStateAfterPickUp`, `goToVault`, `hasWorkToDo`, `leaveForNether`, `logAllEquipment`, `openPortal`, `returnFromNether`, `setEquipSlot`, `stayInNether`, `updateRenderMetaData`, `useFlintAndSteel`, `xpOnDrop` | `decide` |
| `EntityAIWorkPlanter` | `canGoIdle`, `checkIfItemsUnavailable`, `decide`, `decideFieldWork`, `getActionsDoneUntilDumping`, `getCurrentField`, `getExpectedBuildingClass`, `getStateAfterPickUp`, `handleBonemealAction`, `handleMiningAction`, `handlePlantingAction`, `hasWorkToDo`, `moveToField`, `onBlockDropReception`, `pickField`, `prepare`, `resetActiveField`, `returnToBuilding`, `updateRenderMetaData`, `workField` | `decide`, `prepare` |
| `EntityAIWorkPupil` | `decide`, `getExpectedBuildingClass`, `recess`, `startWorkingAtOwnBuilding`, `study` | `decide`, `study` |
| `EntityAIWorkRabbitHerder` | `butcherAnimal`, `getExpectedBuildingClass`, `updateRenderMetaData` | — |
| `EntityAIWorkResearcher` | `getExpectedBuildingClass`, `startWorkingAtOwnBuilding`, `study` | `study` |
| `EntityAIWorkSawmill` | `craft`, `getExpectedBuildingClass` | `craft` |
| `EntityAIWorkShepherd` | `decideWhatToDo`, `dyeSheepChance`, `findShearableSheep`, `getButcheringAttackDamage`, `getExpectedBuildingClass`, `getExtraToolsNeeded`, `shearSheep` | — |
| `EntityAIWorkSifter` | `decide`, `getActionsDoneUntilDumping`, `getExpectedBuildingClass`, `hasWorkToDo`, `sift` | `decide` |
| `EntityAIWorkSmelter` | `breakOres`, `checkForImportantJobs`, `extractFromFurnace`, `getExpectedBuildingClass`, `getSmeltAbleClass`, `isSmeltable`, `requestSmeltable` | — |
| `EntityAIWorkStablemaster` | `attachHorse`, `breedAnimals`, `canBreedChildren`, `chanceToButcher`, `checkForToolOrWeapon`, `convertMount`, `countCurrentMounts`, `decideWhatToDo`, `detachHorse`, `effectsAtHorse`, `feedHorse`, `findNearbyUnstabledHorses`, `gatherMounts`, `getExpectedBuildingClass`, `getExtraToolsNeeded`, `readyMount`, `readyMountForCombat`, `tick` | `tick` |
| `EntityAIWorkStoneSmeltery` | `getExpectedBuildingClass` | — |
| `EntityAIWorkStonemason` | `getExpectedBuildingClass` | — |
| `EntityAIWorkSwineHerder` | `getButcheringAttackDamage`, `getExpectedBuildingClass`, `updateRenderMetaData` | — |
| `EntityAIWorkTeacher` | `decide`, `getActionsDoneUntilDumping`, `getExpectedBuildingClass`, `requestPaper`, `startWorkingAtOwnBuilding`, `teach`, `teachPupil` | `decide`, `teach` |
| `EntityAIWorkUndertaker` | `buryCitizen`, `digGrave`, `digIfAble`, `emptyGrave`, `equipShovel`, `getCitizen`, `getExpectedBuildingClass`, `getResurrectChance`, `getShovelSlot`, `getTotemResurrectChance`, `startWorking`, `tryResurrect`, `unequip`, `wander`, `wantInventoryDumped` | — |
| `IPlayerRequestResolver` | — | — |
| `IQueuedRequestResolver` | `getAllAssignedRequests`, `onSystemReset` | — |
| `IRequestResolver` | `attemptResolveRequest`, `canResolveRequest`, `getFollowupRequestForCompletion`, `getPriority`, `getRequestType`, `getSuitabilityMetric`, `isValid`, `onAssignedRequestBeingCancelled`, `onAssignedRequestCancelled`, `onColonyUpdate`, `onRequestAssigned`, `resolveRequest` | `isValid`, `onColonyUpdate`, `resolveRequest` |
| `IRetryingRequestResolver` | `getCurrentReassignmentAttempt`, `getCurrentlyBeingReassignedRequest`, `getMaximalDelayBetweenRetriesInTicks`, `getMaximalTries`, `isReassigning`, `updateManager` | — |
| `JobAlchemist` | `generateAI`, `getModel`, `playSound` | — |
| `JobArcherTraining` | `generateAI`, `getModel` | — |
| `JobBaker` | `generateAI`, `getModel`, `playSound` | — |
| `JobBasedRecipeCategory` | `InfoBlock`, `addToolSlot`, `breakLines`, `calculateInfoBlocks`, `createCitizenWithJob`, `draw`, `findRecipes`, `generateInfoBlocks`, `getBackground`, `getCatalyst`, `getIcon`, `getJob`, `getRecipeType`, `getTitle`, `getTitleAsTextComponent`, `getTooltipStrings`, `translateDescription`, `wordWrap` | — |
| `JobBeekeeper` | `checkForBeeInteraction`, `generateAI`, `getModel`, `resetCounter`, `tickNoBees` | — |
| `JobBlacksmith` | `generateAI`, `getModel`, `playSound` | — |
| `JobBuilder` | `generateAI`, `getModel` | — |
| `JobCavalry` | `deserializeNBT`, `generateGuardAI`, `getModel`, `getMount`, `getMountDamageSplit`, `getWeaponType`, `ignoresDamage`, `isMissingMount`, `onLevelUp`, `serializeNBT`, `setMount` | — |
| `JobChef` | `generateAI`, `getModel`, `playSound` | — |
| `JobChickenHerder` | `generateAI`, `getModel`, `onStackPickUp`, `pickupSuccess` | — |
| `JobCombatTraining` | `generateAI`, `getModel` | — |
| `JobComposter` | `generateAI`, `getDiseaseModifier`, `getModel` | — |
| `JobConcreteMixer` | `generateAI`, `getModel`, `playSound` | — |
| `JobCook` | `generateAI`, `getModel` | — |
| `JobCowboy` | `generateAI`, `getModel`, `onStackPickUp` | — |
| `JobCrusher` | `generateAI`, `getDiseaseModifier`, `getModel`, `playSound` | — |
| `JobDataManager` | `createFrom`, `createViewFrom` | — |
| `JobDeliveryman` | `addConcurrentDelivery`, `cancelAssignedRequests`, `deserializeNBT`, `findWareHouse`, `finishRequest`, `generateAI`, `getCurrentTask`, `getDataStore`, `getInactivityLimit`, `getMaxParallelDeliveries`, `getModel`, `getRequestPriority`, `getSaturationFactor`, `getSource`, `getTarget`, `getTaskListWithSameDestination`, `getTaskQueue`, `getTaskQueueFromDataStore`, `haveTasksSameSourceAndDest`, `onLevelUp`, `onRemoval`, `onTaskDeletion`, `removeConcurrentDelivery`, `serializeNBT`, `serializeToView`, `setupRsDataStore`, `triggerActivityChangeAction` | — |
| `JobDruid` | `generateGuardAI`, `getModel`, `onLevelUp` | — |
| `JobDyer` | `generateAI`, `getModel`, `playSound` | — |
| `JobEnchanter` | `deserializeNBT`, `generateAI`, `getModel`, `getPosToDrainFrom`, `incrementWaitingTicks`, `playSound`, `serializeNBT`, `setBuildingToDrainFrom` | — |
| `JobFarmer` | `generateAI`, `getModel`, `getSaturationFactor` | — |
| `JobFisherman` | `addToPonds`, `deserializeNBT`, `generateAI`, `getModel`, `getPonds`, `getWater`, `onStackPickUp`, `removeFromPonds`, `serializeNBT`, `setWater`, `triggerDeathAchievement` | — |
| `JobFletcher` | `generateAI`, `getModel`, `playSound` | — |
| `JobFlorist` | `generateAI`, `getModel` | — |
| `JobGlassblower` | `generateAI`, `getModel`, `playSound` | — |
| `JobHealer` | `generateAI`, `getDiseaseModifier`, `getModel`, `onLevelUp` | — |
| `JobHuscarl` | — | — |
| `JobKnight` | `generateGuardAI`, `getModel`, `ignoresDamage`, `onColonyFlagChanged`, `onLevelUp` | — |
| `JobLumberjack` | `deserializeNBT`, `generateAI`, `getModel`, `getSaturationFactor`, `getTree`, `onLevelUp`, `serializeNBT`, `setTree` | — |
| `JobMarksman` | `getEquipmentType` | — |
| `JobMechanic` | `generateAI`, `getModel`, `playSound` | — |
| `JobMiner` | `generateAI`, `getDiseaseModifier`, `getModel`, `getSaturationFactor`, `ignoresDamage` | — |
| `JobNetherWorker` | `addCraftedResultsList`, `addProcessedResultsList`, `deserializeNBT`, `generateAI`, `getCraftedResults`, `getDiseaseModifier`, `getIdleSeverity`, `getModel`, `getProcessedResults`, `ignoresDamage`, `isInNether`, `serializeNBT`, `setInNether` | — |
| `JobPlaceholder` | `generateAI` | — |
| `JobPlanter` | `generateAI`, `getModel`, `ignoresDamage` | — |
| `JobPupil` | `generateAI`, `getModel` | — |
| `JobQuarrier` | `assignTo`, `findQuarry`, `generateAI`, `getDiseaseModifier`, `getModel`, `getSaturationFactor`, `getWorkStations`, `ignoresDamage` | — |
| `JobRabbitHerder` | `generateAI`, `getModel`, `onStackPickUp` | — |
| `JobRanger` | `generateGuardAI`, `getEquipmentType`, `getModel` | — |
| `JobResearch` | `deserializeNBT`, `generateAI`, `getCurrentMana`, `getModel`, `processOfflineTime`, `reduceCurrentMana`, `serializeNBT` | — |
| `JobSawmill` | `generateAI`, `getModel`, `playSound` | — |
| `JobShepherd` | `generateAI`, `getModel`, `onStackPickUp` | — |
| `JobSifter` | `generateAI`, `getModel`, `playSound` | — |
| `JobSmelter` | `generateAI`, `getModel` | — |
| `JobStablemaster` | `generateAI`, `getModel`, `onStackPickUp` | — |
| `JobStatus` | — | — |
| `JobStoneSmeltery` | `generateAI`, `playSound` | — |
| `JobStonemason` | `generateAI`, `playSound` | — |
| `JobStudent` | `generateAI`, `getModel` | — |
| `JobSwineHerder` | `generateAI`, `getDiseaseModifier`, `getModel`, `onStackPickUp` | — |
| `JobTeacher` | `generateAI`, `getModel` | — |
| `JobTranslationConstants` | — | — |
| `JobUndertaker` | `generateAI`, `getModel` | — |
| `JobWindowCitizen` | — | — |
| `PickupRequestResolver` | `canResolveRequest`, `getRequestType`, `getSuitabilityMetric` | — |
| `PrivateWorkerCraftingRequestResolver` | `canBuildingCraftRecipe`, `createNewRequestableForStack`, `getFollowupRequestForCompletion`, `getPriority`, `getRequesterDisplayName`, `onAssignedRequestBeingCancelled`, `onAssignedRequestCancelled`, `onRequestedRequestCancelled` | — |
| `PublicWorkerCraftingRequestResolver` | `canBuildingCraftRecipe`, `createNewRequestableForStack`, `getFollowupRequestForCompletion`, `getPriority`, `getRequesterDisplayName`, `onAssignedRequestBeingCancelled`, `onAssignedRequestCancelled`, `onRequestedRequestCancelled`, `onRequestedRequestComplete` | — |
| `StandardRetryingRequestResolver` | `attemptResolveRequest`, `canResolveRequest`, `getAllAssignedRequests`, `getAssignedRequests`, `getCurrentReassignmentAttempt`, `getCurrentlyBeingReassignedRequest`, `getDelays`, `getFollowupRequestForCompletion`, `getId`, `getLocation`, `getMaximalDelayBetweenRetriesInTicks`, `getMaximalTries`, `getPriority`, `getRequestType`, `getRequesterDisplayName`, `isValid`, `onAssignedRequestBeingCancelled`, `onAssignedRequestCancelled`, `onColonyUpdate`, `onRequestedRequestCancelled`, `onRequestedRequestComplete`, `onSystemReset`, `resolveRequest`, `setCurrent`, `tick`, `updateData`, `updateManager` | `isValid`, `onColonyUpdate`, `resolveRequest`, `tick` |
| `StationRequestResolver` | `canResolveForBuilding`, `canResolveRequest` | — |
| `WarehouseConcreteRequestResolver` | `getWarehouseInternalCount`, `isValid` | `isValid` |

Всего: 1161 имён методов; совпадений имён: 84. Семантика не подтверждена.

## Статусы методов EntityAIWork

Методы перечислены по классу; сами рабочие AI пока не перенесены.

| Java-класс | Метод | Статус |
|---|---|---|
| `EntityAIWorkAlchemist` | `accelerateBrewingStand` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `addFuelToBrewingStand` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `checkBrewingStandFuel` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `checkForItems` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `checkIfAbleToSmelt` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `countOfBubblingBrewingStands` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `craft` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `decide` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `extractFromBrewingStandSlot` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `fillUpBrewingStand` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `getExtendedCount` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `getMaxUsableBrewingStands` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `getNetherwartDrops` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `getPositionOfBrewingStandToRetrieveFrom` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `getRecipe` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `harvestMistleToe` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `harvestNetherWart` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `hasWorkToDo` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `isFuelNeeded` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `retrieveBrewableFromBrewingStand` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkAlchemist` | `retrieveUsedFuel` | TODO(Port): `EntityAIWorkAlchemist` не перенесён |
| `EntityAIWorkBaker` | `craft` | TODO(Port): `EntityAIWorkBaker` не перенесён |
| `EntityAIWorkBaker` | `getCitizen` | TODO(Port): `EntityAIWorkBaker` не перенесён |
| `EntityAIWorkBaker` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkBaker` не перенесён |
| `EntityAIWorkBaker` | `getSmeltingStatName` | TODO(Port): `EntityAIWorkBaker` не перенесён |
| `EntityAIWorkBaker` | `isAfterDumpPickupAllowed` | TODO(Port): `EntityAIWorkBaker` не перенесён |
| `EntityAIWorkBeekeeper` | `breedAnimals` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `breedTwoAnimals` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `decideWhatToDo` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `equipBreedItem` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `equipItem` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `equipTool` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `getActionsDoneUntilDumping` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `getBeesInHives` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `getHiveToHarvest` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `getHoneyBottlesPerHarvest` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `getHoneycombsPerHarvest` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `getItemSlot` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `getToolSlot` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `harvestHoney` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `hasMaxAnimals` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `isReadyForBreeding` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `prepareForHerding` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `searchForAnimals` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `startWorkingAtOwnBuilding` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBeekeeper` | `walkingToAnimal` | TODO(Port): `EntityAIWorkBeekeeper` не перенесён |
| `EntityAIWorkBlacksmith` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkBlacksmith` не перенесён |
| `EntityAIWorkChef` | `getCraftingStatName` | TODO(Port): `EntityAIWorkChef` не перенесён |
| `EntityAIWorkChef` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkChef` не перенесён |
| `EntityAIWorkChef` | `getSmeltingStatName` | TODO(Port): `EntityAIWorkChef` не перенесён |
| `EntityAIWorkChickenHerder` | `breedAnimals` | TODO(Port): `EntityAIWorkChickenHerder` не перенесён |
| `EntityAIWorkChickenHerder` | `butcherAnimal` | TODO(Port): `EntityAIWorkChickenHerder` не перенесён |
| `EntityAIWorkChickenHerder` | `butcherAnimals` | TODO(Port): `EntityAIWorkChickenHerder` не перенесён |
| `EntityAIWorkChickenHerder` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkChickenHerder` не перенесён |
| `EntityAIWorkComposter` | `accelerateBarrels` | TODO(Port): `EntityAIWorkComposter` не перенесён |
| `EntityAIWorkComposter` | `complain` | TODO(Port): `EntityAIWorkComposter` не перенесён |
| `EntityAIWorkComposter` | `decideWhatToDo` | TODO(Port): `EntityAIWorkComposter` не перенесён |
| `EntityAIWorkComposter` | `fillBarrels` | TODO(Port): `EntityAIWorkComposter` не перенесён |
| `EntityAIWorkComposter` | `getActionsDoneUntilDumping` | TODO(Port): `EntityAIWorkComposter` не перенесён |
| `EntityAIWorkComposter` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkComposter` не перенесён |
| `EntityAIWorkComposter` | `getLootMultiplier` | TODO(Port): `EntityAIWorkComposter` не перенесён |
| `EntityAIWorkComposter` | `getMaterials` | TODO(Port): `EntityAIWorkComposter` не перенесён |
| `EntityAIWorkComposter` | `harvestBarrels` | TODO(Port): `EntityAIWorkComposter` не перенесён |
| `EntityAIWorkCook` | `canEat` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `checkForImportantJobs` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `extractFromFurnace` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `getActionsDoneUntilDumping` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `getSmeltAbleClass` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `isSmeltable` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `reachedMaxToKeep` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `requestSmeltable` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `serveFoodToCitizen` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `serveFoodToPlayer` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `shouldBeFed` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCook` | `startWorking` | TODO(Port): `EntityAIWorkCook` не перенесён |
| `EntityAIWorkCowboy` | `breedAnimals` | TODO(Port): `EntityAIWorkCowboy` не перенесён |
| `EntityAIWorkCowboy` | `butcherAnimals` | TODO(Port): `EntityAIWorkCowboy` не перенесён |
| `EntityAIWorkCowboy` | `decideWhatToDo` | TODO(Port): `EntityAIWorkCowboy` не перенесён |
| `EntityAIWorkCowboy` | `getButcheringAttackDamage` | TODO(Port): `EntityAIWorkCowboy` не перенесён |
| `EntityAIWorkCowboy` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkCowboy` не перенесён |
| `EntityAIWorkCowboy` | `getExtraItemsNeeded` | TODO(Port): `EntityAIWorkCowboy` не перенесён |
| `EntityAIWorkCowboy` | `milkCows` | TODO(Port): `EntityAIWorkCowboy` не перенесён |
| `EntityAIWorkCowboy` | `milkMooshrooms` | TODO(Port): `EntityAIWorkCowboy` не перенесён |
| `EntityAIWorkCowboy` | `updateRenderMetaData` | TODO(Port): `EntityAIWorkCowboy` не перенесён |
| `EntityAIWorkCrusher` | `craft` | TODO(Port): `EntityAIWorkCrusher` не перенесён |
| `EntityAIWorkCrusher` | `crush` | TODO(Port): `EntityAIWorkCrusher` не перенесён |
| `EntityAIWorkCrusher` | `decide` | TODO(Port): `EntityAIWorkCrusher` не перенесён |
| `EntityAIWorkCrusher` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkCrusher` не перенесён |
| `EntityAIWorkCrusher` | `hasWorkToDo` | TODO(Port): `EntityAIWorkCrusher` не перенесён |
| `EntityAIWorkDeliveryman` | `cannotHoldMoreItems` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `checkIfExecute` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `decide` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `deliver` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `dump` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `gatherIfInTileEntity` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `getAndCheckWareHouse` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `pickup` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `pickupFromBuilding` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `prepareDelivery` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `updateRenderMetaData` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDeliveryman` | `workerRequiresItem` | TODO(Port): `EntityAIWorkDeliveryman` не перенесён |
| `EntityAIWorkDyer` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkDyer` не перенесён |
| `EntityAIWorkEnchanter` | `decide` | TODO(Port): `EntityAIWorkEnchanter` не перенесён |
| `EntityAIWorkEnchanter` | `enchant` | TODO(Port): `EntityAIWorkEnchanter` не перенесён |
| `EntityAIWorkEnchanter` | `gatherAndDrain` | TODO(Port): `EntityAIWorkEnchanter` не перенесён |
| `EntityAIWorkEnchanter` | `getActionsDoneUntilDumping` | TODO(Port): `EntityAIWorkEnchanter` не перенесён |
| `EntityAIWorkEnchanter` | `getCraftingStatName` | TODO(Port): `EntityAIWorkEnchanter` не перенесён |
| `EntityAIWorkEnchanter` | `getEnchantedBookLevel` | TODO(Port): `EntityAIWorkEnchanter` не перенесён |
| `EntityAIWorkEnchanter` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkEnchanter` не перенесён |
| `EntityAIWorkEnchanter` | `hasWorkToDo` | TODO(Port): `EntityAIWorkEnchanter` не перенесён |
| `EntityAIWorkEnchanter` | `recordEnchantmentStats` | TODO(Port): `EntityAIWorkEnchanter` не перенесён |
| `EntityAIWorkEnchanter` | `resetDraining` | TODO(Port): `EntityAIWorkEnchanter` не перенесён |
| `EntityAIWorkFarmer` | `canGoIdle` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `canGoPlanting` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `checkIfShouldExecute` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `createCorrectFarmlandForSeed` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `decide` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `equipHoe` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `findHarvestableSurface` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `findHoeableSurface` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `findPlantableSurface` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `getActionRewardForCraftingSuccess` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `getActionsDoneUntilDumping` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `getBreakSpeedLevel` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `getCitizen` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `getHoeSlot` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `getLargestCell` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `getLevelDelay` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `getSurfacePos` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `harvestIfAble` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `hasWorkToDo` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `hoeIfAble` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `increaseBlockDrops` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `isCompost` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `isRightFarmLandForCrop` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `nextValidCell` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `onBlockDropReception` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `plantCrop` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `prepareForFarming` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `tryToPlant` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `updateRenderMetaData` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `wantInventoryDumped` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFarmer` | `workAtField` | TODO(Port): `EntityAIWorkFarmer` не перенесён |
| `EntityAIWorkFisherman` | `caughtFish` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `doFishing` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `equipRod` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `findNewWater` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `findWater` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `generateBonusLoot` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `getActionsDoneUntilDumping` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `getCitizen` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `getRodSlot` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `getToWater` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `hasFish` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `hasRodButNotEquipped` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `isFishHookStuck` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `isReadyToFish` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `playCaughtFishSound` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `playNeedRodSound` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `prepareForFishing` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `retrieveRod` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `searchWater` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `setRandomWater` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `startWorkingAtOwnBuilding` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `testRandomChance` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `throwOrRetrieveHook` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `throwRod` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `tryDifferentAngles` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `updateRenderMetaData` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFisherman` | `walkToWater` | TODO(Port): `EntityAIWorkFisherman` не перенесён |
| `EntityAIWorkFletcher` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkFletcher` не перенесён |
| `EntityAIWorkFlorist` | `areThereFlowersToGather` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkFlorist` | `checkOrEquipShears` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkFlorist` | `compost` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkFlorist` | `decide` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkFlorist` | `getActionsDoneUntilDumping` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkFlorist` | `getBlockMiningTime` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkFlorist` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkFlorist` | `getFirstNotCompostedLand` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkFlorist` | `getFlowerDropAtPos` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkFlorist` | `harvest` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkFlorist` | `holdEfficientTool` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkFlorist` | `updateRenderMetaData` | TODO(Port): `EntityAIWorkFlorist` не перенесён |
| `EntityAIWorkGlassblower` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkGlassblower` не перенесён |
| `EntityAIWorkHealer` | `cure` | TODO(Port): `EntityAIWorkHealer` не перенесён |
| `EntityAIWorkHealer` | `curePlayer` | TODO(Port): `EntityAIWorkHealer` не перенесён |
| `EntityAIWorkHealer` | `decide` | TODO(Port): `EntityAIWorkHealer` не перенесён |
| `EntityAIWorkHealer` | `freeCure` | TODO(Port): `EntityAIWorkHealer` не перенесён |
| `EntityAIWorkHealer` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkHealer` не перенесён |
| `EntityAIWorkHealer` | `getStateAfterPickUp` | TODO(Port): `EntityAIWorkHealer` не перенесён |
| `EntityAIWorkHealer` | `hasCureInInventory` | TODO(Port): `EntityAIWorkHealer` не перенесён |
| `EntityAIWorkHealer` | `recordTreatmentStats` | TODO(Port): `EntityAIWorkHealer` не перенесён |
| `EntityAIWorkHealer` | `requestCure` | TODO(Port): `EntityAIWorkHealer` не перенесён |
| `EntityAIWorkHealer` | `testRandomCureChance` | TODO(Port): `EntityAIWorkHealer` не перенесён |
| `EntityAIWorkHealer` | `wander` | TODO(Port): `EntityAIWorkHealer` не перенесён |
| `EntityAIWorkLumberjack` | `checkIfStuck` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `chopTree` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `chopWood` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `decide` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `fillItemsList` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `findSaplingSlot` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `findTree` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `findTrees` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `gathering` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `gathering2` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `getActionRewardForCraftingSuccess` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `getActionsDoneUntilDumping` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `getWorkingPosition` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `hasLogs` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `hasWorkToDo` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `increaseBlockDrops` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `isCorrectSapling` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `isItemWorthPickingUp` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `isOnSapling` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `isPassable` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `isStackLog` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `mineIfEqualsBlockTag` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `onBlockDropReception` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `placeSaplings` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `plantSapling` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `prepareForWoodcutting` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `setNewTree` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `startWorkingAtOwnBuilding` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `tryUnstuck` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `updateRenderMetaData` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `waitBeforeCheckingAgain` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkLumberjack` | `walkToTree` | TODO(Port): `EntityAIWorkLumberjack` не перенесён |
| `EntityAIWorkMechanic` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkMechanic` не перенесён |
| `EntityAIWorkNether` | `attemptToEat` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `canBeInterrupted` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `checkAndRequestArmor` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `checkAndRequestFood` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `checkHeal` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `closePortal` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `decide` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `equipArmor` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `findItem` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `findTool` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `getEdiblesList` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `getStateAfterPickUp` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `goToVault` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `hasWorkToDo` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `leaveForNether` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `logAllEquipment` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `openPortal` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `returnFromNether` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `setEquipSlot` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `stayInNether` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `updateRenderMetaData` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `useFlintAndSteel` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkNether` | `xpOnDrop` | TODO(Port): `EntityAIWorkNether` не перенесён |
| `EntityAIWorkPlanter` | `canGoIdle` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `checkIfItemsUnavailable` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `decide` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `decideFieldWork` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `getActionsDoneUntilDumping` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `getCurrentField` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `getStateAfterPickUp` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `handleBonemealAction` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `handleMiningAction` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `handlePlantingAction` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `hasWorkToDo` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `moveToField` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `onBlockDropReception` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `pickField` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `prepare` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `resetActiveField` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `returnToBuilding` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `updateRenderMetaData` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPlanter` | `workField` | TODO(Port): `EntityAIWorkPlanter` не перенесён |
| `EntityAIWorkPupil` | `decide` | TODO(Port): `EntityAIWorkPupil` не перенесён |
| `EntityAIWorkPupil` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkPupil` не перенесён |
| `EntityAIWorkPupil` | `recess` | TODO(Port): `EntityAIWorkPupil` не перенесён |
| `EntityAIWorkPupil` | `startWorkingAtOwnBuilding` | TODO(Port): `EntityAIWorkPupil` не перенесён |
| `EntityAIWorkPupil` | `study` | TODO(Port): `EntityAIWorkPupil` не перенесён |
| `EntityAIWorkRabbitHerder` | `butcherAnimal` | TODO(Port): `EntityAIWorkRabbitHerder` не перенесён |
| `EntityAIWorkRabbitHerder` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkRabbitHerder` не перенесён |
| `EntityAIWorkRabbitHerder` | `updateRenderMetaData` | TODO(Port): `EntityAIWorkRabbitHerder` не перенесён |
| `EntityAIWorkResearcher` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkResearcher` не перенесён |
| `EntityAIWorkResearcher` | `startWorkingAtOwnBuilding` | TODO(Port): `EntityAIWorkResearcher` не перенесён |
| `EntityAIWorkResearcher` | `study` | TODO(Port): `EntityAIWorkResearcher` не перенесён |
| `EntityAIWorkSawmill` | `craft` | TODO(Port): `EntityAIWorkSawmill` не перенесён |
| `EntityAIWorkSawmill` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkSawmill` не перенесён |
| `EntityAIWorkShepherd` | `decideWhatToDo` | TODO(Port): `EntityAIWorkShepherd` не перенесён |
| `EntityAIWorkShepherd` | `dyeSheepChance` | TODO(Port): `EntityAIWorkShepherd` не перенесён |
| `EntityAIWorkShepherd` | `findShearableSheep` | TODO(Port): `EntityAIWorkShepherd` не перенесён |
| `EntityAIWorkShepherd` | `getButcheringAttackDamage` | TODO(Port): `EntityAIWorkShepherd` не перенесён |
| `EntityAIWorkShepherd` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkShepherd` не перенесён |
| `EntityAIWorkShepherd` | `getExtraToolsNeeded` | TODO(Port): `EntityAIWorkShepherd` не перенесён |
| `EntityAIWorkShepherd` | `shearSheep` | TODO(Port): `EntityAIWorkShepherd` не перенесён |
| `EntityAIWorkSifter` | `decide` | TODO(Port): `EntityAIWorkSifter` не перенесён |
| `EntityAIWorkSifter` | `getActionsDoneUntilDumping` | TODO(Port): `EntityAIWorkSifter` не перенесён |
| `EntityAIWorkSifter` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkSifter` не перенесён |
| `EntityAIWorkSifter` | `hasWorkToDo` | TODO(Port): `EntityAIWorkSifter` не перенесён |
| `EntityAIWorkSifter` | `sift` | TODO(Port): `EntityAIWorkSifter` не перенесён |
| `EntityAIWorkSmelter` | `breakOres` | TODO(Port): `EntityAIWorkSmelter` не перенесён |
| `EntityAIWorkSmelter` | `checkForImportantJobs` | TODO(Port): `EntityAIWorkSmelter` не перенесён |
| `EntityAIWorkSmelter` | `extractFromFurnace` | TODO(Port): `EntityAIWorkSmelter` не перенесён |
| `EntityAIWorkSmelter` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkSmelter` не перенесён |
| `EntityAIWorkSmelter` | `getSmeltAbleClass` | TODO(Port): `EntityAIWorkSmelter` не перенесён |
| `EntityAIWorkSmelter` | `isSmeltable` | TODO(Port): `EntityAIWorkSmelter` не перенесён |
| `EntityAIWorkSmelter` | `requestSmeltable` | TODO(Port): `EntityAIWorkSmelter` не перенесён |
| `EntityAIWorkStablemaster` | `attachHorse` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `breedAnimals` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `canBreedChildren` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `chanceToButcher` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `checkForToolOrWeapon` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `convertMount` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `countCurrentMounts` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `decideWhatToDo` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `detachHorse` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `effectsAtHorse` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `feedHorse` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `findNearbyUnstabledHorses` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `gatherMounts` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `getExtraToolsNeeded` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `readyMount` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `readyMountForCombat` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStablemaster` | `tick` | TODO(Port): `EntityAIWorkStablemaster` не перенесён |
| `EntityAIWorkStoneSmeltery` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkStoneSmeltery` не перенесён |
| `EntityAIWorkStonemason` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkStonemason` не перенесён |
| `EntityAIWorkSwineHerder` | `getButcheringAttackDamage` | TODO(Port): `EntityAIWorkSwineHerder` не перенесён |
| `EntityAIWorkSwineHerder` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkSwineHerder` не перенесён |
| `EntityAIWorkSwineHerder` | `updateRenderMetaData` | TODO(Port): `EntityAIWorkSwineHerder` не перенесён |
| `EntityAIWorkTeacher` | `decide` | TODO(Port): `EntityAIWorkTeacher` не перенесён |
| `EntityAIWorkTeacher` | `getActionsDoneUntilDumping` | TODO(Port): `EntityAIWorkTeacher` не перенесён |
| `EntityAIWorkTeacher` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkTeacher` не перенесён |
| `EntityAIWorkTeacher` | `requestPaper` | TODO(Port): `EntityAIWorkTeacher` не перенесён |
| `EntityAIWorkTeacher` | `startWorkingAtOwnBuilding` | TODO(Port): `EntityAIWorkTeacher` не перенесён |
| `EntityAIWorkTeacher` | `teach` | TODO(Port): `EntityAIWorkTeacher` не перенесён |
| `EntityAIWorkTeacher` | `teachPupil` | TODO(Port): `EntityAIWorkTeacher` не перенесён |
| `EntityAIWorkUndertaker` | `buryCitizen` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `digGrave` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `digIfAble` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `emptyGrave` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `equipShovel` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `getCitizen` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `getExpectedBuildingClass` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `getResurrectChance` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `getShovelSlot` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `getTotemResurrectChance` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `startWorking` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `tryResurrect` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `unequip` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `wander` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |
| `EntityAIWorkUndertaker` | `wantInventoryDumped` | TODO(Port): `EntityAIWorkUndertaker` не перенесён |

Статусов AI-методов: 356.

# Группа 6: инвентаризация методов Java

Создано `tools/group6_methods.py`; охват — пакеты запросов, рецептов, исследований,
квестов, инициализаторов и перечисленные сетевые/событийные классы.

**Не проверено** не означает отсутствие переноса: совпадение имён не доказывает
совместимость. `частично` указывает на проверенный фрагмент, не на полную Java-паритетность.
Пути Rust в основаниях относительны `examples/ports/minecolonies/src/`.
Перегрузки с одинаковым именем объединены; вложенные классы и конструкторы не перечисляются.

## Подключение эффектов исследований

Эффекты пересчитываются из завершённых исследований при чтении (`research_effects.rs`).
Полный перечень Java-констант и оставшихся потребителей — в `docs/group6-effects.md`.
Проверенные потребители: ограничение жителей (`citizens.rs`), насыщение (`citizen/eat.rs`),
продление рабочего дня (`citizen/sleep.rs`), ограничения строительства (`build_request.rs`),
увеличение инвентаря жителей при сохранении (`colony_manager.rs::save_citizen`).
Это не означает, что остальные эффекты подключены.

- `effects/happinessmultiplier` подключён к представлениям жителя и колонии через
  `citizen/happiness_runtime.rs::current`. TODO(Port) группа 5: живые факторы здоровья,
  еды, сна и социальных условий; пока используются их последние сохранённые значения.
- `effects/walkingmultiplier` и `effects/healthaddition` применяются к загруженным
  жителям при присоединении и на исследовательском проходе; `air`, `railsunlock`,
  `vinesunlock` ограничены API движка — см. `docs/library-gaps.md`, группа 17.
- `effects/healingsaturationlimitaddition` и `effects/regenerationmultiplier`
  применяются при восстановлении жителя через `citizen/healing.rs`. TODO(Port)
  группа 5: остальные эффекты `EntityCitizen.updateHealing` и точный жизненный цикл.
- TODO(Port) группа 5: `effects/levelingmultiplier` — формула есть в
  `minecolonies-colony/src/citizen/skills.rs`, но нет runtime-вызова начисления рабочего опыта.
- TODO(Port) группа 4: `effects/minimumstockmultiplier` и `effects/min_order` —
  модель минимального запаса есть в `minecolonies-colony/src/storage.rs`, runtime-проверка запаса не подключена.
- TODO(Port) группа 4/5: проверить и подключить остальные идентификаторы из
  `api/research/util/ResearchConstants.java` к соответствующим потребителям; наличие категории
  в снимке ещё не означает действия эффекта.
- Продвижение исследований уже выполняется в `research_runtime.rs::tick`; отдельной механики
  межколониального распространения исследования по поиску в Java-исходниках не обнаружено.
- Мгновенные бесплатные автоматические исследования проверяются на исследовательском
  проходе. TODO(Port) группа 6: вызывать `ResearchManager.checkAutoStartResearch`
  непосредственно при загрузке/завершении строительства; обработать объявления платных,
  немгновенные и творческий режим.
- TODO(Port) группа 6: после завершения исследования передавать его ID в
  `quest_runtime.rs` (`QuestObjectiveEventHandler.onResearchComplete`) и отправлять
  уведомление игрокам; сейчас вычисление эффектов не запускает эти побочные действия.

| Java-файл | Метод | Статус | Основание / ограничение |
|---|---|---|---|
| `api/colony/requestsystem/StandardFactoryController.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/StandardFactoryController.java` | `getFactoryForIO` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/StandardFactoryController.java` | `getFactoryForInput` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/StandardFactoryController.java` | `getFactoryForOutput` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/StandardFactoryController.java` | `getFactoryForSerializationId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/StandardFactoryController.java` | `getInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/StandardFactoryController.java` | `getMatchingOverrideHandler` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/StandardFactoryController.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/StandardFactoryController.java` | `registerNewFactory` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/StandardFactoryController.java` | `registerNewTypeOverrideHandler` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/StandardFactoryController.java` | `reset` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/StandardFactoryController.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IAssignmentDataStore.java` | `getAssignmentForValue` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IAssignmentDataStore.java` | `getAssignments` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IDataStore.java` | `getId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IDataStore.java` | `setId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IDataStoreManager.java` | `get` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IDataStoreManager.java` | `remove` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IDataStoreManager.java` | `removeAll` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IIdentitiesDataStore.java` | `getIdentities` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IRequestSystemBuildingDataStore.java` | `getCitizensByRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IRequestSystemBuildingDataStore.java` | `getCompletedRequestsByCitizen` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IRequestSystemBuildingDataStore.java` | `getOpenRequestsByCitizen` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IRequestSystemBuildingDataStore.java` | `getOpenRequestsByRequestableType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IRequestSystemBuildingDataStore.java` | `moveToSyncCitizen` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IRequestSystemCrafterJobDataStore.java` | `getAssignedTasks` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IRequestSystemCrafterJobDataStore.java` | `getQueue` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IRequestSystemDeliveryManJobDataStore.java` | `getOngoingDeliveries` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/data/IRequestSystemDeliveryManJobDataStore.java` | `getQueue` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactoryController.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactoryController.java` | `deserializeList` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactoryController.java` | `getFactoryForIO` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactoryController.java` | `getFactoryForInput` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactoryController.java` | `getFactoryForOutput` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactoryController.java` | `getFactoryForSerializationId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactoryController.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactoryController.java` | `registerNewFactory` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactoryController.java` | `registerNewTypeOverrideHandler` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactoryController.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/IFactoryController.java` | `serializeList` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/ITypeOverrideHandler.java` | `getOutputType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/ITypeOverrideHandler.java` | `matches` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/IntegerFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/IntegerFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/IntegerFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/IntegerFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/IntegerFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/IntegerFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/TypeTokenFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/TypeTokenFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/TypeTokenFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/TypeTokenFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/TypeTokenFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/factory/standard/TypeTokenFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/location/ILocatable.java` | `getLocation` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/location/ILocation.java` | `getDimension` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/location/ILocation.java` | `getInDimensionLocation` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/location/ILocation.java` | `isReachableFromLocation` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/location/ILocationFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IProviderHandler.java` | `getManager` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IProviderHandler.java` | `getRegisteredResolvers` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IProviderHandler.java` | `registerProvider` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IProviderHandler.java` | `removeProvider` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `assignRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `assignRequestDefault` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `cleanRequestData` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `createRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `getManager` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `getRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `getRequestOrNull` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `getRequestsMadeByRequester` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `isAssigned` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `onChildRequestCancelled` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `onRequestCancelled` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `onRequestCancelledDirectly` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `onRequestCompleted` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `onRequestOverruled` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `onRequestResolved` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `processDirectCancellationAndNotifyRequesterOf` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `processDirectCancellationOf` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `reassignRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `registerRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `removeRequester` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IRequestHandler.java` | `resolveRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `addRequestToResolver` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `getManager` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `getRequestsAssignedToResolver` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `getResolver` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `getResolverForRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `isBeingRemoved` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `onColonyUpdate` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `processResolverForRemoval` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `registerResolver` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `registerResolvers` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `removeRequestFromResolver` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `removeResolver` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `removeResolverInternal` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IResolverHandler.java` | `removeResolvers` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/ITokenHandler.java` | `generateNewToken` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/ITokenHandler.java` | `getManager` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IUpdateHandler.java` | `getCurrentVersion` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IUpdateHandler.java` | `getManager` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/management/IUpdateHandler.java` | `handleUpdate` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `assignRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `createAndAssignRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `createRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `getColony` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `getDataStoreManager` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `getFactoryController` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `getPlayerResolver` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `getRequestForToken` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `getResolverForRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `getResolverForToken` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `getRetryingRequestResolver` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `isDirty` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `log` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `markDirty` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `onColonyUpdate` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `onProviderAddedToColony` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `onProviderRemovedFromColony` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `onRequesterRemovedFromColony` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `overruleRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `reassignRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `reset` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `setDirty` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/IRequestManager.java` | `updateRequestState` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/RequestMappingHandler.java` | `getRequestableMappings` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/manager/RequestMappingHandler.java` | `registerRequestableTypeMapping` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `addChild` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `addChildren` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `addDelivery` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `canBeDelivered` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `childStateUpdated` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getChildren` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getDeliveries` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getDisplayIcon` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getDisplayStacks` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getLongDisplayString` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getParent` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getRequestOfType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getRequester` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getResolverToolTip` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getShortDisplayString` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getState` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getStrategy` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `getType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `hasChildren` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `hasParent` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `hasResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `overrideCurrentDeliveries` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `removeChild` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `removeChildren` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `resetDeliveries` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `setParent` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `setResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequest.java` | `setState` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/IRequestFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/RequestState.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/RequestState.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/request/RequestUtils.java` | `requestChainNeedsPlayer` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Burnable.java` | `copyWithCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Burnable.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Burnable.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Burnable.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Burnable.java` | `getMinimumCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Burnable.java` | `getResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Burnable.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Burnable.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Burnable.java` | `matches` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Burnable.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Burnable.java` | `setResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `canBeResolvedByBuilding` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `copyWithCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `getExclusionList` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `getMinimumCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `getResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `matches` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Food.java` | `setResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IConcreteDeliverable.java` | `getRequestedItems` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IDeliverable.java` | `canBeResolvedByBuilding` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IDeliverable.java` | `copyWithCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IDeliverable.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IDeliverable.java` | `getMinimumCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IDeliverable.java` | `getResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IDeliverable.java` | `matches` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IDeliverable.java` | `setResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/INonExhaustiveDeliverable.java` | `getLeftOver` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IRequestable.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IStackBasedTask.java` | `getDisplayCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IStackBasedTask.java` | `getDisplayPrefix` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/IStackBasedTask.java` | `getTaskStack` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/MinimumStack.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/MinimumStack.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/MinimumStack.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `copyWithCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `getMinimumCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `getResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `getTag` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `matches` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/RequestTag.java` | `setResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `canBeResolvedByBuilding` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `copyWithCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `getMinimumCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `getRequestedItems` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `getResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `getStack` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `matchDamage` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `matchNBT` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `matches` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `setCanBeResolvedByBuilding` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Stack.java` | `setResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `copyWithCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `getDescription` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `getLeftOver` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `getMinimumCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `getRequestedItems` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `getResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `getStacks` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `matches` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `setResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/StackList.java` | `tagToStacks` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `copyWithCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `getEquipmentType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `getMaxLevel` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `getMinLevel` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `getMinimumCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `getResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `isArmor` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `matches` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/Tool.java` | `setResult` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/AbstractCrafting.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/AbstractCrafting.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/AbstractCrafting.java` | `getMinCount` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/AbstractCrafting.java` | `getRecipeID` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/AbstractCrafting.java` | `getStack` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/AbstractCrafting.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/PrivateCrafting.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/PrivateCrafting.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/PrivateCrafting.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/PublicCrafting.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/PublicCrafting.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/crafting/PublicCrafting.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/AbstractDeliverymanRequestable.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/AbstractDeliverymanRequestable.java` | `getDefaultDeliveryPriority` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/AbstractDeliverymanRequestable.java` | `getMaxAgingPriority` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/AbstractDeliverymanRequestable.java` | `getMaxBuildingPriority` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/AbstractDeliverymanRequestable.java` | `getPlayerActionPriority` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/AbstractDeliverymanRequestable.java` | `getPriority` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/AbstractDeliverymanRequestable.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/AbstractDeliverymanRequestable.java` | `incrementPriorityDueToAging` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/AbstractDeliverymanRequestable.java` | `scaledPriority` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Delivery.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Delivery.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Delivery.java` | `getStack` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Delivery.java` | `getStart` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Delivery.java` | `getTarget` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Delivery.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Delivery.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Delivery.java` | `toString` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/IDeliverymanRequestable.java` | `getPriority` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/IDeliverymanRequestable.java` | `incrementPriorityDueToAging` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Pickup.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Pickup.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Pickup.java` | `getDay` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Pickup.java` | `getQuantity` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Pickup.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Pickup.java` | `setDay` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Pickup.java` | `setQuantity` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requestable/deliveryman/Pickup.java` | `toString` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requester/IRequester.java` | `getId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requester/IRequester.java` | `getLocation` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requester/IRequester.java` | `getRequesterDisplayName` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requester/IRequester.java` | `onRequestedRequestCancelled` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/requester/IRequester.java` | `onRequestedRequestComplete` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IQueuedRequestResolver.java` | `getAllAssignedRequests` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IQueuedRequestResolver.java` | `onSystemReset` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `attemptResolveRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `canResolveRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `getFollowupRequestForCompletion` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `getPriority` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `getRequestType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `getSuitabilityMetric` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `isValid` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `onAssignedRequestBeingCancelled` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `onAssignedRequestCancelled` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `onColonyUpdate` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `onRequestAssigned` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolver.java` | `resolveRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolverProvider.java` | `getId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/IRequestResolverProvider.java` | `getResolvers` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/retrying/IRetryingRequestResolver.java` | `getCurrentReassignmentAttempt` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/retrying/IRetryingRequestResolver.java` | `getCurrentlyBeingReassignedRequest` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/retrying/IRetryingRequestResolver.java` | `getMaximalDelayBetweenRetriesInTicks` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/retrying/IRetryingRequestResolver.java` | `getMaximalTries` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/retrying/IRetryingRequestResolver.java` | `isReassigning` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/resolver/retrying/IRetryingRequestResolver.java` | `updateManager` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/AbstractTokenFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/AbstractTokenFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/AbstractTokenFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/IToken.java` | `getIdentifier` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/ITokenFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/InitializedTokenFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/InitializedTokenFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/InitializedTokenFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/RandomSeededTokenFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/RandomSeededTokenFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/RandomSeededTokenFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/StandardToken.java` | `equals` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/StandardToken.java` | `getIdentifier` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/StandardToken.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/StandardToken.java` | `toString` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/StandardTokenFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/StandardTokenFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/colony/requestsystem/token/StandardTokenFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `api/crafting/AbstractRecipeType.java` | `getId` | не проверено | требуется сверка реализации |
| `api/crafting/AbstractRecipeType.java` | `getOutputDisplayStacks` | не проверено | требуется сверка реализации |
| `api/crafting/AbstractRecipeType.java` | `getRecipe` | не проверено | требуется сверка реализации |
| `api/crafting/ClassicRecipe.java` | `getId` | не проверено | требуется сверка реализации |
| `api/crafting/ClassicRecipe.java` | `getOutputDisplayStacks` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `assemble` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `calculateIngredientCount` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `canCraftInDimensions` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `getFermentTime` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `getId` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `getIngredients` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `getInput` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `getResultItem` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `getSerializer` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `getStrength` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `getType` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `individualize` | не проверено | требуется сверка реализации |
| `api/crafting/CompostRecipe.java` | `matches` | не проверено | требуется сверка реализации |
| `api/crafting/CountedIngredient.java` | `getChild` | не проверено | требуется сверка реализации |
| `api/crafting/CountedIngredient.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/crafting/CountedIngredient.java` | `getItems` | не проверено | требуется сверка реализации |
| `api/crafting/CountedIngredient.java` | `getSerializer` | не проверено | требуется сверка реализации |
| `api/crafting/CountedIngredient.java` | `toJson` | не проверено | требуется сверка реализации |
| `api/crafting/ExactMatchItemStorage.java` | `equals` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `IngredientStacks` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `builder` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `compareTo` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `emptyList` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `equals` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getAdditionalOutputs` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getAllMultiOutputs` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getGridSize` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getInputs` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getIntermediate` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getLevelSort` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getLootTable` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getPrimaryOutput` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getRecipeId` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getRequiredEntity` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getRequiredTool` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getRestrictions` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `getStacks` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `matchesInput` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `matchesOutput` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `merge` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `of` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `setCount` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `toString` | не проверено | требуется сверка реализации |
| `api/crafting/GenericRecipe.java` | `values` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getAdditionalOutputs` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getAllMultiOutputs` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getGridSize` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getInputs` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getIntermediate` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getLevelSort` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getLootTable` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getPrimaryOutput` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getRecipeId` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getRequiredEntity` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getRequiredTool` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `getRestrictions` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `matchesInput` | не проверено | требуется сверка реализации |
| `api/crafting/IGenericRecipe.java` | `matchesOutput` | не проверено | требуется сверка реализации |
| `api/crafting/IImmutableItemStorageFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/crafting/IItemStorageFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeManager.java` | `addRecipe` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeManager.java` | `checkOrAddRecipe` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeManager.java` | `getRecipe` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeManager.java` | `getRecipeId` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeManager.java` | `getRecipes` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeManager.java` | `read` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeManager.java` | `registerUse` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeManager.java` | `reset` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeManager.java` | `write` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `canFullFillRecipe` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `fullFillRecipe` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `fullfillRecipe` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `fullfillRecipeAndCopy` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getAlternateOutputs` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getClassicForMultiOutput` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getCleanedInput` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getCraftingTools` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getCraftingToolsAndSecondaryOutputs` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getGridSize` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getInput` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getIntermediate` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getLootTable` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getPrimaryOutput` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getRecipeSource` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getRecipeType` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getRequiredTool` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getSecondaryOutputs` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorage.java` | `getToken` | не проверено | требуется сверка реализации |
| `api/crafting/IRecipeStorageFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/crafting/ImmutableItemStorage.java` | `setAmount` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `copy` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `equals` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `getAmount` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `getDamageValue` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `getItem` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `getItemStack` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `getItemStackOfListMatchingPredicate` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `getRemainingDurablityValue` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `ignoreDamageValue` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `ignoreNBT` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `isEmpty` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `matchDefinitionEquals` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `setAmount` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `toImmutable` | не проверено | требуется сверка реализации |
| `api/crafting/ItemStorage.java` | `toString` | не проверено | требуется сверка реализации |
| `api/crafting/MultiOutputRecipe.java` | `getId` | не проверено | требуется сверка реализации |
| `api/crafting/MultiOutputRecipe.java` | `getOutputDisplayStacks` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeCraftingType.java` | `findRecipes` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeCraftingType.java` | `tryAddingVanillaRecipe` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `builder` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `canFulfillItemStorage` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `canFullFillRecipe` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `checkForFreeSpace` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `equals` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `fullfillRecipeAndCopy` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getAlternateOutputs` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getClassicForMultiOutput` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getCleanedInput` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getCraftingTools` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getCraftingToolsAndSecondaryOutputs` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getGridSize` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getInput` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getIntermediate` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getLootTable` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getPrimaryOutput` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getRecipeSource` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getRecipeType` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getRequiredTool` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getSecondaryOutputs` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `getToken` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `hashableItemStackList` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `insertCraftedItems` | не проверено | требуется сверка реализации |
| `api/crafting/RecipeStorage.java` | `processInputsAndTools` | не проверено | требуется сверка реализации |
| `api/crafting/ZeroWasteRecipe.java` | `build` | не проверено | требуется сверка реализации |
| `api/crafting/ZeroWasteRecipe.java` | `getRemainingItems` | не проверено | требуется сверка реализации |
| `api/crafting/ZeroWasteRecipe.java` | `getSerializer` | не проверено | требуется сверка реализации |
| `api/crafting/registry/CraftingType.java` | `equals` | не проверено | требуется сверка реализации |
| `api/crafting/registry/CraftingType.java` | `findRecipes` | не проверено | требуется сверка реализации |
| `api/crafting/registry/CraftingType.java` | `hashCode` | не проверено | требуется сверка реализации |
| `api/crafting/registry/RecipeTypeEntry.java` | `getHandlerProducer` | не проверено | требуется сверка реализации |
| `api/quests/IDialogueObjectiveTemplate.java` | `getDialogueTree` | не проверено | требуется сверка реализации |
| `api/quests/IFinalQuestDialogueAnswer.java` | `applyToQuest` | не проверено | требуется сверка реализации |
| `api/quests/IObjectiveInstance.java` | `getMissingQuantity` | не проверено | требуется сверка реализации |
| `api/quests/IObjectiveInstance.java` | `isFulfilled` | не проверено | требуется сверка реализации |
| `api/quests/IQuestDeliveryObjective.java` | `getReadyDialogueTree` | не проверено | требуется сверка реализации |
| `api/quests/IQuestDeliveryObjective.java` | `hasItem` | не проверено | требуется сверка реализации |
| `api/quests/IQuestDeliveryObjective.java` | `tryDiscountItem` | не проверено | требуется сверка реализации |
| `api/quests/IQuestGiver.java` | `assignQuest` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `advanceObjective` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `getAssignedPlayer` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `getColony` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `getCurrentObjectiveInstance` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `getId` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `getObjectiveIndex` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `getParticipant` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `getParticipants` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `getQuestGiver` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `getQuestGiverId` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `getQuestTarget` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `isValid` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `onCompletion` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `onDeletion` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `onStart` | не проверено | требуется сверка реализации |
| `api/quests/IQuestInstance.java` | `onWorldLoad` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `alterReputation` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `attemptAcceptQuest` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `completeQuest` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `deleteQuest` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `deserialize` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `getAvailableOrInProgressQuest` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `getAvailableQuests` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `getFinishedQuests` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `getInProgressQuests` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `getReputation` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `injectAvailableQuest` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `isUnlocked` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `markDirty` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `onColonyTick` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `onWorldLoad` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `serialize` | не проверено | требуется сверка реализации |
| `api/quests/IQuestManager.java` | `unlockQuest` | не проверено | требуется сверка реализации |
| `api/quests/IQuestObjectiveTemplate.java` | `createObjectiveInstance` | не проверено | требуется сверка реализации |
| `api/quests/IQuestObjectiveTemplate.java` | `getProgressText` | не проверено | требуется сверка реализации |
| `api/quests/IQuestObjectiveTemplate.java` | `getRewardUnlocks` | не проверено | требуется сверка реализации |
| `api/quests/IQuestObjectiveTemplate.java` | `getTarget` | не проверено | требуется сверка реализации |
| `api/quests/IQuestObjectiveTemplate.java` | `onCancellation` | не проверено | требуется сверка реализации |
| `api/quests/IQuestObjectiveTemplate.java` | `onWorldLoad` | не проверено | требуется сверка реализации |
| `api/quests/IQuestObjectiveTemplate.java` | `startObjective` | не проверено | требуется сверка реализации |
| `api/quests/IQuestParticipant.java` | `addQuestParticipation` | не проверено | требуется сверка реализации |
| `api/quests/IQuestParticipant.java` | `getName` | не проверено | требуется сверка реализации |
| `api/quests/IQuestParticipant.java` | `isParticipantOfQuest` | не проверено | требуется сверка реализации |
| `api/quests/IQuestParticipant.java` | `onQuestDeletion` | не проверено | требуется сверка реализации |
| `api/quests/IQuestParticipant.java` | `openDialogue` | не проверено | требуется сверка реализации |
| `api/quests/IQuestRewardTemplate.java` | `applyReward` | не проверено | требуется сверка реализации |
| `api/quests/IQuestTemplate.java` | `attemptStart` | не проверено | требуется сверка реализации |
| `api/quests/IQuestTemplate.java` | `getMaxOccurrence` | не проверено | требуется сверка реализации |
| `api/quests/IQuestTemplate.java` | `getName` | не проверено | требуется сверка реализации |
| `api/quests/IQuestTemplate.java` | `getObjective` | не проверено | требуется сверка реализации |
| `api/quests/IQuestTemplate.java` | `getObjectiveCount` | не проверено | требуется сверка реализации |
| `api/quests/IQuestTemplate.java` | `getParents` | не проверено | требуется сверка реализации |
| `api/quests/IQuestTemplate.java` | `getQuestTimeout` | не проверено | требуется сверка реализации |
| `api/quests/IQuestTemplate.java` | `unlockQuestRewards` | не проверено | требуется сверка реализации |
| `api/quests/IQuestTriggerTemplate.java` | `canTriggerQuest` | не проверено | требуется сверка реализации |
| `api/quests/IQuestTriggerTemplate.java` | `matchNbt` | не проверено | требуется сверка реализации |
| `api/quests/ITriggerReturnData.java` | `getContent` | не проверено | требуется сверка реализации |
| `api/quests/ITriggerReturnData.java` | `isPositive` | не проверено | требуется сверка реализации |
| `api/quests/registries/QuestRegistries.java` | `getDialogueAnswerResultRegistry` | не проверено | требуется сверка реализации |
| `api/quests/registries/QuestRegistries.java` | `getQuestObjectiveRegistry` | не проверено | требуется сверка реализации |
| `api/quests/registries/QuestRegistries.java` | `getQuestRewardsRegistry` | не проверено | требуется сверка реализации |
| `api/quests/registries/QuestRegistries.java` | `getQuestTriggerRegistry` | не проверено | требуется сверка реализации |
| `api/research/AbstractResearchProvider.java` | `addLanguageKeySafe` | не проверено | требуется сверка реализации |
| `api/research/AbstractResearchProvider.java` | `generateAll` | не проверено | требуется сверка реализации |
| `api/research/AbstractResearchProvider.java` | `getName` | не проверено | требуется сверка реализации |
| `api/research/AbstractResearchProvider.java` | `getResearchBranchCollection` | не проверено | требуется сверка реализации |
| `api/research/AbstractResearchProvider.java` | `getResearchCollection` | не проверено | требуется сверка реализации |
| `api/research/AbstractResearchProvider.java` | `getResearchEffectCollection` | не проверено | требуется сверка реализации |
| `api/research/AbstractResearchProvider.java` | `run` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `addChild` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `addCost` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `addEffect` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `addRequirement` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `canDisplay` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `canResearch` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `getBranch` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `getChildren` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `getCostList` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `getDepth` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `getEffects` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `getId` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `getName` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `getParent` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `getResearchRequirements` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `getSortOrder` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `getSubtitle` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `hasEnoughResources` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `hasOnlyChild` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `hasResearchedChild` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `isAutostart` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `isHidden` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `isImmutable` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `isInstant` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `isPlayerResearchMatch` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `isUniversityResearchMatch` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearch.java` | `startResearch` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchBranch.java` | `getBaseTime` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchBranch.java` | `getHidden` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchBranch.java` | `getHoursTime` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchBranch.java` | `getName` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchBranch.java` | `getSortOrder` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchBranch.java` | `getSubtitle` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchBranch.java` | `getType` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchBranch.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `addBranchData` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `addResearch` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `getAutostartResearches` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `getBranchData` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `getBranches` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `getEffectsForResearch` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `getInstance` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `getPrimaryResearch` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `getResearch` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `getResearchForEffect` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `getResearchResetCosts` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `handleGlobalResearchTreeMessage` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `hasResearch` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `hasResearchEffect` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `isResearchRequirementsFulfilled` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `reset` | не проверено | требуется сверка реализации |
| `api/research/IGlobalResearchTree.java` | `sendGlobalResearchTreePackets` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearch.java` | `getBranch` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearch.java` | `getDepth` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearch.java` | `getId` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearch.java` | `getProgress` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearch.java` | `getState` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearch.java` | `research` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearch.java` | `setProgress` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearch.java` | `setState` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearchTree.java` | `addResearch` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearchTree.java` | `attemptBeginResearch` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearchTree.java` | `attemptResetResearch` | частично | research_messages.rs::start; отмена незавершённого и creative-сброс, TODO(Port) группа 6: сброс завершённого с оплатой |
| `api/research/ILocalResearchTree.java` | `branchFinishedHighestLevel` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearchTree.java` | `finishResearch` | частично | minecolonies-research/src/local.rs::ColonyResearch::finish; TODO(Port) группа 6: событие завершения квестов |
| `api/research/ILocalResearchTree.java` | `getCompletedList` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearchTree.java` | `getResearch` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearchTree.java` | `getResearchInProgress` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearchTree.java` | `hasCompletedResearch` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearchTree.java` | `isComplete` | не проверено | требуется сверка реализации |
| `api/research/ILocalResearchTree.java` | `readFromNBT` | частично | research_nbt.rs::load_tree; миграция namespace, TODO(Port) группа 6: уведомления квестов |
| `api/research/ILocalResearchTree.java` | `writeToNBT` | частично | research_nbt.rs::save_tree; сохранение расширений и проверка неоднозначных записей |
| `api/research/IResearchCost.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/research/IResearchCost.java` | `getItems` | не проверено | требуется сверка реализации |
| `api/research/IResearchCost.java` | `getTranslatedName` | не проверено | требуется сверка реализации |
| `api/research/IResearchCost.java` | `getType` | не проверено | требуется сверка реализации |
| `api/research/IResearchCost.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `api/research/IResearchEffect.java` | `getEffect` | не проверено | требуется сверка реализации |
| `api/research/IResearchEffect.java` | `getId` | не проверено | требуется сверка реализации |
| `api/research/IResearchEffect.java` | `getName` | не проверено | требуется сверка реализации |
| `api/research/IResearchEffect.java` | `getRegistryEntry` | не проверено | требуется сверка реализации |
| `api/research/IResearchEffect.java` | `getSubtitle` | не проверено | требуется сверка реализации |
| `api/research/IResearchEffect.java` | `overrides` | не проверено | требуется сверка реализации |
| `api/research/IResearchEffect.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `api/research/IResearchEffectManager.java` | `applyEffect` | перенесено | minecolonies-research/src/local.rs::EffectManager::apply |
| `api/research/IResearchEffectManager.java` | `getEffectStrength` | частично | research_effects.rs::strength_or_zero; подключены отдельные потребители, остальные TODO(Port) группа 4/5 |
| `api/research/IResearchEffectManager.java` | `removeAllEffects` | перенесено | minecolonies-research/src/local.rs::EffectManager::clear |
| `api/research/IResearchManager.java` | `checkAutoStartResearch` | частично | research_runtime.rs::autostart_instant; TODO(Port) группа 6: остальные варианты и Java-хуки |
| `api/research/IResearchManager.java` | `clearDirty` | не проверено | требуется сверка реализации |
| `api/research/IResearchManager.java` | `getResearchEffectIdFrom` | не проверено | требуется сверка реализации |
| `api/research/IResearchManager.java` | `getResearchEffects` | частично | research_effects.rs::for_colony; потребители и ограничения перечислены в docs/group6-effects.md |
| `api/research/IResearchManager.java` | `getResearchTree` | не проверено | требуется сверка реализации |
| `api/research/IResearchManager.java` | `isDirty` | не проверено | требуется сверка реализации |
| `api/research/IResearchManager.java` | `markDirty` | не проверено | требуется сверка реализации |
| `api/research/IResearchManager.java` | `readFromNBT` | не проверено | требуется сверка реализации |
| `api/research/IResearchManager.java` | `sendPackets` | не проверено | требуется сверка реализации |
| `api/research/IResearchManager.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `api/research/IResearchRequirement.java` | `getDesc` | не проверено | требуется сверка реализации |
| `api/research/IResearchRequirement.java` | `getRegistryEntry` | не проверено | требуется сверка реализации |
| `api/research/IResearchRequirement.java` | `isFulfilled` | не проверено | требуется сверка реализации |
| `api/research/IResearchRequirement.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `api/research/ResearchBranchType.java` | `valueOfTag` | не проверено | требуется сверка реализации |
| `api/research/costs/ListItemCost.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/research/costs/ListItemCost.java` | `getItems` | не проверено | требуется сверка реализации |
| `api/research/costs/ListItemCost.java` | `getType` | не проверено | требуется сверка реализации |
| `api/research/costs/ListItemCost.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `api/research/costs/SimpleItemCost.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/research/costs/SimpleItemCost.java` | `getItems` | не проверено | требуется сверка реализации |
| `api/research/costs/SimpleItemCost.java` | `getType` | не проверено | требуется сверка реализации |
| `api/research/costs/SimpleItemCost.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `api/research/costs/TagItemCost.java` | `getCount` | не проверено | требуется сверка реализации |
| `api/research/costs/TagItemCost.java` | `getItems` | не проверено | требуется сверка реализации |
| `api/research/costs/TagItemCost.java` | `getTranslatedName` | не проверено | требуется сверка реализации |
| `api/research/costs/TagItemCost.java` | `getType` | не проверено | требуется сверка реализации |
| `api/research/costs/TagItemCost.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `api/research/factories/IGlobalResearchFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/research/factories/ILocalResearchFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/research/factories/IResearchEffectFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingAlternatesResearchRequirement.java` | `getBuildingLevel` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingAlternatesResearchRequirement.java` | `getBuildings` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingAlternatesResearchRequirement.java` | `getDesc` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingAlternatesResearchRequirement.java` | `getRegistryEntry` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingAlternatesResearchRequirement.java` | `isFulfilled` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingAlternatesResearchRequirement.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingResearchRequirement.java` | `getBuilding` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingResearchRequirement.java` | `getBuildingLevel` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingResearchRequirement.java` | `getDesc` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingResearchRequirement.java` | `getRegistryEntry` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingResearchRequirement.java` | `isFulfilled` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingResearchRequirement.java` | `parseFallbackBuildingKey` | не проверено | требуется сверка реализации |
| `api/research/requirements/BuildingResearchRequirement.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `api/research/requirements/ResearchResearchRequirement.java` | `getDesc` | не проверено | требуется сверка реализации |
| `api/research/requirements/ResearchResearchRequirement.java` | `getRegistryEntry` | не проверено | требуется сверка реализации |
| `api/research/requirements/ResearchResearchRequirement.java` | `getResearchId` | не проверено | требуется сверка реализации |
| `api/research/requirements/ResearchResearchRequirement.java` | `isFulfilled` | не проверено | требуется сверка реализации |
| `api/research/requirements/ResearchResearchRequirement.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `apiimp/initializer/EntityInitializer.java` | `build` | не проверено | требуется сверка реализации |
| `apiimp/initializer/EntityInitializer.java` | `registerEntities` | не проверено | требуется сверка реализации |
| `apiimp/initializer/EntityInitializer.java` | `setupEntities` | не проверено | требуется сверка реализации |
| `apiimp/initializer/InteractionValidatorInitializer.java` | `init` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModBlocksInitializer.java` | `init` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModBlocksInitializer.java` | `registerBlockItem` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModBlocksInitializer.java` | `registerBlocks` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModBlocksInitializer.java` | `registerCompostItems` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModBlocksInitializer.java` | `registerItems` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModBuildingExtensionsInitializer.java` | `createEntry` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModContainerInitializers.java` | `doClientStuff` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModEnchantInitializer.java` | `init` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModItemsInitializer.java` | `init` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModItemsInitializer.java` | `registerCompostItemFromNutrition` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModItemsInitializer.java` | `registerCompostItems` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModItemsInitializer.java` | `registerItems` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModJobsInitializer.java` | `register` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModModelTypeInitializer.java` | `init` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModResearchCostInitializer.java` | `create` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModResearchEffectInitializer.java` | `create` | не проверено | требуется сверка реализации |
| `apiimp/initializer/ModResearchRequirementInitializer.java` | `create` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `deserializeIds` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `equals` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getAltOutputs` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getCrafter` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getExcludedResearchIds` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getInputs` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getIntermediate` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getLootTable` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getMaxBuildingLevel` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getMinBuildingLevel` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getMustExist` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getPrimaryOutput` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getRecipeId` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getRecipeStorage` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getRequiredResearchIds` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getRequiredTool` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getSecondaryOutput` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `getShowTooltip` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `hashCode` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `isPrecursorRecipeMissing` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `isUnlockEffectResearched` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `isValidForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `parse` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `parseArrayOrStringFilter` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `parseTemplate` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `populateTemplate` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `populateTemplateItem` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipe.java` | `serializeIds` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `addRecipe` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `addRecipeTemplate` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `buildLootData` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `getAllRecipes` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `getInstance` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `getLootDrops` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `getRecipeByOutput` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `getRecipes` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `handleCustomRecipeManagerMessage` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `removeRecipe` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `removeRecipes` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `reset` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `resolveTemplates` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `sendCustomRecipeManagerPackets` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManager.java` | `serializeNetworkData` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManagerMessage.java` | `fromBytes` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManagerMessage.java` | `getExecutionSide` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManagerMessage.java` | `onExecute` | не проверено | требуется сверка реализации |
| `core/colony/crafting/CustomRecipeManagerMessage.java` | `toBytes` | не проверено | требуется сверка реализации |
| `core/colony/crafting/GenericRecipeUtils.java` | `calculateRestrictions` | не проверено | требуется сверка реализации |
| `core/colony/crafting/GenericRecipeUtils.java` | `create` | не проверено | требуется сверка реализации |
| `core/colony/crafting/GenericRecipeUtils.java` | `filterInputs` | не проверено | требуется сверка реализации |
| `core/colony/crafting/GenericRecipeUtils.java` | `getResearchDisplayName` | не проверено | требуется сверка реализации |
| `core/colony/crafting/GenericRecipeUtils.java` | `isDomumRecipe` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ImmutableItemStorageFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ImmutableItemStorageFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ImmutableItemStorageFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ImmutableItemStorageFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ImmutableItemStorageFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ImmutableItemStorageFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ItemStorageFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ItemStorageFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ItemStorageFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ItemStorageFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ItemStorageFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ItemStorageFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/crafting/LootTableAnalyzer.java` | `adjustModifier` | не проверено | требуется сверка реализации |
| `core/colony/crafting/LootTableAnalyzer.java` | `conditionsSeemImpossible` | не проверено | требуется сверка реализации |
| `core/colony/crafting/LootTableAnalyzer.java` | `consolidate` | не проверено | требуется сверка реализации |
| `core/colony/crafting/LootTableAnalyzer.java` | `entryToDrops` | не проверено | требуется сверка реализации |
| `core/colony/crafting/LootTableAnalyzer.java` | `expandAdventureToken` | не проверено | требуется сверка реализации |
| `core/colony/crafting/LootTableAnalyzer.java` | `processCount` | не проверено | требуется сверка реализации |
| `core/colony/crafting/LootTableAnalyzer.java` | `processFunctions` | не проверено | требуется сверка реализации |
| `core/colony/crafting/LootTableAnalyzer.java` | `processNumber` | не проверено | требуется сверка реализации |
| `core/colony/crafting/LootTableAnalyzer.java` | `toDrops` | не проверено | требуется сверка реализации |
| `core/colony/crafting/RecipeAnalyzer.java` | `buildVanillaRecipesMap` | не проверено | требуется сверка реализации |
| `core/colony/crafting/RecipeAnalyzer.java` | `createAnimals` | не проверено | требуется сверка реализации |
| `core/colony/crafting/RecipeAnalyzer.java` | `findRecipes` | не проверено | требуется сверка реализации |
| `core/colony/crafting/RecipeStorageFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/crafting/RecipeStorageFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/crafting/RecipeStorageFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/crafting/RecipeStorageFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/crafting/RecipeStorageFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ToolUsage.java` | `create` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ToolsAnalyzer.java` | `findTools` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ToolsAnalyzer.java` | `tryAddingEnchantedTool` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ToolsAnalyzer.java` | `tryAddingToolWithLevel` | не проверено | требуется сверка реализации |
| `core/colony/crafting/ToolsAnalyzer.java` | `tryEnchantStack` | не проверено | требуется сверка реализации |
| `core/colony/managers/ResearchManager.java` | `checkAutoStartResearch` | частично | research_runtime.rs::autostart_instant; TODO(Port) группа 6: остальные варианты и Java-хуки |
| `core/colony/managers/ResearchManager.java` | `clearDirty` | не проверено | требуется сверка реализации |
| `core/colony/managers/ResearchManager.java` | `getResearchEffectIdFrom` | не проверено | требуется сверка реализации |
| `core/colony/managers/ResearchManager.java` | `getResearchEffects` | частично | research_effects.rs::for_colony; потребители и ограничения перечислены в docs/group6-effects.md |
| `core/colony/managers/ResearchManager.java` | `getResearchTree` | не проверено | требуется сверка реализации |
| `core/colony/managers/ResearchManager.java` | `isDirty` | не проверено | требуется сверка реализации |
| `core/colony/managers/ResearchManager.java` | `markDirty` | не проверено | требуется сверка реализации |
| `core/colony/managers/ResearchManager.java` | `readFromNBT` | не проверено | требуется сверка реализации |
| `core/colony/managers/ResearchManager.java` | `sendPackets` | не проверено | требуется сверка реализации |
| `core/colony/managers/ResearchManager.java` | `startCostlessResearch` | не проверено | требуется сверка реализации |
| `core/colony/managers/ResearchManager.java` | `writeToNBT` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardDataStoreManager.java` | `get` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardDataStoreManager.java` | `remove` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardDataStoreManager.java` | `removeAll` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardProviderRequestResolverAssignmentDataStore.java` | `getAssignments` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardProviderRequestResolverAssignmentDataStore.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardProviderRequestResolverAssignmentDataStore.java` | `setId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestIdentitiesDataStore.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestIdentitiesDataStore.java` | `getIdentities` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestIdentitiesDataStore.java` | `setId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestResolverRequestAssignmentDataStore.java` | `getAssignments` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestResolverRequestAssignmentDataStore.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestResolverRequestAssignmentDataStore.java` | `setId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestResolversIdentitiesDataStore.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestResolversIdentitiesDataStore.java` | `getIdentities` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestResolversIdentitiesDataStore.java` | `setId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemBuildingDataStore.java` | `getCitizensByRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemBuildingDataStore.java` | `getCompletedRequestsByCitizen` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemBuildingDataStore.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemBuildingDataStore.java` | `getOpenRequestsByCitizen` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemBuildingDataStore.java` | `getOpenRequestsByRequestableType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemBuildingDataStore.java` | `moveToSyncCitizen` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemBuildingDataStore.java` | `setId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemCrafterJobDataStore.java` | `getAssignedTasks` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemCrafterJobDataStore.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemCrafterJobDataStore.java` | `getQueue` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemCrafterJobDataStore.java` | `setId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemDeliveryManJobDataStore.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemDeliveryManJobDataStore.java` | `getOngoingDeliveries` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemDeliveryManJobDataStore.java` | `getQueue` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestSystemDeliveryManJobDataStore.java` | `setId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestableTypeRequestResolverAssignmentDataStore.java` | `getAssignments` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestableTypeRequestResolverAssignmentDataStore.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/data/StandardRequestableTypeRequestResolverAssignmentDataStore.java` | `setId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/init/RequestSystemInitializer.java` | `onPostInit` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/init/StandardFactoryControllerInitializer.java` | `onPreInit` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/EntityLocation.java` | `checkEntity` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/EntityLocation.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/EntityLocation.java` | `getDimension` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/EntityLocation.java` | `getInDimensionLocation` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/EntityLocation.java` | `getPlayerEntity` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/EntityLocation.java` | `isReachableFromLocation` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/EntityLocation.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/StaticLocation.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/StaticLocation.java` | `equals` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/StaticLocation.java` | `getDimension` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/StaticLocation.java` | `getInDimensionLocation` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/StaticLocation.java` | `hashCode` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/StaticLocation.java` | `isReachableFromLocation` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/StaticLocation.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/locations/StaticLocation.java` | `toString` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `getCurrentVersion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `getProviderHandler` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `getProviderResolverAssignmentDataStore` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `getRequestHandler` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `getRequestIdentitiesDataStore` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `getRequestResolverIdentitiesDataStore` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `getRequestResolverRequestAssignmentDataStore` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `getRequestableTypeRequestResolverAssignmentDataStore` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `getResolverHandler` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `getTokenHandler` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `getUpdateHandler` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/IStandardRequestManager.java` | `setCurrentVersion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ProviderHandler.java` | `getManager` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ProviderHandler.java` | `getRegisteredResolvers` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ProviderHandler.java` | `processResolversForRemoval` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ProviderHandler.java` | `registerProvider` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ProviderHandler.java` | `removeProvider` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ProviderHandler.java` | `removeProviderInternal` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `assignRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `assignRequestDefault` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `cleanRequestData` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `createRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `getManager` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `getRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `getRequestOrNull` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `getRequestsMadeByRequester` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `isAssigned` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `onChildRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `onRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `onRequestCancelledDirectly` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `onRequestCompleted` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `onRequestOverruled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `onRequestResolved` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `processDirectCancellationAndNotifyRequesterOf` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `processDirectCancellationOf` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `reassignRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `registerRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `removeRequester` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `resolve` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/RequestHandler.java` | `resolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `addRequestToResolver` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `getManager` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `getRequestsAssignedToResolver` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `getResolver` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `getResolverForRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `isBeingRemoved` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `onColonyUpdate` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `processResolverForRemoval` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `registerResolver` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `registerResolvers` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `removeRequestFromResolver` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `removeResolver` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `removeResolverInternal` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `removeResolverWithAssignedRequests` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `removeResolverWithoutAssignedRequests` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/ResolverHandler.java` | `removeResolvers` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/TokenHandler.java` | `generateNewToken` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/TokenHandler.java` | `getManager` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/UpdateHandler.java` | `getCurrentVersion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/UpdateHandler.java` | `getManager` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/UpdateHandler.java` | `handleUpdate` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/update/IUpdateStep.java` | `update` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/update/IUpdateStep.java` | `updatesToVersion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/update/implementation/InitialUpdate.java` | `update` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/update/implementation/InitialUpdate.java` | `updatesToVersion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/update/implementation/ResetRSToRemoveAssistantCookResolver.java` | `update` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/update/implementation/ResetRSToRemoveAssistantCookResolver.java` | `updatesToVersion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/update/implementation/ResetRSToStoreJobInResolvers.java` | `update` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/update/implementation/ResetRSToStoreJobInResolvers.java` | `updatesToVersion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/update/implementation/ResetRSToUpdateRestaurantResolver.java` | `update` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/handlers/update/implementation/ResetRSToUpdateRestaurantResolver.java` | `updatesToVersion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRecipeManager.java` | `addRecipe` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRecipeManager.java` | `checkOrAddRecipe` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRecipeManager.java` | `getRecipe` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRecipeManager.java` | `getRecipeId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRecipeManager.java` | `getRecipes` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRecipeManager.java` | `read` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRecipeManager.java` | `registerUse` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRecipeManager.java` | `reset` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRecipeManager.java` | `write` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `assignRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `createAndAssignRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `createRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `deserializeNBT` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `executeDeserializationStepOrMarkForUpdate` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getColony` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getCurrentVersion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getDataStoreManager` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getFactoryController` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getPlayerResolver` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getProviderHandler` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getProviderResolverAssignmentDataStore` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getRequestForToken` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getRequestHandler` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getRequestIdentitiesDataStore` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getRequestResolverIdentitiesDataStore` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getRequestResolverRequestAssignmentDataStore` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getRequestableTypeRequestResolverAssignmentDataStore` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getResolverForRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getResolverForToken` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getResolverHandler` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getRetryingRequestResolver` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getTokenHandler` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `getUpdateHandler` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `isDirty` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `log` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `markDirty` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `markForUpdate` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `onColonyUpdate` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `onProviderAddedToColony` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `onProviderRemovedFromColony` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `onRequesterRemovedFromColony` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `overruleRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `reassignRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `registerDataStore` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `reset` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `serializeNBT` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `setCurrentVersion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `setDirty` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `setup` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `tick` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `updateIfRequired` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/StandardRequestManager.java` | `updateRequestState` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `assignRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `createAndAssignRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `createRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `deserializeNBT` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `getColony` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `getDataStoreManager` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `getFactoryController` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `getPlayerResolver` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `getRequestForToken` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `getResolverForRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `getResolverForToken` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `getRetryingRequestResolver` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `isDirty` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `log` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `markDirty` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `onColonyUpdate` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `onProviderAddedToColony` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `onProviderRemovedFromColony` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `onRequesterRemovedFromColony` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `overruleRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `reassignRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `reset` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `serializeNBT` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `setDirty` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `tick` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/AbstractWrappedRequestManager.java` | `updateRequestState` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/WrappedBlacklistAssignmentRequestManager.java` | `assignRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/management/manager/wrapped/WrappedStaticStateRequestManager.java` | `updateRequestState` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/BuildingBasedRequester.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/BuildingBasedRequester.java` | `getBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/BuildingBasedRequester.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/BuildingBasedRequester.java` | `getLocation` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/BuildingBasedRequester.java` | `getRequesterDisplayName` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/BuildingBasedRequester.java` | `onRequestedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/BuildingBasedRequester.java` | `onRequestedRequestComplete` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/BuildingBasedRequester.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/BuildingBasedRequester.java` | `updateBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/IBuildingBasedRequester.java` | `getBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/factories/BuildingBasedRequesterFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/factories/BuildingBasedRequesterFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/factories/BuildingBasedRequesterFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/factories/BuildingBasedRequesterFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/factories/BuildingBasedRequesterFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requesters/factories/BuildingBasedRequesterFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `addChild` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `addChildren` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `addDelivery` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `canBeDelivered` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `childStateUpdated` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `equals` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getChildren` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getDeliveries` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getDisplayIcon` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getDisplayStacks` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getLongDisplayString` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getParent` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getRequestOfType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getRequester` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getResolverToolTip` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getResult` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getState` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getSuperClasses` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `getType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `hasChildren` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `hasParent` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `hasResult` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `hashCode` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `overrideCurrentDeliveries` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `removeChild` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `removeChildren` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `resetDeliveries` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `setParent` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `setResult` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/AbstractRequest.java` | `setState` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/StandardRequestFactories.java` | `deserializeFromFriendlyByteBuf` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/StandardRequestFactories.java` | `deserializeFromNBT` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/StandardRequestFactories.java` | `serializeToFriendlyByteBuf` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/StandardRequestFactories.java` | `serializeToNBT` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/requests/StandardRequests.java` | `getPosInList` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `attemptResolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `canResolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `getBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `getCapabilityProviders` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `getFollowupRequestForCompletion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `getPriority` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `getRequestType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `onAssignedRequestBeingCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `onAssignedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `onRequestedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `onRequestedRequestComplete` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/BuildingRequestResolver.java` | `resolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliveryRequestResolver.java` | `canResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliveryRequestResolver.java` | `getRequestType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `attemptResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `canResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `getFollowupRequestForCompletion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `getRequesterDisplayName` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `getSuitabilityMetric` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `hasCouriers` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `isValid` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `onAssignedRequestBeingCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `onAssignedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `onRequestedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `onRequestedRequestComplete` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/DeliverymenRequestResolver.java` | `resolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PickupRequestResolver.java` | `canResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PickupRequestResolver.java` | `getRequestType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PickupRequestResolver.java` | `getSuitabilityMetric` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingProductionResolver.java` | `getFollowupRequestForCompletion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingProductionResolver.java` | `onAssignedRequestBeingCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingProductionResolver.java` | `onAssignedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingProductionResolver.java` | `onRequestedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingProductionResolver.java` | `onRequestedRequestComplete` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingProductionResolver.java` | `resolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingRequestResolver.java` | `canBuildingCraftRecipe` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingRequestResolver.java` | `createNewRequestableForStack` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingRequestResolver.java` | `getFollowupRequestForCompletion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingRequestResolver.java` | `getPriority` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingRequestResolver.java` | `getRequesterDisplayName` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingRequestResolver.java` | `onAssignedRequestBeingCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingRequestResolver.java` | `onAssignedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PrivateWorkerCraftingRequestResolver.java` | `onRequestedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingProductionResolver.java` | `canBuildingCraftStack` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingProductionResolver.java` | `getFollowupRequestForCompletion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingProductionResolver.java` | `getRequesterDisplayName` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingProductionResolver.java` | `onAssignedRequestBeingCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingProductionResolver.java` | `onAssignedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingProductionResolver.java` | `onAssignedToThisResolverForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingProductionResolver.java` | `onRequestedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingProductionResolver.java` | `onRequestedRequestComplete` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingProductionResolver.java` | `removeRequestFromTaskList` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingProductionResolver.java` | `resolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingRequestResolver.java` | `canBuildingCraftRecipe` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingRequestResolver.java` | `createNewRequestableForStack` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingRequestResolver.java` | `getFollowupRequestForCompletion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingRequestResolver.java` | `getPriority` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingRequestResolver.java` | `getRequesterDisplayName` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingRequestResolver.java` | `onAssignedRequestBeingCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingRequestResolver.java` | `onAssignedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingRequestResolver.java` | `onRequestedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/PublicWorkerCraftingRequestResolver.java` | `onRequestedRequestComplete` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `attemptResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `canResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `getAllAssignedRequests` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `getLocation` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `getPriority` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `getRequestType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `getRequesterDisplayName` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `isValid` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `onAssignedRequestBeingCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `onAssignedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `onColonyUpdate` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `onRequestedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `onRequestedRequestComplete` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `onSystemReset` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `resolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardPlayerRequestResolver.java` | `setAllAssignedRequests` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `attemptResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `canResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getAllAssignedRequests` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getAssignedRequests` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getCurrentReassignmentAttempt` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getCurrentlyBeingReassignedRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getDelays` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getFollowupRequestForCompletion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getLocation` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getMaximalDelayBetweenRetriesInTicks` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getMaximalTries` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getPriority` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getRequestType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `getRequesterDisplayName` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `isValid` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `onAssignedRequestBeingCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `onAssignedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `onColonyUpdate` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `onRequestedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `onRequestedRequestComplete` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `onSystemReset` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `resolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `setCurrent` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `tick` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `updateData` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StandardRetryingRequestResolver.java` | `updateManager` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StationRequestResolver.java` | `canResolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/StationRequestResolver.java` | `canResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/WarehouseConcreteRequestResolver.java` | `getWarehouseInternalCount` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/WarehouseConcreteRequestResolver.java` | `isValid` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/WarehouseRequestResolver.java` | `getWarehouseInternalCount` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractBuildingDependentRequestResolver.java` | `attemptResolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractBuildingDependentRequestResolver.java` | `attemptResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractBuildingDependentRequestResolver.java` | `canResolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractBuildingDependentRequestResolver.java` | `canResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractBuildingDependentRequestResolver.java` | `isValid` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractBuildingDependentRequestResolver.java` | `resolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractBuildingDependentRequestResolver.java` | `resolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `attemptResolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `attemptResolveForBuildingAndStack` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `attemptResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `canBuildingCraftStack` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `canResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `createNewRequestForStack` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `createRequestsForRecipe` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `getBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `getJobEntry` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `getRequestType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `isValid` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `onAssignedToThisResolverForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `onRequestAssigned` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `resolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingProductionResolver.java` | `resolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `attemptResolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `attemptResolveForBuildingAndStack` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `attemptResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `canBuildingCraftRecipe` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `canResolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `canResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `createNewRequestableForStack` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `createRequestsForRecipe` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `createsCraftingCycle` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `getBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `getJobEntry` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `getRequestType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `getSuitabilityMetric` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `hasModuleForJob` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `isValid` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `onRequestedRequestComplete` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `resolveForBuilding` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractCraftingRequestResolver.java` | `resolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractRequestResolver.java` | `getId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractRequestResolver.java` | `getLocation` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractRequestResolver.java` | `getPriority` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractRequestResolver.java` | `getRequesterDisplayName` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractRequestResolver.java` | `getSuitabilityMetric` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `attemptResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `canResolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `getFollowupRequestForCompletion` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `getPriority` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `getRequestType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `getRequesterDisplayName` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `getSuitabilityMetric` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `getWarehouseInternalCount` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `isRequestChainValid` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `isValid` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `onAssignedRequestBeingCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `onAssignedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `onRequestedRequestCancelled` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `onRequestedRequestComplete` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/core/AbstractWarehouseRequestResolver.java` | `resolveRequest` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/BuildingRequestResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/BuildingRequestResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/BuildingRequestResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/BuildingRequestResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/BuildingRequestResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/BuildingRequestResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/DeliveryRequestResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/DeliveryRequestResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/DeliveryRequestResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/DeliveryRequestResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/DeliveryRequestResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/DeliveryRequestResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PickupRequestResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PickupRequestResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PickupRequestResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PickupRequestResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PickupRequestResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PickupRequestResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingProductionResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingProductionResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingProductionResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingProductionResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingProductionResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingProductionResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingRequestResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingRequestResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingRequestResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingRequestResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingRequestResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PrivateWorkerCraftingRequestResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingProductionResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingProductionResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingProductionResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingProductionResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingProductionResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingProductionResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingRequestResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingRequestResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingRequestResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingRequestResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingRequestResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/PublicWorkerCraftingRequestResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardPlayerRequestResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardPlayerRequestResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardPlayerRequestResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardPlayerRequestResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardPlayerRequestResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardPlayerRequestResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardRetryingRequestResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardRetryingRequestResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardRetryingRequestResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardRetryingRequestResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardRetryingRequestResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StandardRetryingRequestResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StationRequestResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StationRequestResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StationRequestResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StationRequestResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StationRequestResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/StationRequestResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseConcreteRequestResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseConcreteRequestResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseConcreteRequestResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseConcreteRequestResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseConcreteRequestResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseConcreteRequestResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseRequestResolverFactory.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseRequestResolverFactory.java` | `getFactoryInputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseRequestResolverFactory.java` | `getFactoryOutputType` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseRequestResolverFactory.java` | `getNewInstance` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseRequestResolverFactory.java` | `getSerializationId` | не проверено | требуется сверка реализации |
| `core/colony/requestsystem/resolvers/factory/WarehouseRequestResolverFactory.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/datalistener/QuestJsonListener.java` | `apply` | не проверено | требуется сверка реализации |
| `core/datalistener/QuestJsonListener.java` | `evaluate` | не проверено | требуется сверка реализации |
| `core/datalistener/QuestJsonListener.java` | `loadDataFromJson` | не проверено | требуется сверка реализации |
| `core/datalistener/QuestJsonListener.java` | `parseTriggerOrder` | не проверено | требуется сверка реализации |
| `core/datalistener/QuestJsonListener.java` | `readGlobalQuestPackets` | не проверено | требуется сверка реализации |
| `core/datalistener/QuestJsonListener.java` | `sendGlobalQuestPackets` | не проверено | требуется сверка реализации |
| `core/datalistener/ResearchListener.java` | `apply` | не проверено | требуется сверка реализации |
| `core/datalistener/ResearchListener.java` | `calcResearchTree` | не проверено | требуется сверка реализации |
| `core/datalistener/ResearchListener.java` | `parseRemoveResearches` | не проверено | требуется сверка реализации |
| `core/datalistener/ResearchListener.java` | `parseResearchBranches` | не проверено | требуется сверка реализации |
| `core/datalistener/ResearchListener.java` | `parseResearchCosts` | не проверено | требуется сверка реализации |
| `core/datalistener/ResearchListener.java` | `parseResearchEffectCategories` | не проверено | требуется сверка реализации |
| `core/datalistener/ResearchListener.java` | `parseResearchEffects` | не проверено | требуется сверка реализации |
| `core/datalistener/ResearchListener.java` | `parseResearchRequirements` | не проверено | требуется сверка реализации |
| `core/datalistener/ResearchListener.java` | `parseResearches` | не проверено | требуется сверка реализации |
| `core/event/QuestObjectiveEventHandler.java` | `addKillQuestObjectiveListener` | не нужно | реестр подписок заменён обходом активных квестов в `minecolonies-quests/src/manager.rs::count_event` |
| `core/event/QuestObjectiveEventHandler.java` | `addQuestMineObjectiveListener` | не нужно | реестр подписок заменён обходом активных квестов в `minecolonies-quests/src/manager.rs::count_event` |
| `core/event/QuestObjectiveEventHandler.java` | `addQuestPlaceObjectiveListener` | не нужно | реестр подписок заменён обходом активных квестов в `minecolonies-quests/src/manager.rs::count_event` |
| `core/event/QuestObjectiveEventHandler.java` | `on` | частично | quest_runtime.rs: block_destroyed/mob_died/QuestPlacement; не все события подключены |
| `core/event/QuestObjectiveEventHandler.java` | `onBuildingUpgradeComplete` | частично | `quest_runtime.rs::on_building_level_changed`: обработчик есть, подключение завершения строительства TODO(Port) группа 4 |
| `core/event/QuestObjectiveEventHandler.java` | `onResearchComplete` | частично | `minecolonies-quests/src/manager.rs::on_research_complete`: обработка есть, событие завершения исследования не подключено |
| `core/event/QuestObjectiveEventHandler.java` | `removeKillQuestObjectiveListener` | не нужно | подписки не хранятся: `minecolonies-quests/src/manager.rs::count_event` проверяет текущие задачи |
| `core/event/QuestObjectiveEventHandler.java` | `removeQuestMineObjectiveListener` | не нужно | подписки не хранятся: `minecolonies-quests/src/manager.rs::count_event` проверяет текущие задачи |
| `core/event/QuestObjectiveEventHandler.java` | `removeQuestPlaceBlockObjectiveListener` | не нужно | подписки не хранятся: `minecolonies-quests/src/manager.rs::count_event` проверяет текущие задачи |
| `core/event/QuestObjectiveEventHandler.java` | `stopTrackingBuildingLevelUp` | не нужно | подписки не хранятся: `minecolonies-quests/src/manager.rs::on_building_upgrade` проверяет текущие задачи |
| `core/event/QuestObjectiveEventHandler.java` | `stopTrackingResearch` | не нужно | подписки не хранятся: `minecolonies-quests/src/manager.rs::on_research_complete` проверяет текущие задачи |
| `core/event/QuestObjectiveEventHandler.java` | `trackBuildingLevelUp` | не нужно | реестр подписок заменён обходом квестов в `minecolonies-quests/src/manager.rs::on_building_upgrade` |
| `core/event/QuestObjectiveEventHandler.java` | `trackResearch` | не нужно | реестр подписок заменён обходом квестов в `minecolonies-quests/src/manager.rs::on_research_complete` |
| `core/network/messages/client/colony/ColonyViewResearchManagerViewMessage.java` | `fromBytes` | частично | `research_view.rs::ResearchNbt::decode`: декодируется ограниченное подмножество NBT, неизвестные поля отклоняются |
| `core/network/messages/client/colony/ColonyViewResearchManagerViewMessage.java` | `getExecutionSide` | перенесено | `research_view.rs::register`: регистрация `play_to_client_typed` |
| `core/network/messages/client/colony/ColonyViewResearchManagerViewMessage.java` | `onExecute` | частично | `research_view.rs::register`: обновляется отдельный кеш, а не представление колонии |
| `core/network/messages/client/colony/ColonyViewResearchManagerViewMessage.java` | `toBytes` | частично | `research_view.rs::ResearchNbt::encode`: записывается только поддерживаемое подмножество дерева исследований |
| `core/network/messages/server/colony/InteractionResponse.java` | `fromBytesOverride` | частично | quest_dialogue.rs: InteractionResponse; порядок полей |
| `core/network/messages/server/colony/InteractionResponse.java` | `onExecute` | частично | quest_dialogue.rs: register; требуется игровая проверка |
| `core/network/messages/server/colony/InteractionResponse.java` | `toBytesOverride` | частично | quest_dialogue.rs: InteractionResponse; порядок полей |
| `core/network/messages/server/colony/building/university/TryResearchMessage.java` | `fromBytesOverride` | не проверено | требуется сверка реализации |
| `core/network/messages/server/colony/building/university/TryResearchMessage.java` | `onExecute` | не проверено | требуется сверка реализации |
| `core/network/messages/server/colony/building/university/TryResearchMessage.java` | `toBytesOverride` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `advanceObjective` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `deserializeNBT` | частично | quest_nbt.rs: load; представление целей ограничено |
| `core/quests/QuestInstance.java` | `getAssignedPlayer` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `getColony` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `getCurrentObjectiveInstance` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `getId` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `getObjectiveIndex` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `getParticipant` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `getParticipants` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `getQuestGiver` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `getQuestGiverId` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `getQuestTarget` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `isValid` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `onCompletion` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `onDeletion` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `onStart` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `onWorldLoad` | не проверено | требуется сверка реализации |
| `core/quests/QuestInstance.java` | `serializeNBT` | частично | quest_nbt.rs: save; представление целей ограничено |
| `core/quests/QuestManager.java` | `alterReputation` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `attemptAcceptQuest` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `completeQuest` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `deleteQuest` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `deserialize` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `deserializeNBT` | частично | quest_nbt.rs: load; повреждённые данные отклоняются |
| `core/quests/QuestManager.java` | `getAvailableOrInProgressQuest` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `getAvailableQuests` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `getFinishedQuests` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `getInProgressQuests` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `getReputation` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `injectAvailableQuest` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `isUnlocked` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `markDirty` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `onColonyTick` | частично | quest_runtime.rs: tick/advance; диалоги и события частичны |
| `core/quests/QuestManager.java` | `onWorldLoad` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `serialize` | не проверено | требуется сверка реализации |
| `core/quests/QuestManager.java` | `serializeNBT` | частично | quest_nbt.rs: save; неизвестные поля сохраняются |
| `core/quests/QuestManager.java` | `unlockQuest` | не проверено | требуется сверка реализации |
| `core/quests/QuestTemplate.java` | `attemptStart` | не проверено | требуется сверка реализации |
| `core/quests/QuestTemplate.java` | `getMaxOccurrence` | не проверено | требуется сверка реализации |
| `core/quests/QuestTemplate.java` | `getName` | не проверено | требуется сверка реализации |
| `core/quests/QuestTemplate.java` | `getObjective` | не проверено | требуется сверка реализации |
| `core/quests/QuestTemplate.java` | `getObjectiveCount` | не проверено | требуется сверка реализации |
| `core/quests/QuestTemplate.java` | `getParents` | не проверено | требуется сверка реализации |
| `core/quests/QuestTemplate.java` | `getQuestTimeout` | не проверено | требуется сверка реализации |
| `core/quests/QuestTemplate.java` | `unlockQuestRewards` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BreakBlockObjectiveTemplate.java` | `buildDialogueTree` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BreakBlockObjectiveTemplate.java` | `cleanupListener` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BreakBlockObjectiveTemplate.java` | `createObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BreakBlockObjectiveTemplate.java` | `createObjectiveInstance` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BreakBlockObjectiveTemplate.java` | `getProgressText` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BreakBlockObjectiveTemplate.java` | `onBlockBreak` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BreakBlockObjectiveTemplate.java` | `onCancellation` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BreakBlockObjectiveTemplate.java` | `onWorldLoad` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BreakBlockObjectiveTemplate.java` | `startObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BuildBuildingObjectiveTemplate.java` | `advanceIfFinished` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BuildBuildingObjectiveTemplate.java` | `buildDialogueTree` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BuildBuildingObjectiveTemplate.java` | `checkInitialObjectiveProgress` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BuildBuildingObjectiveTemplate.java` | `cleanupListener` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BuildBuildingObjectiveTemplate.java` | `createObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BuildBuildingObjectiveTemplate.java` | `createObjectiveInstance` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BuildBuildingObjectiveTemplate.java` | `getProgressText` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BuildBuildingObjectiveTemplate.java` | `onBuildingUpgrade` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BuildBuildingObjectiveTemplate.java` | `onCancellation` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BuildBuildingObjectiveTemplate.java` | `onWorldLoad` | не проверено | требуется сверка реализации |
| `core/quests/objectives/BuildBuildingObjectiveTemplate.java` | `startObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DeliveryObjectiveTemplateTemplate.java` | `buildDialogueTrees` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DeliveryObjectiveTemplateTemplate.java` | `createObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DeliveryObjectiveTemplateTemplate.java` | `getDialogueTree` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DeliveryObjectiveTemplateTemplate.java` | `getProgressText` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DeliveryObjectiveTemplateTemplate.java` | `getReadyDialogueTree` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DeliveryObjectiveTemplateTemplate.java` | `hasItem` | частично | quest_delivery.rs: count; неподдерживаемый SNBT отклоняется |
| `core/quests/objectives/DeliveryObjectiveTemplateTemplate.java` | `tryDiscountItem` | частично | quest_delivery.rs: take/extract; транзакция в respond_dialogue |
| `core/quests/objectives/DialogueObjectiveTemplateTemplate.java` | `createObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DialogueObjectiveTemplateTemplate.java` | `getDialogueTree` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DialogueObjectiveTemplateTemplate.java` | `getProgressText` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DialogueObjectiveTemplateTemplate.java` | `getRewardUnlocks` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DialogueObjectiveTemplateTemplate.java` | `getTarget` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DialogueObjectiveTemplateTemplate.java` | `parseRewards` | не проверено | требуется сверка реализации |
| `core/quests/objectives/DialogueObjectiveTemplateTemplate.java` | `startObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/IBreakBlockObjectiveTemplate.java` | `onBlockBreak` | не проверено | требуется сверка реализации |
| `core/quests/objectives/IBuildingUpgradeObjectiveTemplate.java` | `onBuildingUpgrade` | не проверено | требуется сверка реализации |
| `core/quests/objectives/IKillEntityObjectiveTemplate.java` | `onEntityKill` | не проверено | требуется сверка реализации |
| `core/quests/objectives/IPlaceBlockObjectiveTemplate.java` | `onBlockPlace` | не проверено | требуется сверка реализации |
| `core/quests/objectives/IResearchObjectiveTemplate.java` | `onResearchCompletion` | не проверено | требуется сверка реализации |
| `core/quests/objectives/KillEntityObjectiveTemplateTemplate.java` | `buildDialogueTree` | не проверено | требуется сверка реализации |
| `core/quests/objectives/KillEntityObjectiveTemplateTemplate.java` | `cleanupListener` | не проверено | требуется сверка реализации |
| `core/quests/objectives/KillEntityObjectiveTemplateTemplate.java` | `createObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/KillEntityObjectiveTemplateTemplate.java` | `createObjectiveInstance` | не проверено | требуется сверка реализации |
| `core/quests/objectives/KillEntityObjectiveTemplateTemplate.java` | `getProgressText` | не проверено | требуется сверка реализации |
| `core/quests/objectives/KillEntityObjectiveTemplateTemplate.java` | `onCancellation` | не проверено | требуется сверка реализации |
| `core/quests/objectives/KillEntityObjectiveTemplateTemplate.java` | `onEntityKill` | не проверено | требуется сверка реализации |
| `core/quests/objectives/KillEntityObjectiveTemplateTemplate.java` | `onWorldLoad` | не проверено | требуется сверка реализации |
| `core/quests/objectives/KillEntityObjectiveTemplateTemplate.java` | `startObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/PlaceBlockObjectiveTemplate.java` | `buildDialogueTree` | не проверено | требуется сверка реализации |
| `core/quests/objectives/PlaceBlockObjectiveTemplate.java` | `cleanupListener` | не проверено | требуется сверка реализации |
| `core/quests/objectives/PlaceBlockObjectiveTemplate.java` | `createObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/PlaceBlockObjectiveTemplate.java` | `createObjectiveInstance` | не проверено | требуется сверка реализации |
| `core/quests/objectives/PlaceBlockObjectiveTemplate.java` | `getProgressText` | не проверено | требуется сверка реализации |
| `core/quests/objectives/PlaceBlockObjectiveTemplate.java` | `onBlockPlace` | не проверено | требуется сверка реализации |
| `core/quests/objectives/PlaceBlockObjectiveTemplate.java` | `onCancellation` | не проверено | требуется сверка реализации |
| `core/quests/objectives/PlaceBlockObjectiveTemplate.java` | `onWorldLoad` | не проверено | требуется сверка реализации |
| `core/quests/objectives/PlaceBlockObjectiveTemplate.java` | `startObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/ResearchObjectiveTemplate.java` | `advanceIfFinished` | не проверено | требуется сверка реализации |
| `core/quests/objectives/ResearchObjectiveTemplate.java` | `buildDialogueTree` | не проверено | требуется сверка реализации |
| `core/quests/objectives/ResearchObjectiveTemplate.java` | `cleanupListener` | не проверено | требуется сверка реализации |
| `core/quests/objectives/ResearchObjectiveTemplate.java` | `createObjective` | не проверено | требуется сверка реализации |
| `core/quests/objectives/ResearchObjectiveTemplate.java` | `getProgressText` | не проверено | требуется сверка реализации |
| `core/quests/objectives/ResearchObjectiveTemplate.java` | `onCancellation` | не проверено | требуется сверка реализации |
| `core/quests/objectives/ResearchObjectiveTemplate.java` | `onResearchCompletion` | не проверено | требуется сверка реализации |
| `core/quests/objectives/ResearchObjectiveTemplate.java` | `onWorldLoad` | не проверено | требуется сверка реализации |
| `core/quests/objectives/ResearchObjectiveTemplate.java` | `startObjective` | не проверено | требуется сверка реализации |
| `core/quests/rewards/HappinessRewardTemplate.java` | `applyReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/HappinessRewardTemplate.java` | `createReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/ItemRewardTemplate.java` | `applyReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/ItemRewardTemplate.java` | `createReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/QuestReputationRewardTemplate.java` | `applyReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/QuestReputationRewardTemplate.java` | `createReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/RaidAdjustmentRewardTemplate.java` | `applyReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/RaidAdjustmentRewardTemplate.java` | `createReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/RelationshipRewardTemplate.java` | `applyReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/RelationshipRewardTemplate.java` | `createReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/ResearchCompleteRewardTemplate.java` | `applyReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/ResearchCompleteRewardTemplate.java` | `createReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/SkillRewardTemplate.java` | `applyReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/SkillRewardTemplate.java` | `createReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/UnlockQuestRewardTemplate.java` | `applyReward` | не проверено | требуется сверка реализации |
| `core/quests/rewards/UnlockQuestRewardTemplate.java` | `createReward` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/ICitizenQuestSideEffect.java` | `applyToCitizen` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/ICitizenQuestSideEffect.java` | `getCitizenData` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/IQuestSideEffect.java` | `deserializeNBT` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/IQuestSideEffect.java` | `getID` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/IQuestSideEffect.java` | `onCancel` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/IQuestSideEffect.java` | `onFinish` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/IQuestSideEffect.java` | `onStart` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/IQuestSideEffect.java` | `serializeNBT` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/WorkerIdleSideEffect.java` | `applyToCitizen` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/WorkerIdleSideEffect.java` | `getCitizenData` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/WorkerIdleSideEffect.java` | `getID` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/WorkerIdleSideEffect.java` | `onCancel` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/WorkerIdleSideEffect.java` | `onFinish` | не проверено | требуется сверка реализации |
| `core/quests/sideeffects/WorkerIdleSideEffect.java` | `onStart` | не проверено | требуется сверка реализации |
| `core/quests/triggers/BooleanTriggerReturnData.java` | `getContent` | частично | minecolonies-quests/src/manager.rs::QuestManager::try_triggers; данные хранятся в enum, а не в Java-обёртке |
| `core/quests/triggers/BooleanTriggerReturnData.java` | `isPositive` | перенесено | minecolonies-quests/src/manager.rs::TriggerResult::positive |
| `core/quests/triggers/CitizenQuestTriggerTemplate.java` | `canTriggerQuest` | частично | minecolonies-quests/src/manager.rs::QuestManager::eval_trigger; выбор и сериализация жителей зависят от QuestColony |
| `core/quests/triggers/CitizenQuestTriggerTemplate.java` | `createStateTrigger` | частично | minecolonies-quests/src/template.rs::QuestTemplate::parse; JSON разбирается централизованно вместо Java-фабрики |
| `core/quests/triggers/CitizenTriggerReturnData.java` | `getContent` | частично | minecolonies-quests/src/manager.rs::QuestManager::try_triggers; данные хранятся в enum, а не в Java-обёртке |
| `core/quests/triggers/CitizenTriggerReturnData.java` | `isPositive` | перенесено | minecolonies-quests/src/manager.rs::TriggerResult::positive |
| `core/quests/triggers/QuestReputationTriggerTemplate.java` | `canTriggerQuest` | частично | minecolonies-quests/src/manager.rs::QuestManager::eval_trigger; репутация берётся из Rust-модели колонии |
| `core/quests/triggers/QuestReputationTriggerTemplate.java` | `createQuestReputationTrigger` | частично | minecolonies-quests/src/template.rs::QuestTemplate::parse; JSON разбирается централизованно вместо Java-фабрики |
| `core/quests/triggers/RandomQuestTriggerTemplate.java` | `canTriggerQuest` | частично | minecolonies-quests/src/manager.rs::QuestManager::eval_trigger; источник случайности предоставляется QuestColony |
| `core/quests/triggers/RandomQuestTriggerTemplate.java` | `createStateTrigger` | частично | minecolonies-quests/src/template.rs::QuestTemplate::parse; JSON разбирается централизованно вместо Java-фабрики |
| `core/quests/triggers/StateQuestTriggerTemplate.java` | `canTriggerQuest` | частично | minecolonies-quests/src/manager.rs::QuestManager::eval_trigger; сопоставляется JSON-представление NBT |
| `core/quests/triggers/StateQuestTriggerTemplate.java` | `createStateTrigger` | частично | minecolonies-quests/src/template.rs::QuestTemplate::parse; JSON разбирается централизованно вместо Java-фабрики |
| `core/quests/triggers/UnlockQuestTriggerTemplate.java` | `canTriggerQuest` | частично | minecolonies-quests/src/manager.rs::QuestManager::eval_trigger; отдельная Java-перегрузка без questId не представлена |
| `core/quests/triggers/UnlockQuestTriggerTemplate.java` | `createUnlockTrigger` | частично | minecolonies-quests/src/template.rs::QuestTemplate::parse; JSON разбирается централизованно вместо Java-фабрики |
| `core/quests/triggers/WorldDifficultyTriggerTemplate.java` | `canTriggerQuest` | частично | minecolonies-quests/src/manager.rs::QuestManager::eval_trigger; сложность сравнивается строкой |
| `core/quests/triggers/WorldDifficultyTriggerTemplate.java` | `createDifficultyTrigger` | частично | minecolonies-quests/src/template.rs::QuestTemplate::parse; JSON разбирается централизованно вместо Java-фабрики |
| `core/recipes/ArchitectsCutterCraftingType.java` | `findRecipes` | не проверено | требуется сверка реализации |
| `core/recipes/BrewingCraftingType.java` | `findRecipes` | не проверено | требуется сверка реализации |
| `core/recipes/FoodIngredient.java` | `buildItemLists` | не проверено | требуется сверка реализации |
| `core/recipes/FoodIngredient.java` | `getSerializer` | не проверено | требуется сверка реализации |
| `core/recipes/FoodIngredient.java` | `toJson` | не проверено | требуется сверка реализации |
| `core/recipes/PlantIngredient.java` | `getInstance` | не проверено | требуется сверка реализации |
| `core/recipes/PlantIngredient.java` | `getSerializer` | не проверено | требуется сверка реализации |
| `core/recipes/PlantIngredient.java` | `toJson` | не проверено | требуется сверка реализации |
| `core/research/GlobalResearch.java` | `addChild` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::calc_tree; построение при reload, нет публичной мутации |
| `core/research/GlobalResearch.java` | `addCost` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches; заполнение при reload, нет публичной мутации |
| `core/research/GlobalResearch.java` | `addEffect` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches; заполнение при reload, нет публичной мутации |
| `core/research/GlobalResearch.java` | `addRequirement` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches; заполнение при reload, нет публичной мутации |
| `core/research/GlobalResearch.java` | `canDisplay` | частично | minecolonies-research/src/local.rs::ColonyResearch::can_research; отдельный UI canDisplay не подключён |
| `core/research/GlobalResearch.java` | `canResearch` | частично | minecolonies-research/src/local.rs::ColonyResearch::can_research; отдельный UI canDisplay не подключён |
| `core/research/GlobalResearch.java` | `getBranch` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `getChildren` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `getCostList` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `getDepth` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `getEffects` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `getId` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `getName` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches → строки Research; TranslatableContents не создаётся |
| `core/research/GlobalResearch.java` | `getParent` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `getResearchRequirements` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `getSortOrder` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `getSubtitle` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches → строки Research; TranslatableContents не создаётся |
| `core/research/GlobalResearch.java` | `hasEnoughResources` | частично | research_payment.rs::plan; не учитывает инвентарь университета |
| `core/research/GlobalResearch.java` | `hasOnlyChild` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `hasResearchedChild` | перенесено | minecolonies-research/src/local.rs::ColonyResearch::has_researched_child |
| `core/research/GlobalResearch.java` | `isAutostart` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `isHidden` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `isImmutable` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `isInstant` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API |
| `core/research/GlobalResearch.java` | `startResearch` | перенесено | minecolonies-research/src/local.rs::ColonyResearch::start_free |
| `core/research/GlobalResearchBranch.java` | `getBaseTime` | частично | minecolonies-research/src/global.rs::Branch::base_time; Rust u32 вместо Java signed int |
| `core/research/GlobalResearchBranch.java` | `getHidden` | частично | minecolonies-research/src/global.rs::Branch::from_json → поля Branch; публичный доступ вместо Java методов |
| `core/research/GlobalResearchBranch.java` | `getHoursTime` | частично | minecolonies-research/src/global.rs::Branch::hours; использует u32 base_time |
| `core/research/GlobalResearchBranch.java` | `getName` | частично | minecolonies-research/src/global.rs::Branch::from_json → поля Branch; публичный доступ вместо Java методов |
| `core/research/GlobalResearchBranch.java` | `getSortOrder` | частично | minecolonies-research/src/global.rs::Branch::from_json → поля Branch; публичный доступ вместо Java методов |
| `core/research/GlobalResearchBranch.java` | `getSubtitle` | частично | minecolonies-research/src/global.rs::Branch::from_json → поля Branch; публичный доступ вместо Java методов |
| `core/research/GlobalResearchBranch.java` | `getType` | частично | minecolonies-research/src/global.rs::Branch::from_json → поля Branch; публичный доступ вместо Java методов |
| `core/research/GlobalResearchBranch.java` | `writeToNBT` | TODO(Port) группа 6 | minecolonies-research/src/global.rs::Branch::from_json; NBT глобального дерева и отправка не подключены |
| `core/research/GlobalResearchEffect.java` | `getEffect` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches → ResearchEffect; текстовые аргументы Java не строятся |
| `core/research/GlobalResearchEffect.java` | `getId` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches → ResearchEffect; текстовые аргументы Java не строятся |
| `core/research/GlobalResearchEffect.java` | `getName` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches → ResearchEffect; текстовые аргументы Java не строятся |
| `core/research/GlobalResearchEffect.java` | `getRegistryEntry` | не нужно | minecolonies-research/src/global.rs::ResearchEffect; конкретный Rust-тип заменяет Forge registry entry |
| `core/research/GlobalResearchEffect.java` | `getSubtitle` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches → ResearchEffect; текстовые аргументы Java не строятся |
| `core/research/GlobalResearchEffect.java` | `overrides` | перенесено | minecolonies-research/src/global.rs::ResearchEffect::overrides |
| `core/research/GlobalResearchEffect.java` | `writeToNBT` | TODO(Port) группа 6 | minecolonies-research/src/global.rs::ResearchEffect; сериализация глобальных эффектов для сети отсутствует |
| `core/research/GlobalResearchFactory.java` | `deserialize` | TODO(Port) группа 6 | minecolonies-research/src/global.rs::Research; Java NBT/packet GlobalResearchFactory не подключена |
| `core/research/GlobalResearchFactory.java` | `getFactoryInputType` | не нужно | minecolonies-research/src/global.rs::Research; статические Rust-типы вместо Java TypeToken |
| `core/research/GlobalResearchFactory.java` | `getFactoryOutputType` | не нужно | minecolonies-research/src/global.rs::Research; статические Rust-типы вместо Java TypeToken |
| `core/research/GlobalResearchFactory.java` | `getNewInstance` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::parse_researches; создаётся из JSON, не через фабрику |
| `core/research/GlobalResearchFactory.java` | `getSerializationId` | TODO(Port) группа 6 | minecolonies-research/src/global.rs::Research; Java NBT/packet GlobalResearchFactory не подключена |
| `core/research/GlobalResearchFactory.java` | `serialize` | TODO(Port) группа 6 | minecolonies-research/src/global.rs::Research; Java NBT/packet GlobalResearchFactory не подключена |
| `core/research/GlobalResearchTree.java` | `addBranchData` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::from_json/calc_tree; полный reload snapshot вместо инкрементальной регистрации |
| `core/research/GlobalResearchTree.java` | `addResearch` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::from_json/calc_tree; полный reload snapshot вместо инкрементальной регистрации |
| `core/research/GlobalResearchTree.java` | `getAutostartResearches` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::from_json → autostart; хранятся ID |
| `core/research/GlobalResearchTree.java` | `getBranchData` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::branch/base_time; отсутствующая ветка по branch() возвращает None |
| `core/research/GlobalResearchTree.java` | `getBranches` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::sorted_branches; порядок сортируется, Java возвращает ключи |
| `core/research/GlobalResearchTree.java` | `getEffectsForResearch` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::find → Research.effects; отдельного Java метода нет |
| `core/research/GlobalResearchTree.java` | `getPrimaryResearch` | перенесено | minecolonies-research/src/global.rs::GlobalResearchTree::primary_research |
| `core/research/GlobalResearchTree.java` | `getResearch` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::research/find; неизвестная ветка безопасно возвращает None |
| `core/research/GlobalResearchTree.java` | `getResearchForEffect` | частично | minecolonies-research/src/global.rs::effect_index; строится по запросу, а не поддерживается при регистрации |
| `core/research/GlobalResearchTree.java` | `getResearchResetCosts` | TODO(Port) группа 6 | research_messages.rs::start; сброс и его конфиг-стоимость не подключены |
| `core/research/GlobalResearchTree.java` | `handleGlobalResearchTreeMessage` | TODO(Port) группа 6 | research_data.rs::Loader::prepare; глобальный сетевой снимок не реализован |
| `core/research/GlobalResearchTree.java` | `hasResearch` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::has_research/research; два Java overload представлены отдельно |
| `core/research/GlobalResearchTree.java` | `hasResearchEffect` | перенесено | minecolonies-research/src/global.rs::GlobalResearchTree::has_effect |
| `core/research/GlobalResearchTree.java` | `isResearchRequirementsFulfilled` | частично | minecolonies-research/src/local.rs::ColonyResearch::requirement_met/try_start; проверка только поддержанных типов |
| `core/research/GlobalResearchTree.java` | `reset` | частично | minecolonies-research/src/global.rs::GlobalResearchTree::from_json/calc_tree; полный reload snapshot вместо инкрементальной регистрации |
| `core/research/GlobalResearchTree.java` | `sendGlobalResearchTreePackets` | TODO(Port) группа 6 | research_data.rs::Loader::prepare; глобальный сетевой снимок не реализован |
| `core/research/GlobalResearchTree.java` | `serializeNetworkData` | TODO(Port) группа 6 | research_data.rs::Loader::prepare; глобальный сетевой снимок не реализован |
| `core/research/GlobalResearchTreeMessage.java` | `fromBytes` | TODO(Port) группа 6 | research_view.rs::register; синхронизируется локальное дерево, не глобальное |
| `core/research/GlobalResearchTreeMessage.java` | `getExecutionSide` | TODO(Port) группа 6 | research_view.rs::register; синхронизируется локальное дерево, не глобальное |
| `core/research/GlobalResearchTreeMessage.java` | `onExecute` | TODO(Port) группа 6 | research_view.rs::register; синхронизируется локальное дерево, не глобальное |
| `core/research/GlobalResearchTreeMessage.java` | `toBytes` | TODO(Port) группа 6 | research_view.rs::register; синхронизируется локальное дерево, не глобальное |
| `core/research/LocalResearch.java` | `getBranch` | частично | minecolonies-research/src/local.rs::LocalResearch → публичные поля; Rust u32 вместо Java int |
| `core/research/LocalResearch.java` | `getDepth` | частично | minecolonies-research/src/local.rs::LocalResearch → публичные поля; Rust u32 вместо Java int |
| `core/research/LocalResearch.java` | `getId` | частично | minecolonies-research/src/local.rs::LocalResearch → публичные поля; Rust u32 вместо Java int |
| `core/research/LocalResearch.java` | `getProgress` | частично | minecolonies-research/src/local.rs::LocalResearch → публичные поля; Rust u32 вместо Java int |
| `core/research/LocalResearch.java` | `getState` | частично | minecolonies-research/src/local.rs::LocalResearch → публичные поля; Rust u32 вместо Java int |
| `core/research/LocalResearch.java` | `research` | частично | minecolonies-research/src/local.rs::ColonyResearch::research; событие завершения для квестов не передаётся |
| `core/research/LocalResearch.java` | `setProgress` | частично | minecolonies-research/src/local.rs::LocalResearch → публичные поля; Rust u32 вместо Java int |
| `core/research/LocalResearch.java` | `setState` | частично | minecolonies-research/src/local.rs::LocalResearch → публичные поля; Rust u32 вместо Java int |
| `core/research/LocalResearchFactory.java` | `deserialize` | частично | research_nbt.rs::write_record/read_record; NBT реализован, packet overload не реализован |
| `core/research/LocalResearchFactory.java` | `getFactoryInputType` | не нужно | minecolonies-research/src/local.rs::LocalResearch; статические Rust-типы вместо Java TypeToken |
| `core/research/LocalResearchFactory.java` | `getFactoryOutputType` | не нужно | minecolonies-research/src/local.rs::LocalResearch; статические Rust-типы вместо Java TypeToken |
| `core/research/LocalResearchFactory.java` | `getNewInstance` | частично | minecolonies-research/src/local.rs::ColonyResearch::start_free; Rust создаёт запись непосредственно |
| `core/research/LocalResearchFactory.java` | `getSerializationId` | перенесено | research_nbt.rs::write_record → NType 29 |
| `core/research/LocalResearchFactory.java` | `serialize` | частично | research_nbt.rs::write_record/read_record; NBT реализован, packet overload не реализован |
| `core/research/LocalResearchTree.java` | `addResearch` | частично | minecolonies-research/src/local.rs::ColonyResearch::add; Java-событие квеста при завершении не отправляется |
| `core/research/LocalResearchTree.java` | `attemptBeginResearch` | частично | research_messages.rs::start/register; оплата университета, звуки и creative config отсутствуют |
| `core/research/LocalResearchTree.java` | `attemptResetResearch` | частично | research_messages.rs::start, research_nbt.rs::reset_research; TODO(Port) группа 6: сброс завершённого с оплатой |
| `core/research/LocalResearchTree.java` | `branchFinishedHighestLevel` | перенесено | minecolonies-research/src/local.rs::ColonyResearch::branch_finished_highest_level |
| `core/research/LocalResearchTree.java` | `finishResearch` | частично | minecolonies-research/src/local.rs::ColonyResearch::finish; событие QuestObjectiveEventHandler отсутствует |
| `core/research/LocalResearchTree.java` | `getCompletedList` | частично | minecolonies-research/src/local.rs::ColonyResearch::completed; возвращает итератор ID, не Java copy |
| `core/research/LocalResearchTree.java` | `getResearch` | перенесено | minecolonies-research/src/local.rs::ColonyResearch::get |
| `core/research/LocalResearchTree.java` | `getResearchInProgress` | частично | minecolonies-research/src/local.rs::ColonyResearch::in_progress; стабильный порядок вместо HashMap |
| `core/research/LocalResearchTree.java` | `hasCompletedResearch` | перенесено | minecolonies-research/src/local.rs::ColonyResearch::has_completed |
| `core/research/LocalResearchTree.java` | `isComplete` | перенесено | minecolonies-research/src/local.rs::ColonyResearch::is_complete |
| `core/research/LocalResearchTree.java` | `readFromNBT` | частично | research_nbt.rs::load_tree и ColonyResearch::load мигрируют namespace; TODO(Port) группа 6: уведомления квестов |
| `core/research/LocalResearchTree.java` | `removeResearch` | частично | research_nbt.rs::reset_research; TODO(Port) группа 6: сброс завершённого с оплатой |
| `core/research/LocalResearchTree.java` | `resetEffects` | частично | minecolonies-research/src/local.rs::ColonyResearch::recompute_effects; игровой reset не подключён |
| `core/research/LocalResearchTree.java` | `writeToNBT` | частично | research_nbt.rs::save_tree сохраняет расширения при миграции; неоднозначные записи отклоняются |
| `core/research/ResearchEffectCategory.java` | `get` | перенесено | minecolonies-research/src/global.rs::EffectCategory::get |
| `core/research/ResearchEffectCategory.java` | `getDisplay` | перенесено | minecolonies-research/src/global.rs::EffectCategory::display |
| `core/research/ResearchEffectCategory.java` | `getId` | частично | minecolonies-research/src/global.rs::parse_effect_categories → поля EffectCategory; вместо Java getters |
| `core/research/ResearchEffectCategory.java` | `getMaxLevel` | перенесено | minecolonies-research/src/global.rs::EffectCategory::max_level |
| `core/research/ResearchEffectCategory.java` | `getName` | частично | minecolonies-research/src/global.rs::parse_effect_categories → поля EffectCategory; вместо Java getters |
| `core/research/ResearchEffectCategory.java` | `getSubtitle` | частично | minecolonies-research/src/global.rs::parse_effect_categories → поля EffectCategory; вместо Java getters |
| `core/research/ResearchEffectManager.java` | `applyEffect` | перенесено | minecolonies-research/src/local.rs::EffectManager::apply |
| `core/research/ResearchEffectManager.java` | `getEffectStrength` | перенесено | minecolonies-research/src/local.rs::EffectManager::strength |
| `core/research/ResearchEffectManager.java` | `removeAllEffects` | перенесено | minecolonies-research/src/local.rs::EffectManager::clear |

Итого: 1646; сверено: 158; не проверено: 1488.

# Система запросов: статусы Java-методов

Перечень непосредственных методов; частичные порты и совпадения имён не означают совместимость.

| Класс | Метод | Статус |
|---|---|---|
| `StandardRequestManager` | `assignRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `createAndAssignRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `createRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `deserialize` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `deserializeNBT` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `executeDeserializationStepOrMarkForUpdate` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getColony` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getCurrentVersion` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getDataStoreManager` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getFactoryController` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getPlayerResolver` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getProviderHandler` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getProviderResolverAssignmentDataStore` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getRequestForToken` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getRequestHandler` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getRequestIdentitiesDataStore` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getRequestResolverIdentitiesDataStore` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getRequestResolverRequestAssignmentDataStore` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getRequestableTypeRequestResolverAssignmentDataStore` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getResolverForRequest` | Частично: поиск в Java NBT с UUID; объектная семантика и runtime не завершены |
| `StandardRequestManager` | `getResolverForToken` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getResolverHandler` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getRetryingRequestResolver` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getTokenHandler` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `getUpdateHandler` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `isDirty` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `log` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `markDirty` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `markForUpdate` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `onColonyUpdate` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `onProviderAddedToColony` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `onProviderRemovedFromColony` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `onRequesterRemovedFromColony` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `overruleRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `reassignRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `registerDataStore` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `reset` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `serialize` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `serializeNBT` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `setCurrentVersion` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `setDirty` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `setup` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `tick` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `updateIfRequired` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `StandardRequestManager` | `updateRequestState` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `assignRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `assignRequestDefault` | Частично: чистая модель выбирает по типу, приоритету и suitability, устанавливает ASSIGNED до callback и связывает дочерние запросы; Java NBT/runtime не подключены |
| `RequestHandler` | `cleanRequestData` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `createRequest` | Частично: чистая модель создаёт и регистрирует запрос в CREATED; Java NBT и runtime-токены не подключены |
| `RequestHandler` | `getManager` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `getRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `getRequestOrNull` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `getRequestsMadeByRequester` | Частично: поиск токенов запросов в Java NBT по полному UUID requester; runtime-объекты не восстановлены |
| `RequestHandler` | `isAssigned` | Частично: поиск в Java NBT с UUID; объектная семантика и runtime не завершены |
| `RequestHandler` | `onChildRequestCancelled` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `onRequestCancelled` | Частично: атомарная отмена корневых запросов без детей для player и резолверов с пустыми Java-callbacks; прочие случаи отклоняются |
| `RequestHandler` | `onRequestCancelledDirectly` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `onRequestCompleted` | Частично: чистая модель уведомляет событием и возобновляет родителя после последнего ребёнка; live callbacks не подключены |
| `RequestHandler` | `onRequestOverruled` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `onRequestResolved` | Частично: чистая модель назначает follow-up и завершает запрос после их выполнения; Java NBT/runtime не подключены |
| `RequestHandler` | `processDirectCancellationAndNotifyRequesterOf` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `processDirectCancellationOf` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `reassignRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `registerRequest` | Частично: атомарная регистрация подготовленной Java NBT-оболочки, проверка коллизий UUID; создание объекта и runtime не подключены |
| `RequestHandler` | `removeRequester` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `resolve` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestHandler` | `resolveRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `addRequestToResolver` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `getManager` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `getRequestsAssignedToResolver` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `getResolver` | Частично: поиск в Java NBT с UUID; объектная семантика и runtime не завершены |
| `ResolverHandler` | `getResolverForRequest` | Частично: поиск в Java NBT с UUID; объектная семантика и runtime не завершены |
| `ResolverHandler` | `isBeingRemoved` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `onColonyUpdate` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `processResolverForRemoval` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `registerResolver` | Частично: чистая модель индексирует тип и его суперклассы; Java NBT/runtime не подключены |
| `ResolverHandler` | `registerResolvers` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `removeRequestFromResolver` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `removeResolver` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `removeResolverInternal` | Частично: чистая модель удаляет резолвер из индекса типов; Java NBT/runtime не подключены |
| `ResolverHandler` | `removeResolverWithAssignedRequests` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `removeResolverWithoutAssignedRequests` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ResolverHandler` | `removeResolvers` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ProviderHandler` | `getManager` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ProviderHandler` | `getRegisteredResolvers` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ProviderHandler` | `processResolversForRemoval` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ProviderHandler` | `registerProvider` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ProviderHandler` | `removeProvider` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `ProviderHandler` | `removeProviderInternal` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `IRequestResolver` | `attemptResolveRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `IRequestResolver` | `canResolveRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `IRequestResolver` | `getFollowupRequestForCompletion` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `IRequestResolver` | `getPriority` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `IRequestResolver` | `getRequestType` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `IRequestResolver` | `getSuitabilityMetric` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `IRequestResolver` | `isValid` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `IRequestResolver` | `onAssignedRequestBeingCancelled` | Частично: пустые callbacks building, station, warehouse, crafting request и private crafting production при отмене корневого запроса |
| `IRequestResolver` | `onAssignedRequestCancelled` | Частично: пустые callbacks building, station, warehouse, crafting request и private crafting production; player удаляет запрос из списка |
| `IRequestResolver` | `onColonyUpdate` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `IRequestResolver` | `onRequestAssigned` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `IRequestResolver` | `resolveRequest` | TODO(Port): семантика и runtime-интеграция не подтверждены |
| `RequestState` | `deserialize` | Частично: порядок состояний есть в модели; NBT/runtime не проверены |
| `RequestState` | `serialize` | Частично: порядок состояний есть в модели; NBT/runtime не проверены |

Методов: 103.

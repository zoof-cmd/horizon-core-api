# Сверка WorkOrder с Java

## WorkOrderBuilding

- Модель `WorkOrder::for_building`, выбор уровня, путь, проверка строителя и
  существования здания покрыты тестами `build_order_lifecycle`,
  `repair_removal_and_priorities`, `child_buildings_follow_the_parent`.
- `TODO(Port) workorders.rs::WorkManager::add`: события модели не подключены к
  Java `WorkOrderBuilding.onAdded/onRemoved` целиком. В частности, постановка
  строительной ленты и уведомление об изменении здания не выполняются через
  общий обработчик событий. Лента подключена к созданию заказа здания через
  `build_request` и `build_tool_placement`; связи уже поставленных соседей
  пока не пересчитываются.
- `TODO(Port) build_request.rs::notify_order_created`: сообщения о заказах
  зданий отправляются игрокам в принадлежащем колонии чанке с правом
  `RECEIVE_MESSAGES`. Это лишь приближение Java close subscribers: нет учёта
  задержки обновления и явных подписчиков вне чанков колонии.
- `TODO(Library) construction_tape.rs::world_solid`: для Java legacySolid
  используются блоковые collision boxes, а при недоступности — solid render;
  SDK не раскрывает отдельные принудительные solid-флаги блока.
- `TODO(Port) construction_tape.rs::place`: пересчитывать состояния соседних
  блоков ленты при постановке и удалении, как `BlockConstructionTape.updateShape`.
- `TODO(Port) workorders.rs::WorkOrder::for_building`: Java предпочитает флаг
  зеркала из block entity, если она существует; модель использует сохранённый
  флаг здания.

## WorkOrderDecoration

- Режимы, целевой уровень, имя файла и round-trip проверяются тестами
  `decoration_and_plantation_cover_each_java_order_type`,
  `decoration_file_name_matches_java_for_windows_paths` и
  `java_decoration_field_and_miner_mapping_names_and_payloads`.
- `TODO(Port) workorders.rs::WorkManager::add`: созданное событие пока не
  подключает постановку ленты по границам, сообщение менеджерам и advancement
  `CREATE_BUILD_REQUEST`, которые Java запускает для новой декорации.
- `TODO(Port) WorkOrderDecoration.onAdded/onRemoved`: подключить постановку и
  удаление ленты по bounding box при создании и удалении заказа декорации.

## WorkOrderPlantationField

- Цель 1 для build/upgrade/repair и 0 для remove, выбор строителя и NBT-тип
  представлены в модели; режимы и round-trip проверяются тестами.
- `TODO(Port) workorders.rs::WorkManager::add`: событие создания пока не
  вызывает постановку строительной ленты и сообщение менеджерам, как
  `WorkOrderPlantationField.onAdded`; удаление заказа также не подключено к
  удалению ленты по его bounding box.

## WorkOrderMiner

- Создание, привязка к шахте, назначение, NBT и замена повторного ID
  проверяются тестами `miner_orders_and_saves` и
  `miner_order_with_existing_id_replaces_entry_without_reordering`.
- `WorkOrder::load_blueprint_with` моделирует повторную загрузку из
  `Minecolonies Original` и сохраняет выбранный fallback только при успехе.
  `work_order_nbt::load_miner_blueprint` связывает серверный загрузчик с
  сохранением изменённого pack, не заменяя другие поля заказа.
  `TODO(Port) WorkOrderMiner::loadBlueprint`: вызвать эту точку из AI шахтёра;
  Java async-загрузка и кэширование blueprint пока отсутствуют.

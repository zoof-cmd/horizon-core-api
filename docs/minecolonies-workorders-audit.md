# Сверка WorkOrder с Java

## WorkOrderBuilding

- Модель `WorkOrder::for_building`, выбор уровня, путь, проверка строителя и
  существования здания покрыты тестами `build_order_lifecycle`,
  `repair_removal_and_priorities`, `child_buildings_follow_the_parent`.
- `TODO(Port) workorders.rs::WorkManager::add`: события модели не подключены к
  Java `WorkOrderBuilding.onAdded/onRemoved` целиком. В частности, постановка
  строительной ленты и уведомление об изменении здания не выполняются через
  обработчик событий. В моде есть отдельная операция удаления ленты.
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

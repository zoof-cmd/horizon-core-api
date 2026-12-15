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

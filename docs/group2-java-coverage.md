# Группа 2: сверка ColonyView и Action

Статус фиксирует имеющийся код, не прохождение игровых проверок.
`colony_view_minimal` не является полным Java-пакетом.

## ColonyViewMessage / ColonyView.serializeNetworkData

Порядок соответствует Java; `[ ]` означает, что поле ещё не передаётся.

1. [x] ID колонии (`int`).
2. [x] Новая подписка (`boolean`): пока всегда true, не учёт подписок.
3. [x] Измерение заголовка (`UTF`).
4. [x] Имя (`UTF`).
5. [x] Измерение view (`UTF`).
6. [x] Центр (`BlockPos`).
7. [x] Лимит жителей (`int`): пока заглушка 1, TODO(Port), группы 1/3.
8. [x] Потенциальный лимит (`int`): пока заглушка 1, TODO(Port), группы 1/3.
9. [x] Свободные блоки: пустой int-список; TODO(Port), группа 2: реальные блоки.
10. [x] Свободные позиции: пустой int-список; TODO(Port), группа 2: реальные позиции.
11. [x] Счастье (`double`): 5.5 как без жителей; TODO(Port), группа 5: расчёт.
12. [x] Waypoints: пустой int-список; TODO(Port), группа 2: реальные точки.
13. [x] Время с последнего контакта (`int`): 0; TODO(Port), группа 2: отслеживание.
14. [x] Стиль текстур (`UTF`): `default`; TODO(Port), группа 5: выбор.
15. [x] Стиль имён (`UTF`): `default`; TODO(Port), группа 5: выбор.
16. [x] Список доступных файлов имён: пустой int-список; TODO(Port), группа 5: реестр datapack.
17. [x] Флаг request manager: false (без данных); TODO(Port), группа 5: сериализация.
18. [x] Точки спавна налётчиков: пустой int-список; TODO(Port), группа 7.
19. [x] Цвет команды (`int`): WHITE = 15; TODO(Port), группа 2: изменение цвета.
20. [x] Узор флага: пустой `Patterns` NBT; TODO(Port), группа 2: изменение.
21. [x] Время найма: 0; TODO(Port), группа 7: реальное значение.
22. [x] Стиль построек: `pack` колонии или `Colonial`; TODO(Port), группа 4.
23. [x] Идёт рейд: false; TODO(Port), группа 7.
24. [x] Шпионы включены: false; TODO(Port), группа 7.
25. [x] Закреплённые чанки: пустой int-список; TODO(Port), группа 2.
26. [x] Grave manager: пустой `graves` NBT; TODO(Port), группа 5.
27. [x] Statistics manager: полная синхронизация пустого списка; TODO(Port), группа 2.
28. [x] Quest manager: NBT пустых списков и нулевой репутации; TODO(Port), группа 8.
29. [x] День колонии: 0; TODO(Port), группа 2.
30. [x] Travelling manager: пустой `travelerData` NBT; TODO(Port), группа 5.
31. [x] Connection manager: три пустых int-списка; TODO(Port), группа 2.
32. [x] Settings: пять Java bool-настроек true с factory ID 43; TODO(Port), группа 2: управление.

Поля 20–32 пока принимают только зафиксированные пустые NBT/списки, не
полную произвольную Java-сериализацию; заполненные менеджеры требуют реализации.

## Action

`[x]` означает наличие вызова проверки, а не полное соответствие всем исключениям Java.

- [x] ACCESS_HUTS; [x] PLACE_HUTS; [x] BREAK_HUTS.
- [x] EDIT_PERMISSIONS; [x] MANAGE_HUTS.
- [ ] RECEIVE_MESSAGES — TODO(Port), группа 2; [ ] USE_SCAN_TOOL — TODO(Port), группа 2.
- [x] PLACE_BLOCKS; [x] BREAK_BLOCKS.
- [ ] TOSS_ITEM — TODO(Port), группа 2; [ ] PICKUP_ITEM — TODO(Port), группа 2; [x] FILL_BUCKET.
- [x] OPEN_CONTAINER; [x] RIGHTCLICK_BLOCK; [x] RIGHTCLICK_ENTITY (только BlockEntity).
- [ ] THROW_POTION — TODO(Port), группа 2; [ ] SHOOT_ARROW — TODO(Port), группа 2; [x] ATTACK_CITIZEN; [x] ATTACK_ENTITY.
- [ ] TELEPORT_TO_COLONY — TODO(Port), группа 2; [ ] EXPLODE — TODO(Port), группа 2; [ ] RALLY_GUARDS — TODO(Port), группа 7.
- [ ] HURT_CITIZEN — TODO(Port), группа 7; [ ] HURT_VISITOR — TODO(Port), группа 7.
- [ ] MAP_BORDER — TODO(Port), группа 2; [ ] MAP_DEATHS — TODO(Port), группа 2; [x] ACCESS_TOGGLEABLES.

TODO(Port), группа 2: условия защищённой территории, free-block list,
имена и уведомления, события и все непомеченные проверки. Java разрешает
атаку враждебных мобов и отдельные случаи атак охранников; текущая реализация
`ATTACK_CITIZEN` ещё не обрабатывает исключение охранника. Событие `item_toss`
нельзя отменять без восстановления предметов: SDK документирует их потерю.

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
9. [ ] Свободные блоки: int-количество и UTF каждого блока, TODO(Port), группа 2.
10. [ ] Свободные позиции: int-количество и BlockPos каждого, TODO(Port), группа 2.
11. [ ] Счастье (`double`), TODO(Port), группа 5.
12. [ ] Waypoints: int-количество, BlockPos и int состояния каждого, TODO(Port), группа 2.
13. [ ] Время с последнего контакта (`int`), TODO(Port), группа 2.
14. [ ] Стиль текстур (`UTF`), TODO(Port), группа 5.
15. [ ] Стиль имён (`UTF`), TODO(Port), группа 5.
16. [ ] Список доступных файлов имён: int-количество и UTF, TODO(Port), группа 5.
17. [ ] Флаг и условные данные request manager, TODO(Port), группа 5.
18. [ ] Точки спавна налётчиков: int-количество и BlockPos, TODO(Port), группа 7.
19. [ ] Цвет команды (`int`), TODO(Port), группа 2.
20. [ ] Узор флага (`NBT compound`), TODO(Port), группа 2.
21. [ ] Время найма (`long`), TODO(Port), группа 7.
22. [ ] Стиль построек (`UTF`), TODO(Port), группа 4.
23. [ ] Идёт рейд (`boolean`), TODO(Port), группа 7.
24. [ ] Шпионы включены (`boolean`), TODO(Port), группа 7.
25. [ ] Закреплённые чанки: int-количество или -1, далее long, TODO(Port), группа 2.
26. [ ] Grave manager (`NBT compound`), TODO(Port), группа 5.
27. [ ] Statistics manager (`serialize`), TODO(Port), группа 2.
28. [ ] Quest manager (`serialize`), TODO(Port), группа 8.
29. [ ] День колонии (`int`), TODO(Port), группа 2.
30. [ ] Travelling manager (`NBT compound`), TODO(Port), группа 5.
31. [ ] Connection manager (`serializeToView`), TODO(Port), группа 2.
32. [ ] Settings (`serializeToView`), TODO(Port), группа 2.

## Action

`[x]` означает наличие вызова проверки, а не полное соответствие всем исключениям Java.

- [x] ACCESS_HUTS; [x] PLACE_HUTS; [x] BREAK_HUTS.
- [x] EDIT_PERMISSIONS; [x] MANAGE_HUTS.
- [ ] RECEIVE_MESSAGES; [ ] USE_SCAN_TOOL.
- [x] PLACE_BLOCKS; [x] BREAK_BLOCKS.
- [ ] TOSS_ITEM; [ ] PICKUP_ITEM; [x] FILL_BUCKET.
- [x] OPEN_CONTAINER; [x] RIGHTCLICK_BLOCK; [x] RIGHTCLICK_ENTITY (только BlockEntity).
- [ ] THROW_POTION; [ ] SHOOT_ARROW; [x] ATTACK_CITIZEN; [x] ATTACK_ENTITY.
- [ ] TELEPORT_TO_COLONY; [ ] EXPLODE; [ ] RALLY_GUARDS.
- [ ] HURT_CITIZEN; [ ] HURT_VISITOR.
- [ ] MAP_BORDER; [ ] MAP_DEATHS; [x] ACCESS_TOGGLEABLES.

TODO(Port), группа 2: условия защищённой территории, free-block list,
имена и уведомления, события и все непомеченные проверки. Java разрешает
атаку враждебных мобов и отдельные случаи атак охранников; текущая реализация
`ATTACK_CITIZEN` ещё не обрабатывает исключение охранника. Событие `item_toss`
нельзя отменять без восстановления предметов: SDK документирует их потерю.

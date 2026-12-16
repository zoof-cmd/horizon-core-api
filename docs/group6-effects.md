# Эффекты исследований Java: интеграция

Идентификаторы ниже относительны `minecolonies:effects/` и взяты из
`api/research/util/ResearchConstants.java`. Группировка TODO указывает владельца
отсутствующего потребителя, а не утверждает, что соответствующая модель уже
отсутствует в Rust. Пользовательские ID датапаков обрабатываются менеджером без
жёстко заданного списка; здания используют динамический ID своего блока.

## Подключены

- `citizencapaddition` — лимит рождаемости и ёмкость жилья в представлении
  колонии; TODO(Port) группа 5: подключить серверный конфиг лимита.
- `citizeninvslotsaddition` — расширение инвентаря через `save_citizen`;
  TODO(Port) группа 5: остальные пути записи NBT должны также вызывать Java
  `InventoryCitizen.write`, включая полное сохранение колонии.
  Также подключён размер инвентаря для разрешения крафтовых запросов
  (`request_nbt.rs::ColonyRequestWorld::inventory_bonus`).
- `workingdayhaddition` — начало сна.
- `saturationmultiplier` — насыщение при еде.
- `happinessmultiplier` — представления жителя и колонии; не все факторы живые.
- `walkingmultiplier`, `healthaddition` — атрибуты загруженной сущности жителя.
- `healingsaturationlimitaddition`, `regenerationmultiplier` — восстановление
  здоровья; TODO(Port) группа 5: полный жизненный цикл и прочие эффекты updateHealing.
- `workinginrainunlock` — разрешение на работу строителя под дождём;
  TODO(Port) группа 5: остальные профессии, конфигурация и исключения строений.

## Ограничены движком

- `greenrevolution` — TODO(Library) `world/types.rs::LevelHost`, доступ к данным
  колонии в `random_tick`; `docs/library-gaps.md`, группа 7.
- `air` — TODO(Library) `host/entities.rs::entity_max_air_supply`; группа 17.
- `railsunlock`, `vinesunlock` — TODO(Library) `host/mobs.rs::mob_move_to`;
  группа 17.

## Потребители строений

TODO(Port) группа 4: `minimumstockmultiplier`, `min_order`, `plantationlarge`,
`plantationjungle`, `plantationsea`, `plantationexotic`, `plantationnether`,
`beekeep2unlock`, `recipemodeunlock`, `buildermodeunlock`, `telescope`,
`assistanthammerunlock`, `recipesmultiplier` (лимит рецептов модуля крафта).

TODO(Port) группа 7: `enhancesgatedurabilityaddition` (`MECHANIC_ENHANCED_GATES`)
используется логикой атакующих существ.

## Жители, профессии, работа и бой

TODO(Port) группа 5: `archerdamageaddition`, `fleeingspeedaddition`,
`meleedamageaddition`, `resurrectchanceaddition`, `gravedecaybonus`,
`undertakerrun`, `archerarmormultiplier`, `armordurabilitymultiplier`,
`blockattacksmultiplier`, `blockbreakspeedmultiplier`, `blockplacespeedmultiplier`,
`doublearrowsmultiplier`, `farmingmultiplier`, `fleeingdamagemultiplier`,
`growthmultiplier`, `levelingmultiplier`, `meleearmormultiplier`,
`moreoresmultiplier`, `podzolchancemultiplier`, `sleeplessmultiplier`,
`teachingmultiplier`, `tooldurabilitymultiplier`, `looting`, `mounthealth`,
`mountarmor`, `consumearrowsunlock`, `knighttauntmobsunlock`, `guardcrit`,
`minerfireresunlock`, `piercingarrowsunlock`, `platearmorunlock`, `retreatunlock`,
`shieldusageunlock`, `whirlwindabilityunlock`,
`usetotemunlock`, `consumepotions`, `softshoesunlock`, `fishingtreasure`,
`netherexpeditionlog`, `masks`, `vaccines`, `standard`, `marksman`, `huscarl`.

## Рецепты и запросы

TODO(Port) группа 6: `crushing11unlock`,
`knowledgeoftheendunlock`, `knowledgeofthedepthsunlock`, `morescrollsunlock`,
`sifterstringunlock`, `sifterflintunlock`, `sifterironunlock`, `sifterdiamondunlock`.
Разблокировки могут считываться динамически по ID рецепта; завершённый перенос
потребителя нужно проверять отдельно.

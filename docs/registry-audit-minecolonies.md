# Аудит реестра MineColonies

Журнал охватывает все 316 объявлений; строки `TODO` ещё не сверены и не
означают завершения аудита. Статус «частично» сохраняет известные расхождения.

Из 57 ранее неразобранных записей: 3 — `TODO(Port)` (события
использования молотков), 0 — подтверждённый `TODO(Library)`, 54 ещё ожидают
сверки и классификации. Это не сводка всех ранее выявленных ограничений.
Все 14 ранее выделенных block item сверены по наследованию.

| ID | Статус | Причина |
| --- | --- | --- |
| `minecolonies:large_empty_bottle` | частично | `ItemLargeBottle` использует свойства предмета по умолчанию; интерактивное наполнение водой и молоком не перенесено. |
| `minecolonies:large_milk_bottle` | частично | `craftRemainder` перенесён; поведение `ItemLargeBottle` не перенесено. |
| `minecolonies:large_soy_milk_bottle` | частично | `craftRemainder` перенесён; поведение `ItemLargeBottle` не перенесено. |
| `minecolonies:large_water_bottle` | частично | `craftRemainder` перенесён; поведение `ItemLargeBottle` не перенесено. |

| `minecolonies:cheddar_cheese` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:feta_cheese` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:cooked_rice` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Возврат миски задан компонентом. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:tofu` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:flatbread` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:cheese_ravioli` | частично | Еда: 7, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:chicken_broth` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:meat_ravioli` | частично | Еда: 7, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:mint_jelly` | частично | Еда: 7, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:mint_tea` | частично | Еда: 7, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:polenta` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:potato_soup` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:veggie_ravioli` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:yogurt` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:manchet_bread` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:lembas_scone` | частично | Еда: 8, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:muffin` | частично | Еда: 8, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:pottage` | частично | Еда: 9, модификатор 0.25, tier 2; перенесены насыщение и длительность. Возврат миски задан компонентом. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:pasta_plain` | частично | Еда: 11, модификатор 0.25, tier 2; перенесены насыщение и длительность. Возврат миски задан компонентом. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:apple_pie` | частично | Еда: 7, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:plain_cheesecake` | частично | Еда: 11, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:baked_salmon` | частично | Еда: 9, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:eggdrop_soup` | частично | Еда: 13, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:fish_n_chips` | частично | Еда: 13, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:pierogi` | частично | Еда: 11, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:veggie_soup` | частично | Еда: 11, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:yogurt_with_berries` | частично | Еда: 9, модификатор 0.25, tier 2; перенесены насыщение и длительность. Возврат миски задан компонентом. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:borscht` | частично | Еда: 9, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:hand_pie` | частично | Еда: 13, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:mintchoco_cheesecake` | частично | Еда: 13, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:schnitzel` | частично | Еда: 13, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:steak_dinner` | частично | Еда: 12, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:squash_soup` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:cabochis` | частично | Еда: 11, модификатор 0.25, tier 2; перенесены насыщение и длительность. Возврат миски задан компонентом. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:veggie_quiche` | частично | Еда: 7, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:lamb_stew` | частично | Еда: 13, модификатор 0.25, tier 3; перенесены насыщение и длительность. Возврат миски задан компонентом. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:fish_dinner` | частично | Еда: 12, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:pea_soup` | частично | Еда: 7, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:rice_ball` | частично | Еда: 9, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:mutton_dinner` | частично | Еда: 8, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:sushi_roll` | частично | Еда: 13, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:ramen` | частично | Еда: 13, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:fried_rice` | частично | Еда: 13, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:corn_chowder` | частично | Еда: 7, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:tortillas` | частично | Еда: 6, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:pasta_tomato` | частично | Еда: 11, модификатор 0.25, tier 2; перенесены насыщение и длительность. Возврат миски задан компонентом. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:cheese_pizza` | частично | Еда: 13, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:eggplant_dolma` | частично | Еда: 12, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:stuffed_pita` | частично | Еда: 13, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:mushroom_pizza` | частично | Еда: 12, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:spicy_grilled_chicken` | частично | Еда: 7, модификатор 0.1, tier 1; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:pepper_hummus` | частично | Еда: 9, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:kebab` | частично | Еда: 8, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:pita_hummus` | частично | Еда: 12, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:spicy_eggplant` | частично | Еда: 12, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:congee` | частично | Еда: 9, модификатор 0.25, tier 2; перенесены насыщение и длительность. Возврат миски задан компонентом. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:kimchi` | частично | Еда: 11, модификатор 0.25, tier 2; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:stew_trencher` | частично | Еда: 13, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:stuffed_pepper` | частично | Еда: 13, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |
| `minecolonies:tacos` | частично | Еда: 13, модификатор 0.25, tier 3; перенесены насыщение и длительность. Не перенесены tier и подсказки MineColonies. |

| `minecolonies:amazonchiefegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_AMAZONCHIEF, цвета green/yellow. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:amazonegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_AMAZON, цвета green/white. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:amazonspearmanegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_AMAZONSPEARMAN, цвета green/green. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:barbarcheregg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_ARCHERBARBARIAN, цвета orange/green. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:barbarianegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_BARBARIAN, цвета orange/black. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:barbchiefegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_CHIEFBARBARIAN, цвета orange/yellow. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:drownedpiratearcheregg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_DROWNED_ARCHERPIRATE, цвета blue/green. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:drownedpiratecaptainegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_DROWNED_CHIEFPIRATE, цвета blue/yellow. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:drownedpirateegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_DROWNED_PIRATE, цвета blue/white. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:mummyarcheregg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_ARCHERMUMMY, цвета yellow/green. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:mummyegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_MUMMY, цвета yellow/white. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:norsemenarcheregg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_NORSEMEN_ARCHER, цвета black/green. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:norsemenchiefegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_NORSEMEN_CHIEF, цвета black/yellow. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:pharaoegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_PHARAO, цвета yellow/yellow. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:piratearcheregg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_ARCHERPIRATE, цвета red/green. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:piratecaptainegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_CHIEFPIRATE, цвета red/yellow. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:pirateegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_PIRATE, цвета red/white. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |
| `minecolonies:shieldmaidenegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_SHIELDMAIDEN, цвета black/white. Шаблон не реализует появление сущности: `horizon-client/src/block_entity_item.rs::spawn_egg_type`. |

| `minecolonies:butter` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:cornmeal` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:creamcheese` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:manchet_dough` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:muffin_dough` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:raw_noodle` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:soysauce` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |

| `minecolonies:blockhutalchemist` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutarchery` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutbaker` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutbarracks` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutbarrackstower` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutbeekeeper` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutblacksmith` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutbuilder` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutchickenherder` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutcitizen` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutcombatacademy` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutcomposter` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutconcretemixer` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutcook` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutcowboy` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutcrusher` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutdeliveryman` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutdyer` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutenchanter` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutfarmer` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutfisherman` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutfletcher` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutflorist` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutgatehouse` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutglassblower` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutgraveyard` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutguardtower` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhuthospital` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutkitchen` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutlibrary` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutlumberjack` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutmechanic` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutminer` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutmysticalsite` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutnetherworker` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutplantation` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutrabbithutch` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutsawmill` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutschool` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutshepherd` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutsifter` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutsmeltery` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutstable` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutstonemason` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutstonesmeltery` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutswineherder` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhuttavern` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhuttownhall` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutuniversity` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:blockhutwarehouse` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:mediumquarry` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |
| `minecolonies:simplequarry` (block item) | частично | `ItemBlockHut` и `new Item.Properties()`; предмет блока зарегистрирован, подсказки уровня и колонии не перенесены (`AbstractBlockHut::registerBlockItem`, `ItemBlockHut::appendHoverText`). |

| `minecolonies:bell_pepper` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:butternut_squash` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:cabbage` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:chickpea` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:corn` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:durum` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:eggplant` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:garlic` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:mint` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:nether_pepper` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:onion` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:peas` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:rice` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:soybean` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:tomato` (block) | частично | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; шаблон wheat имеет возраст 0–7, правила роста и форма по возрасту не перенесены. |
| `minecolonies:bell_pepper` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:butternut_squash` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:cabbage` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:chickpea` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:corn` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:durum` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:eggplant` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:garlic` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:mint` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:nether_pepper` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:onion` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:peas` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:rice` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:soybean` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |
| `minecolonies:tomato` (block item) | частично | `ItemCrop`: питание 1, насыщение 0.6; размещение только в creative и подсказки биома не перенесены. |

| `minecolonies:blockhutalchemist` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutarchery` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutbaker` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutbarracks` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutbarrackstower` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutbeekeeper` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutblacksmith` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutbuilder` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutchickenherder` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutcitizen` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutcombatacademy` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutcomposter` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutconcretemixer` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutcook` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutcowboy` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutcrusher` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutdeliveryman` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutdyer` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutenchanter` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutfarmer` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutfisherman` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutfletcher` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutflorist` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutgatehouse` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutglassblower` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutgraveyard` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutguardtower` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhuthospital` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutkitchen` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutlibrary` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutlumberjack` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutmechanic` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutminer` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutmysticalsite` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutnetherworker` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutplantation` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutrabbithutch` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutsawmill` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutschool` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutshepherd` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutsifter` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutsmeltery` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutstable` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutstonemason` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutstonesmeltery` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutswineherder` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhuttavern` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhuttownhall` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutuniversity` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:blockhutwarehouse` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:mediumquarry` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |
| `minecolonies:simplequarry` (block) | частично | `AbstractColonyBlock`: hardness 10, WOOD, noOcclusion, facing; бесконечную resistance отклоняет `horizon-mod-package/src/content.rs::check_block`; шаблон barrel добавляет лишнее состояние open. |

| `minecolonies:sifter_mesh_string` | перенесено | `ItemSifterMesh`: durability 500, stack 1, setNoRepair; шаблон stick. |
| `minecolonies:sifter_mesh_flint` | перенесено | `ItemSifterMesh`: durability 1000, stack 1, setNoRepair; шаблон stick. |
| `minecolonies:sifter_mesh_iron` | перенесено | `ItemSifterMesh`: durability 1500, stack 1, setNoRepair; шаблон stick. |
| `minecolonies:sifter_mesh_diamond` | перенесено | `ItemSifterMesh`: durability 2000, stack 1, setNoRepair; шаблон stick. |

| `minecolonies:scroll_tp` | частично | `new Item.Properties().stacksTo(16)` перенесено; `AbstractItemScroll` и действие свитка (использование, привязка к колонии, проверки разрешений) не перенесены. |
| `minecolonies:scroll_area_tp` | частично | `new Item.Properties().stacksTo(16)` перенесено; `AbstractItemScroll` и действие свитка (использование, привязка к колонии, проверки разрешений) не перенесены. |
| `minecolonies:scroll_buff` | частично | `new Item.Properties().stacksTo(16)` перенесено; `AbstractItemScroll` и действие свитка (использование, привязка к колонии, проверки разрешений) не перенесены. |
| `minecolonies:scroll_guard_help` | частично | `new Item.Properties().stacksTo(16)` перенесено; `AbstractItemScroll` и действие свитка (использование, привязка к колонии, проверки разрешений) не перенесены. |
| `minecolonies:scroll_highlight` | частично | `new Item.Properties().stacksTo(16)` перенесено; `AbstractItemScroll` и действие свитка (использование, привязка к колонии, проверки разрешений) не перенесены. |

| `minecolonies:pirate_hat` | частично | `MineColoniesArmorMaterial`: durability 363, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:pirate_top` | частично | `MineColoniesArmorMaterial`: durability 528, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:pirate_leggins` | частично | `MineColoniesArmorMaterial`: durability 495, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:pirate_boots` | частично | `MineColoniesArmorMaterial`: durability 429, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:pirate_cap` | частично | `MineColoniesArmorMaterial`: durability 165, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:pirate_chest` | частично | `MineColoniesArmorMaterial`: durability 240, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:pirate_legs` | частично | `MineColoniesArmorMaterial`: durability 225, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:pirate_shoes` | частично | `MineColoniesArmorMaterial`: durability 195, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:plate_armor_helmet` | частично | `MineColoniesArmorMaterial`: durability 407, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:plate_armor_chest` | частично | `MineColoniesArmorMaterial`: durability 592, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:plate_armor_legs` | частично | `MineColoniesArmorMaterial`: durability 555, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:plate_armor_boots` | частично | `MineColoniesArmorMaterial`: durability 481, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |
| `minecolonies:santa_hat` | частично | `MineColoniesArmorMaterial`: durability 5500, stack 1; прочность и материал ремонта перенесены; параметры брони и звук экипировки требуют переноса. |

| `minecolonies:barrel_block` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockconstructiontape` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockhutfield` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockhutplantationfield` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockminecoloniesgrave` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockminecoloniesnamedgrave` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockminecoloniesrack` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockpostbox` (block item) | частично | `AbstractColonyBlock::registerBlockItem`: ItemBlockHut с обычными Item.Properties (stack 64, без durability/food/rarity/fireResistant/remainder); TODO(Port): события/tooltip колонии. |
| `minecolonies:blockstash` (block item) | частично | `AbstractColonyBlock::registerBlockItem`: ItemBlockHut с обычными Item.Properties (stack 64, без durability/food/rarity/fireResistant/remainder); TODO(Port): события/tooltip колонии. |
| `minecolonies:blockwaypoint` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:composted_dirt` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:decorationcontroller` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:farmland` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:floodedfarmland` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |

| `minecolonies:barrel_block` (block) | TODO | `BlockBarrel`, `minecolonies/src/main/java/com/minecolonies/core/blocks/BlockBarrel.java:42`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:blockconstructiontape` (block) | TODO | `BlockConstructionTape`, `minecolonies/src/main/java/com/minecolonies/core/blocks/decorative/BlockConstructionTape.java:40`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:blockhutfield` (block) | TODO | `BlockScarecrow`, `minecolonies/src/main/java/com/minecolonies/api/blocks/huts/AbstractBlockMinecoloniesDefault.java:44`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:blockhutplantationfield` (block) | TODO | `BlockPlantationField`, `minecolonies/src/main/java/com/minecolonies/core/blocks/BlockPlantationField.java:61`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:blockminecoloniesgrave` (block) | TODO | `BlockMinecoloniesGrave`, `minecolonies/src/main/java/com/minecolonies/core/blocks/BlockMinecoloniesGrave.java:54`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:blockminecoloniesnamedgrave` (block) | TODO | `BlockMinecoloniesNamedGrave`, `minecolonies/src/main/java/com/minecolonies/core/blocks/BlockMinecoloniesNamedGrave.java:42`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:blockminecoloniesrack` (block) | TODO | `BlockMinecoloniesRack`, `minecolonies/src/main/java/com/minecolonies/core/blocks/BlockMinecoloniesRack.java:71`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:blockpostbox` (block) | TODO | `BlockPostBox`, `minecolonies/src/main/java/com/minecolonies/core/blocks/huts/BlockPostBox.java:31`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:blockstash` (block) | TODO | `BlockStash`, `minecolonies/src/main/java/com/minecolonies/core/blocks/huts/BlockStash.java:45`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:blockwaypoint` (block) | TODO | `BlockWaypoint`, `minecolonies/src/main/java/com/minecolonies/core/blocks/schematic/BlockWaypoint.java:22`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:colony_banner` (block) | TODO | `BlockColonyFlagBanner`, `minecolonies/src/main/java/com/minecolonies/api/blocks/decorative/AbstractColonyFlagBanner.java:32`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:colony_wall_banner` (block) | TODO | `BlockColonyFlagWallBanner`, `minecolonies/src/main/java/com/minecolonies/api/blocks/decorative/AbstractColonyFlagBanner.java:33`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:colonysign` (block) | TODO | `BlockColonySign`, `minecolonies/src/main/java/com/minecolonies/core/blocks/BlockColonySign.java:56`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:composted_dirt` (block) | TODO | `BlockCompostedDirt`, `minecolonies/src/main/java/com/minecolonies/core/blocks/BlockCompostedDirt.java:28`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:decorationcontroller` (block) | TODO | `BlockDecorationController`, `minecolonies/src/main/java/com/minecolonies/core/blocks/BlockDecorationController.java:61`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:farmland` (block) | TODO | `MinecoloniesFarmland`, `minecolonies/src/main/java/com/minecolonies/core/blocks/MinecoloniesFarmland.java:51`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:floodedfarmland` (block) | TODO | `MinecoloniesFarmland`, `minecolonies/src/main/java/com/minecolonies/core/blocks/MinecoloniesFarmland.java:52`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:gate_iron` (block) | TODO | `BlockGate`, `minecolonies/src/main/java/com/minecolonies/api/blocks/decorative/AbstractBlockGate.java:45`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:gate_wood` (block) | TODO | `BlockGate`, `minecolonies/src/main/java/com/minecolonies/api/blocks/decorative/AbstractBlockGate.java:46`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:colony_banner` (block item) | TODO | `ItemColonyFlagBanner`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:301`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:colonysign` (block item) | TODO | `ItemColonySign`, `minecolonies/src/main/java/com/minecolonies/core/blocks/BlockColonySign.java:56`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:gate_iron` (block item) | TODO | `ItemGate`, `minecolonies/src/main/java/com/minecolonies/api/blocks/decorative/AbstractBlockGate.java:45`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:gate_wood` (block item) | TODO | `ItemGate`, `minecolonies/src/main/java/com/minecolonies/api/blocks/decorative/AbstractBlockGate.java:46`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:adventure_token` | TODO | `ItemAdventureToken`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:280`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:ancienttome` | TODO | `ItemAncientTome`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:255`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:assistanthammer_diamond` | частично | durability 1000, stack 1; TODO(Port): событие использования молотка и радиус 3 (`ItemAssistantHammer::useOn`, `use`). |
| `minecolonies:assistanthammer_gold` | частично | durability 200, stack 1; TODO(Port): событие использования молотка и радиус 1 (`ItemAssistantHammer::useOn`, `use`). |
| `minecolonies:assistanthammer_iron` | частично | durability 400, stack 1; TODO(Port): событие использования молотка и радиус 2 (`ItemAssistantHammer::useOn`, `use`). |
| `minecolonies:banner_rally_guards` | TODO | `ItemBannerRallyGuards`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:253`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:bread_dough` | TODO | `ItemBreadDough`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:270`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:build_goggles` | TODO | `ItemBuildGoggles`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:310`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:cake_batter` | TODO | `ItemCakeBatter`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:272`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:chiefsword` | TODO | `ItemChiefSword`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:256`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:chorus_bread` | TODO | `ItemChorusBread`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:278`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:clipboard` | TODO | `ItemClipboard`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:257`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:colonymap` | TODO | `ItemColonyMap`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:268`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:compost` | TODO | `ItemCompost`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:258`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:cookie_dough` | TODO | `ItemCookieDough`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:271`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:firearrow` | TODO | `ItemFireArrow`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:263`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:golden_bread` | TODO | `ItemGoldenBread`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:277`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:iron_scimitar` | TODO | `ItemIronScimitar`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:260`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:magicpotion` | TODO | `ItemMagicPotion`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:309`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:milky_bread` | TODO | `ItemMilkyBread`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:275`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:mistletoe` | TODO | `ItemMistletoe`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:265`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:pharaoscepter` | TODO | `ItemPharaoScepter`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:262`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:questlog` | TODO | `ItemQuestLog`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:267`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:raw_pumpkin_pie` | TODO | `ItemRawPumpkinPie`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:273`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:resourcescroll` | TODO | `ItemResourceScroll`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:259`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:scan_analyzer` | TODO | `ItemScanAnalyzer`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:247`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:scepterbeekeeper` | TODO | `ItemScepterBeekeeper`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:264`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:scepterguard` | TODO | `ItemScepterGuard`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:249`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:scepterlumberjack` | TODO | `ItemScepterLumberjack`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:261`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:scepterpermission` | TODO | `ItemScepterPermission`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:248`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:spear` | TODO | `ItemSpear`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:266`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:sugary_bread` | TODO | `ItemSugaryBread`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:276`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:supplycampdeployer` | TODO | `ItemSupplyCampDeployer`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:254`: требуется сверить наследование, свойства и поведение с реестром. |
| `minecolonies:supplychestdeployer` | TODO | `ItemSupplyChestDeployer`, `minecolonies/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java:246`: требуется сверить наследование, свойства и поведение с реестром. |

Источник: `ModItemsInitializer.java:241–244`, `ItemLargeBottle.java:37–40,44–120`.

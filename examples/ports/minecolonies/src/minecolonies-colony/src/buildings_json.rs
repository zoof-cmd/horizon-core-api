pub(crate) const BUILDINGS: &str = r##"{
 "buildings": [
  {
   "block": "blockHutArchery",
   "class": "BuildingArchery",
   "id": "minecolonies:archery",
   "max_level": 5,
   "modules": [
    "archery_work",
    "bed",
    "min_stock",
    "stats_module"
   ],
   "schematic": "archery"
  },
  {
   "block": "blockHutBaker",
   "class": "BuildingBaker",
   "id": "minecolonies:baker",
   "max_level": 5,
   "modules": [
    "baker_work",
    "baker_craft",
    "craft_task_view",
    "baker_smelt",
    "craft_settings",
    "furnace",
    "min_stock",
    "itemlist_fuel",
    "stats_module"
   ],
   "schematic": "baker"
  },
  {
   "block": "blockHutBarracks",
   "class": "BuildingBarracks",
   "id": "minecolonies:barracks",
   "max_level": 5,
   "modules": [
    "min_stock",
    "barracks_stats_module"
   ],
   "schematic": "barracks"
  },
  {
   "block": "blockHutBarracksTower",
   "class": "BuildingBarracksTower",
   "id": "minecolonies:barrackstower",
   "max_level": 5,
   "modules": [
    "knight_barracks_work",
    "ranger_barracks_work",
    "druid_barracks_work",
    "huscarl_barracks_work",
    "marksman_barracks_work",
    "tool_scepterguard_view",
    "guard_entity_list",
    "guard_settings",
    "min_stock",
    "bed",
    "stats_module"
   ],
   "schematic": "barrackstower"
  },
  {
   "block": "blockHutBlacksmith",
   "class": "BuildingBlacksmith",
   "id": "minecolonies:blacksmith",
   "max_level": 5,
   "modules": [
    "blacksmith_work",
    "blacksmith_craft",
    "craft_settings",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "blacksmith"
  },
  {
   "block": "blockHutBuilder",
   "class": "BuildingBuilder",
   "id": "minecolonies:builder",
   "max_level": 5,
   "modules": [
    "builder_work",
    "builder_craft",
    "buildingresources",
    "builder_settings",
    "workorderlist",
    "min_stock",
    "stats_module"
   ],
   "schematic": "builder"
  },
  {
   "block": "blockHutChickenHerder",
   "class": "BuildingChickenHerder",
   "id": "minecolonies:chickenherder",
   "max_level": 5,
   "modules": [
    "chickenherder_work",
    "chickenherder_herding",
    "chickenherder_breeding_settings",
    "min_stock",
    "stats_module"
   ],
   "schematic": "chickenherder"
  },
  {
   "block": "blockHutCombatAcademy",
   "class": "BuildingCombatAcademy",
   "id": "minecolonies:combatacademy",
   "max_level": 5,
   "modules": [
    "knight_training",
    "min_stock",
    "bed",
    "stats_module"
   ],
   "schematic": "combatacademy"
  },
  {
   "block": "blockHutComposter",
   "class": "BuildingComposter",
   "id": "minecolonies:composter",
   "max_level": 5,
   "modules": [
    "composter_work",
    "composter_settings",
    "itemlist_compostable",
    "stats_module"
   ],
   "schematic": "composter"
  },
  {
   "block": "blockHutCook",
   "class": "BuildingCook",
   "id": "minecolonies:cook",
   "max_level": 5,
   "modules": [
    "cook_craft",
    "furnace",
    "itemlist_fuel",
    "restaurant_menu",
    "stats_module"
   ],
   "schematic": "cook"
  },
  {
   "block": "blockHutCowboy",
   "class": "BuildingCowboy",
   "id": "minecolonies:cowboy",
   "max_level": 5,
   "modules": [
    "cowherder_work",
    "cowherder_herding",
    "cowherder_settings",
    "min_stock",
    "stats_module"
   ],
   "schematic": "cowboy"
  },
  {
   "block": "blockHutStable",
   "class": "BuildingStable",
   "id": "minecolonies:stable",
   "max_level": 5,
   "modules": [
    "cavalry_stable_work",
    "bed",
    "stablemaster_work",
    "stablemaster_herding",
    "guard_entity_list",
    "stable_settings",
    "min_stock",
    "stats_module"
   ],
   "schematic": "stable"
  },
  {
   "block": "blockHutCrusher",
   "class": "BuildingCrusher",
   "id": "minecolonies:crusher",
   "max_level": 5,
   "modules": [
    "crusher_work",
    "crusher_craft",
    "crusher_settings",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "crusher"
  },
  {
   "block": "blockHutDeliveryman",
   "class": "BuildingDeliveryman",
   "id": "minecolonies:deliveryman",
   "max_level": 5,
   "modules": [
    "courier_work",
    "courier_task_view",
    "stats_module"
   ],
   "schematic": "deliveryman"
  },
  {
   "block": "blockHutFarmer",
   "class": "BuildingFarmer",
   "id": "minecolonies:farmer",
   "max_level": 5,
   "modules": [
    "farmer_work",
    "farmer_craft",
    "farmer_fields",
    "farmer_settings",
    "craft_task_view",
    "min_stock",
    "stats_module"
   ],
   "schematic": "farmer"
  },
  {
   "block": "blockHutFisherman",
   "class": "BuildingFisherman",
   "id": "minecolonies:fisherman",
   "max_level": 5,
   "modules": [
    "fisher_work",
    "min_stock",
    "stats_module"
   ],
   "schematic": "fisherman"
  },
  {
   "block": "blockHutGuardTower",
   "class": "BuildingGuardTower",
   "id": "minecolonies:guardtower",
   "max_level": 5,
   "modules": [
    "knight_tower_work",
    "ranger_tower_work",
    "marksman_tower_work",
    "huscarl_tower_work",
    "tool_scepterguard_view",
    "guard_entity_list",
    "guard_settings",
    "min_stock",
    "bed",
    "stats_module"
   ],
   "schematic": "guardtower"
  },
  {
   "block": "blockHutHome",
   "class": "DefaultBuildingInstance",
   "id": "minecolonies:residence",
   "max_level": 5,
   "modules": [
    "home",
    "living",
    "bed"
   ],
   "schematic": "residence"
  },
  {
   "block": "blockHutLibrary",
   "class": "BuildingLibrary",
   "id": "minecolonies:library",
   "max_level": 5,
   "modules": [
    "student_work",
    "min_stock",
    "stats_module"
   ],
   "schematic": "library"
  },
  {
   "block": "blockHutLumberjack",
   "class": "BuildingLumberjack",
   "id": "minecolonies:lumberjack",
   "max_level": 5,
   "modules": [
    "forester_work",
    "forester_craft",
    "forester_settings",
    "forester_zone",
    "itemlist_sapling",
    "craft_task_view",
    "min_stock",
    "stats_module"
   ],
   "schematic": "lumberjack"
  },
  {
   "block": "blockHutMiner",
   "class": "BuildingMiner",
   "id": "minecolonies:miner",
   "max_level": 5,
   "modules": [
    "miner_work",
    "quarrier_work",
    "miner_craft",
    "miner_levels",
    "miner_settings",
    "miner_guard_assign",
    "buildingresources",
    "min_stock",
    "stats_module"
   ],
   "schematic": "miner"
  },
  {
   "block": "blockHutSawmill",
   "class": "BuildingSawmill",
   "id": "minecolonies:sawmill",
   "max_level": 5,
   "modules": [
    "sawmill_work",
    "sawmill_craft",
    "sawmill_do_craft",
    "craft_settings",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "sawmill"
  },
  {
   "block": "blockHutShepherd",
   "class": "BuildingShepherd",
   "id": "minecolonies:shepherd",
   "max_level": 5,
   "modules": [
    "sheperd_work",
    "sheperd_herding",
    "sheperd_settings",
    "min_stock",
    "stats_module"
   ],
   "schematic": "shepherd"
  },
  {
   "block": "blockHutSifter",
   "class": "BuildingSifter",
   "id": "minecolonies:sifter",
   "max_level": 5,
   "modules": [
    "sifter_work",
    "sifter_craft",
    "min_stock",
    "stats_module"
   ],
   "schematic": "sifter"
  },
  {
   "block": "blockHutSmeltery",
   "class": "BuildingSmeltery",
   "id": "minecolonies:smeltery",
   "max_level": 5,
   "modules": [
    "smelter_work",
    "smelter_smelting",
    "smelter_orebreak",
    "furnace",
    "itemlist_fuel",
    "itemlist_ore",
    "min_stock",
    "smelter_settings",
    "stats_module"
   ],
   "schematic": "smeltery"
  },
  {
   "block": "blockHutStonemason",
   "class": "BuildingStonemason",
   "id": "minecolonies:stonemason",
   "max_level": 5,
   "modules": [
    "stonemason_work",
    "stonemason_craft",
    "stonemason_do_craft",
    "craft_settings",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "stonemason"
  },
  {
   "block": "blockHutStoneSmeltery",
   "class": "BuildingStoneSmeltery",
   "id": "minecolonies:stonesmeltery",
   "max_level": 5,
   "modules": [
    "stonesmelter_work",
    "stonesmelter_smelting",
    "craft_settings",
    "furnace",
    "itemlist_fuel",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "stonesmeltery"
  },
  {
   "block": "blockHutSwineHerder",
   "class": "BuildingSwineHerder",
   "id": "minecolonies:swineherder",
   "max_level": 5,
   "modules": [
    "swineherder_work",
    "swineherder_herding",
    "swineherder_settings",
    "min_stock",
    "stats_module"
   ],
   "schematic": "swineherder"
  },
  {
   "block": "blockHutTownHall",
   "class": "BuildingTownHall",
   "id": "minecolonies:townhall",
   "max_level": 5,
   "modules": [
    "townhall_settings"
   ],
   "schematic": "townhall"
  },
  {
   "block": "blockHutWareHouse",
   "class": "BuildingWareHouse",
   "id": "minecolonies:warehouse",
   "max_level": 5,
   "modules": [
    "warehouse_couriers",
    "warehouse_options",
    "min_stock",
    "warehouse_request_queue"
   ],
   "schematic": "warehouse"
  },
  {
   "block": "blockPostBox",
   "class": "PostBox",
   "id": "minecolonies:postbox",
   "max_level": 1,
   "modules": [
    "min_stock_postbox"
   ],
   "schematic": "postbox"
  },
  {
   "block": "blockHutFlorist",
   "class": "BuildingFlorist",
   "id": "minecolonies:florist",
   "max_level": 5,
   "modules": [
    "florist_work",
    "florist_items",
    "min_stock",
    "stats_module"
   ],
   "schematic": "florist"
  },
  {
   "block": "blockHutEnchanter",
   "class": "BuildingEnchanter",
   "id": "minecolonies:enchanter",
   "max_level": 5,
   "modules": [
    "enchanter_work",
    "enchanter_craft",
    "enchanter_stations",
    "min_stock",
    "stats_module"
   ],
   "schematic": "enchanter"
  },
  {
   "block": "blockHutUniversity",
   "class": "BuildingUniversity",
   "id": "minecolonies:university",
   "max_level": 5,
   "modules": [
    "university_work",
    "university_research",
    "stats_module"
   ],
   "schematic": "university"
  },
  {
   "block": "blockHutHospital",
   "class": "BuildingHospital",
   "id": "minecolonies:hospital",
   "max_level": 5,
   "modules": [
    "healer_work",
    "min_stock",
    "stats_module"
   ],
   "schematic": "hospital"
  },
  {
   "block": "blockStash",
   "class": "Stash",
   "id": "minecolonies:stash",
   "max_level": 0,
   "modules": [],
   "schematic": "stash"
  },
  {
   "block": "blockHutSchool",
   "class": "BuildingSchool",
   "id": "minecolonies:school",
   "max_level": 5,
   "modules": [
    "teacher_work",
    "pupil_work",
    "min_stock",
    "stats_module"
   ],
   "schematic": "school"
  },
  {
   "block": "blockHutGlassblower",
   "class": "BuildingGlassblower",
   "id": "minecolonies:glassblower",
   "max_level": 5,
   "modules": [
    "glassblower_work",
    "glassblower_craft",
    "glassblower_do_craft",
    "glassblower_smelting",
    "craft_settings",
    "furnace",
    "itemlist_fuel",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "glassblower"
  },
  {
   "block": "blockHutDyer",
   "class": "BuildingDyer",
   "id": "minecolonies:dyer",
   "max_level": 5,
   "modules": [
    "dyer_work",
    "dyer_craft",
    "dyer_smelt",
    "craft_settings",
    "furnace",
    "itemlist_fuel",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "dyer"
  },
  {
   "block": "blockHutFletcher",
   "class": "BuildingFletcher",
   "id": "minecolonies:fletcher",
   "max_level": 5,
   "modules": [
    "fletcher_work",
    "fletcher_craft",
    "fletcher_do_craft",
    "craft_settings",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "fletcher"
  },
  {
   "block": "blockHutTavern",
   "class": "DefaultBuildingInstance",
   "id": "minecolonies:tavern",
   "max_level": 3,
   "modules": [
    "tavern_living",
    "tavern_visitor",
    "bed",
    "stats_module",
    "tavern_settings"
   ],
   "schematic": "tavern"
  },
  {
   "block": "blockHutMechanic",
   "class": "BuildingMechanic",
   "id": "minecolonies:mechanic",
   "max_level": 5,
   "modules": [
    "mechanic_work",
    "mechanic_craft",
    "mechanic_do_craft",
    "craft_settings",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "mechanic"
  },
  {
   "block": "blockHutPlantation",
   "class": "BuildingPlantation",
   "id": "minecolonies:plantation",
   "max_level": 5,
   "modules": [
    "plantation_work",
    "plantation_craft",
    "plantation_fields",
    "plantation_settings",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "plantation"
  },
  {
   "block": "blockHutRabbitHutch",
   "class": "BuildingRabbitHutch",
   "id": "minecolonies:rabbithutch",
   "max_level": 5,
   "modules": [
    "rabbitherder_work",
    "rabbitherder_herding",
    "rabbitherder_settings",
    "min_stock",
    "stats_module"
   ],
   "schematic": "rabbithutch"
  },
  {
   "block": "blockHutConcreteMixer",
   "class": "BuildingConcreteMixer",
   "id": "minecolonies:concretemixer",
   "max_level": 5,
   "modules": [
    "concretemixer_work",
    "concretemixer_craft",
    "craft_settings",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "concretemixer"
  },
  {
   "block": "blockHutBeekeeper",
   "class": "BuildingBeekeeper",
   "id": "minecolonies:beekeeper",
   "max_level": 5,
   "modules": [
    "beekeeper_work",
    "beekeeper_tool",
    "beekeeper_herding",
    "beekeeper_settings",
    "itemlist_flower",
    "min_stock",
    "stats_module"
   ],
   "schematic": "beekeeper"
  },
  {
   "block": "blockHutMysticalSite",
   "class": "BuildingMysticalSite",
   "id": "minecolonies:mysticalsite",
   "max_level": 5,
   "modules": [],
   "schematic": "mysticalsite"
  },
  {
   "block": "blockHutGraveyard",
   "class": "BuildingGraveyard",
   "id": "minecolonies:graveyard",
   "max_level": 5,
   "modules": [
    "graveyard_work",
    "graveyard",
    "min_stock",
    "stats_module"
   ],
   "schematic": "graveyard"
  },
  {
   "block": "blockHutNetherWorker",
   "class": "BuildingNetherWorker",
   "id": "minecolonies:netherworker",
   "max_level": 5,
   "modules": [
    "netherworker_work",
    "netherworker_craft",
    "netherworker_expedition",
    "netherworker_settings",
    "netherminer_menu",
    "craft_task_view",
    "min_stock",
    "stats_module"
   ],
   "schematic": "netherworker"
  },
  {
   "block": "blockSimpleQuarry",
   "class": "DefaultBuildingInstance",
   "id": "minecolonies:simplequarry",
   "max_level": 1,
   "modules": [
    "simple_quarry"
   ],
   "schematic": "simplequarry"
  },
  {
   "block": "blockMediumQuarry",
   "class": "DefaultBuildingInstance",
   "id": "minecolonies:mediumquarry",
   "max_level": 1,
   "modules": [
    "medium_quarry"
   ],
   "schematic": "mediumquarry"
  },
  {
   "block": "blockHutAlchemist",
   "class": "BuildingAlchemist",
   "id": "minecolonies:alchemist",
   "max_level": 5,
   "modules": [
    "alchemist_work",
    "alchemist_craft",
    "alchemist_brew",
    "craft_task_view",
    "stats_module"
   ],
   "schematic": "alchemist"
  },
  {
   "block": "blockHutKitchen",
   "class": "BuildingKitchen",
   "id": "minecolonies:kitchen",
   "max_level": 5,
   "modules": [
    "min_stock",
    "craft_task_view",
    "chef_work",
    "chef_craft",
    "chef_smelt",
    "furnace",
    "itemlist_fuel",
    "stats_module"
   ],
   "schematic": "kitchen"
  },
  {
   "block": "blockHutGateHouse",
   "class": "BuildingGateHouse",
   "id": "minecolonies:gatehouse",
   "max_level": 3,
   "modules": [
    "knight_gate_work",
    "ranger_gate_work",
    "guard_entity_list",
    "gate_guard_settings",
    "min_stock",
    "bed",
    "stats_module",
    "colony_connections"
   ],
   "schematic": "gatehouse"
  }
 ],
 "modules": [
  {
   "crafting_job": "minecolonies:alchemist",
   "key": "alchemist_brew",
   "kind": "BuildingAlchemist.BrewingModule"
  },
  {
   "crafting_job": "minecolonies:alchemist",
   "key": "alchemist_craft",
   "kind": "BuildingAlchemist.CraftingModule"
  },
  {
   "job": "minecolonies:alchemist",
   "key": "alchemist_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Dexterity",
   "rain": false,
   "secondary": "Mana"
  },
  {
   "job": "minecolonies:archertraining",
   "key": "archery_work",
   "kind": "WorkAtHomeBuildingModule",
   "limit": {
    "per_level": 1
   },
   "primary": "Agility",
   "rain": false,
   "secondary": "Adaptability"
  },
  {
   "crafting_job": "minecolonies:baker",
   "key": "baker_craft",
   "kind": "BuildingBaker.CraftingModule"
  },
  {
   "crafting_job": "minecolonies:baker",
   "key": "baker_smelt",
   "kind": "BuildingBaker.SmeltingModule"
  },
  {
   "craft_primary": "Dexterity",
   "craft_secondary": "Knowledge",
   "job": "minecolonies:baker",
   "key": "baker_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Knowledge",
   "rain": false,
   "secondary": "Dexterity"
  },
  {
   "key": "barracks_stats_module",
   "kind": "BarracksStatisticsModule"
  },
  {
   "key": "bed",
   "kind": "BedHandlingModule"
  },
  {
   "key": "beekeeper_herding",
   "kind": "BuildingBeekeeper.HerdingModule"
  },
  {
   "key": "beekeeper_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": true,
     "key": "minecolonies:breeding"
    },
    {
     "current": 0,
     "key": "minecolonies:beekeeper",
     "options": [
      "com.minecolonies.core.apiary.setting.honeycomb",
      "com.minecolonies.core.apiary.setting.honey",
      "com.minecolonies.core.apiary.setting.both"
     ]
    }
   ]
  },
  {
   "key": "beekeeper_tool",
   "kind": "ToolModuleView"
  },
  {
   "job": "minecolonies:beekeeper",
   "key": "beekeeper_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Dexterity",
   "rain": false,
   "secondary": "Adaptability"
  },
  {
   "crafting_job": "minecolonies:blacksmith",
   "key": "blacksmith_craft",
   "kind": "BuildingBlacksmith.CraftingModule"
  },
  {
   "craft_primary": "Strength",
   "craft_secondary": "Focus",
   "job": "minecolonies:blacksmith",
   "key": "blacksmith_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Strength",
   "rain": false,
   "secondary": "Focus"
  },
  {
   "key": "builder_craft",
   "kind": "SimpleCraftingModule"
  },
  {
   "key": "builder_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "current": 0,
     "key": "minecolonies:mode",
     "options": [
      "com.minecolonies.core.builder.setting.automatic",
      "com.minecolonies.core.builder.setting.manual"
     ]
    },
    {
     "current": 0,
     "key": "minecolonies:recipemode",
     "options": [
      "com.minecolonies.core.crafting.setting.priority",
      "com.minecolonies.core.crafting.setting.maxstock"
     ]
    },
    {
     "current": 0,
     "key": "minecolonies:buildmode",
     "options": [
      "default",
      "hilbert",
      "inwardcircle",
      "inwardcircleheight1",
      "inwardcircleheight2",
      "inwardcircleheight3",
      "inwardcircleheight4",
      "random"
     ]
    },
    {
     "bool": false,
     "key": "minecolonies:useshears"
    },
    {
     "block": "minecraft:dirt",
     "key": "minecolonies:fillblock"
    }
   ]
  },
  {
   "job": "minecolonies:builder",
   "key": "builder_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Adaptability",
   "rain": false,
   "secondary": "Athletics"
  },
  {
   "key": "buildingresources",
   "kind": "BuildingResourcesModule"
  },
  {
   "guard": true,
   "job": "minecolonies:cavalry",
   "key": "cavalry_stable_work",
   "kind": "StableCavalryBuildingModule",
   "limit": {
    "per_level": 1
   },
   "primary": "Adaptability",
   "rain": true,
   "secondary": "Stamina"
  },
  {
   "crafting_job": "minecolonies:chef",
   "key": "chef_craft",
   "kind": "BuildingKitchen.CraftingModule"
  },
  {
   "crafting_job": "minecolonies:chef",
   "key": "chef_smelt",
   "kind": "BuildingKitchen.SmeltingModule"
  },
  {
   "craft_primary": "Knowledge",
   "craft_secondary": "Creativity",
   "job": "minecolonies:chef",
   "key": "chef_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Creativity",
   "rain": false,
   "secondary": "Knowledge"
  },
  {
   "key": "chickenherder_breeding_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": true,
     "key": "minecolonies:breeding"
    }
   ]
  },
  {
   "key": "chickenherder_herding",
   "kind": "BuildingChickenHerder.HerdingModule"
  },
  {
   "job": "minecolonies:chickenherder",
   "key": "chickenherder_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Adaptability",
   "rain": false,
   "secondary": "Agility"
  },
  {
   "key": "colony_connections",
   "kind": "ColonyConnectionModule"
  },
  {
   "key": "composter_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": false,
     "key": "minecolonies:producedirt"
    },
    {
     "int": 16,
     "key": "minecolonies:warehousemin"
    }
   ]
  },
  {
   "job": "minecolonies:composter",
   "key": "composter_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Stamina",
   "rain": false,
   "secondary": "Athletics"
  },
  {
   "crafting_job": "minecolonies:concretemixer",
   "key": "concretemixer_craft",
   "kind": "BuildingConcreteMixer.CraftingModule"
  },
  {
   "job": "minecolonies:concretemixer",
   "key": "concretemixer_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Stamina",
   "rain": false,
   "secondary": "Dexterity"
  },
  {
   "job": "minecolonies:cook",
   "key": "cook_craft",
   "kind": "NoPrivateCrafterWorkerModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Adaptability",
   "rain": true,
   "secondary": "Knowledge"
  },
  {
   "key": "courier_task_view",
   "kind": "null"
  },
  {
   "job": "minecolonies:deliveryman",
   "key": "courier_work",
   "kind": "DeliverymanAssignmentModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Agility",
   "rain": false,
   "secondary": "Adaptability"
  },
  {
   "key": "cowherder_herding",
   "kind": "BuildingCowboy.HerdingModule"
  },
  {
   "key": "cowherder_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": true,
     "key": "minecolonies:breeding"
    },
    {
     "int": 1,
     "key": "minecolonies:milking_amount"
    },
    {
     "int": 1,
     "key": "minecolonies:stewing_amount"
    },
    {
     "int": 1,
     "key": "minecolonies:milking_days"
    },
    {
     "current": 0,
     "key": "minecolonies:milk_item",
     "options": [
      "item.minecolonies.large_milk_bottle",
      "item.minecraft.milk_bucket"
     ]
    }
   ]
  },
  {
   "job": "minecolonies:cowboy",
   "key": "cowherder_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Athletics",
   "rain": false,
   "secondary": "Stamina"
  },
  {
   "key": "craft_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "current": 0,
     "key": "minecolonies:recipemode",
     "options": [
      "com.minecolonies.core.crafting.setting.priority",
      "com.minecolonies.core.crafting.setting.maxstock"
     ]
    }
   ]
  },
  {
   "key": "craft_task_view",
   "kind": "null"
  },
  {
   "crafting_job": "minecolonies:crusher",
   "key": "crusher_craft",
   "kind": "BuildingCrusher.CraftingModule"
  },
  {
   "key": "crusher_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "current": 0,
     "key": "minecolonies:recipemode",
     "options": [
      "com.minecolonies.core.crafting.setting.priority",
      "com.minecolonies.core.crafting.setting.maxstock"
     ]
    },
    {
     "current": 0,
     "key": "minecolonies:crushermode",
     "options": [
      "custom"
     ]
    },
    {
     "int": 0,
     "key": "minecolonies:dailylimit"
    }
   ]
  },
  {
   "job": "minecolonies:crusher",
   "key": "crusher_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Stamina",
   "rain": false,
   "secondary": "Strength"
  },
  {
   "guard": true,
   "job": "minecolonies:druid",
   "key": "druid_barracks_work",
   "kind": "GuardBuildingModule",
   "limit": {
    "per_level": 1
   },
   "primary": "Mana",
   "rain": true,
   "secondary": "Focus"
  },
  {
   "crafting_job": "minecolonies:dyer",
   "key": "dyer_craft",
   "kind": "BuildingDyer.CraftingModule"
  },
  {
   "crafting_job": "minecolonies:dyer",
   "key": "dyer_smelt",
   "kind": "BuildingDyer.SmeltingModule"
  },
  {
   "craft_primary": "Dexterity",
   "craft_secondary": "Creativity",
   "job": "minecolonies:dyer",
   "key": "dyer_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Creativity",
   "rain": false,
   "secondary": "Dexterity"
  },
  {
   "crafting_job": "minecolonies:enchanter",
   "key": "enchanter_craft",
   "kind": "BuildingEnchanter.CraftingModule"
  },
  {
   "key": "enchanter_stations",
   "kind": "EnchanterStationsModule"
  },
  {
   "job": "minecolonies:enchanter",
   "key": "enchanter_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Mana",
   "rain": false,
   "secondary": "Knowledge"
  },
  {
   "job": "minecolonies:farmer",
   "key": "farmer_craft",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Stamina",
   "rain": false,
   "secondary": "Athletics"
  },
  {
   "key": "farmer_fields",
   "kind": "BuildingFarmer.FarmerFieldsModule"
  },
  {
   "key": "farmer_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": true,
     "key": "minecolonies:fertilize"
    },
    {
     "current": 0,
     "key": "minecolonies:recipemode",
     "options": [
      "com.minecolonies.core.crafting.setting.priority",
      "com.minecolonies.core.crafting.setting.maxstock"
     ]
    }
   ]
  },
  {
   "crafting_job": "minecolonies:farmer",
   "key": "farmer_work",
   "kind": "BuildingFarmer.CraftingModule"
  },
  {
   "job": "minecolonies:fisherman",
   "key": "fisher_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Focus",
   "rain": false,
   "secondary": "Agility"
  },
  {
   "crafting_job": "minecolonies:fletcher",
   "key": "fletcher_craft",
   "kind": "BuildingFletcher.CraftingModule"
  },
  {
   "crafting_job": "minecolonies:fletcher",
   "key": "fletcher_do_craft",
   "kind": "BuildingFletcher.DOCraftingModule"
  },
  {
   "craft_primary": "Creativity",
   "craft_secondary": "Dexterity",
   "job": "minecolonies:fletcher",
   "key": "fletcher_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Dexterity",
   "rain": true,
   "secondary": "Creativity"
  },
  {
   "key": "florist_items",
   "kind": "ItemListModule",
   "list_default": [],
   "list_id": "flowers"
  },
  {
   "job": "minecolonies:florist",
   "key": "florist_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Dexterity",
   "rain": false,
   "secondary": "Agility"
  },
  {
   "crafting_job": "minecolonies:lumberjack",
   "key": "forester_craft",
   "kind": "BuildingLumberjack.CraftingModule"
  },
  {
   "key": "forester_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": true,
     "key": "minecolonies:replant"
    },
    {
     "bool": false,
     "key": "minecolonies:restrict"
    },
    {
     "bool": false,
     "key": "minecolonies:defoliate"
    },
    {
     "current": 0,
     "key": "minecolonies:recipemode",
     "options": [
      "com.minecolonies.core.crafting.setting.priority",
      "com.minecolonies.core.crafting.setting.maxstock"
     ]
    },
    {
     "int": 5,
     "key": "minecolonies:dynamictreeharvestsize"
    },
    {
     "bool": false,
     "key": "minecolonies:useshears"
    }
   ]
  },
  {
   "craft_primary": "Focus",
   "craft_secondary": "Strength",
   "job": "minecolonies:lumberjack",
   "key": "forester_work",
   "kind": "LumberjackAssignmentModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Strength",
   "rain": false,
   "secondary": "Focus"
  },
  {
   "key": "forester_zone",
   "kind": "ToolModuleView"
  },
  {
   "key": "furnace",
   "kind": "FurnaceUserModule"
  },
  {
   "key": "gate_guard_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "current": 0,
     "key": "minecolonies:guardtask",
     "options": [
      "com.minecolonies.core.guard.setting.guard"
     ]
    },
    {
     "bool": true,
     "key": "minecolonies:retreat"
    },
    {
     "bool": true,
     "key": "minecolonies:hiretrainee"
    }
   ]
  },
  {
   "crafting_job": "minecolonies:glassblower",
   "key": "glassblower_craft",
   "kind": "BuildingGlassblower.CraftingModule"
  },
  {
   "crafting_job": "minecolonies:glassblower",
   "key": "glassblower_do_craft",
   "kind": "BuildingGlassblower.DOCraftingModule"
  },
  {
   "crafting_job": "minecolonies:glassblower",
   "key": "glassblower_smelting",
   "kind": "BuildingGlassblower.SmeltingModule"
  },
  {
   "craft_primary": "Focus",
   "craft_secondary": "Creativity",
   "job": "minecolonies:glassblower",
   "key": "glassblower_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Creativity",
   "rain": false,
   "secondary": "Focus"
  },
  {
   "key": "graveyard",
   "kind": "GraveyardManagementModule"
  },
  {
   "job": "minecolonies:undertaker",
   "key": "graveyard_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Strength",
   "rain": false,
   "secondary": "Mana"
  },
  {
   "key": "guard_entity_list",
   "kind": "EntityListModule"
  },
  {
   "key": "guard_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "current": 0,
     "key": "minecolonies:guardtask",
     "options": [
      "com.minecolonies.core.guard.setting.patrol",
      "com.minecolonies.core.guard.setting.guard",
      "com.minecolonies.core.guard.setting.follow",
      "com.minecolonies.core.guard.setting.patrol_mine"
     ]
    },
    {
     "bool": true,
     "key": "minecolonies:retreat"
    },
    {
     "bool": true,
     "key": "minecolonies:hiretrainee"
    },
    {
     "current": 0,
     "key": "minecolonies:patrolmode",
     "options": [
      "com.minecolonies.core.guard.setting.patrol.auto",
      "com.minecolonies.core.guard.setting.patrol.manual"
     ]
    },
    {
     "current": 0,
     "key": "minecolonies:followmode",
     "options": [
      "com.minecolonies.core.guard.setting.follow.tight",
      "com.minecolonies.core.guard.setting.follow.loose"
     ]
    }
   ]
  },
  {
   "job": "minecolonies:healer",
   "key": "healer_work",
   "kind": "HospitalAssignmentModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Mana",
   "rain": true,
   "secondary": "Knowledge"
  },
  {
   "key": "home",
   "kind": "HomeBuildingModule"
  },
  {
   "guard": true,
   "job": "minecolonies:huscarl",
   "key": "huscarl_barracks_work",
   "kind": "GuardBuildingModule",
   "limit": {
    "per_level": 1
   },
   "primary": "Adaptability",
   "rain": true,
   "research": "minecolonies:effects/huscarl",
   "secondary": "Stamina"
  },
  {
   "guard": true,
   "job": "minecolonies:huscarl",
   "key": "huscarl_tower_work",
   "kind": "GuardBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Adaptability",
   "rain": true,
   "research": "minecolonies:effects/huscarl",
   "secondary": "Stamina"
  },
  {
   "key": "itemlist_compostable",
   "kind": "ItemListModule",
   "list_default": [],
   "list_id": "compostables"
  },
  {
   "key": "itemlist_flower",
   "kind": "ItemListModule",
   "list_default": [],
   "list_id": "flowers"
  },
  {
   "key": "itemlist_fuel",
   "kind": "ItemListModule",
   "list_default": [
    "minecraft:coal",
    "minecraft:charcoal"
   ],
   "list_id": "fuel"
  },
  {
   "key": "itemlist_ore",
   "kind": "ItemListModule",
   "list_default": [],
   "list_id": "ores"
  },
  {
   "key": "itemlist_sapling",
   "kind": "ItemListModule",
   "list_default": [],
   "list_id": "saplings"
  },
  {
   "guard": true,
   "job": "minecolonies:knight",
   "key": "knight_barracks_work",
   "kind": "GuardBuildingModule",
   "limit": {
    "per_level": 1
   },
   "primary": "Adaptability",
   "rain": true,
   "secondary": "Stamina"
  },
  {
   "guard": true,
   "job": "minecolonies:knight",
   "key": "knight_gate_work",
   "kind": "GuardBuildingModule",
   "limit": {
    "fixed": 2
   },
   "primary": "Adaptability",
   "rain": true,
   "secondary": "Stamina"
  },
  {
   "guard": true,
   "job": "minecolonies:knight",
   "key": "knight_tower_work",
   "kind": "GuardBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Adaptability",
   "rain": true,
   "secondary": "Stamina"
  },
  {
   "job": "minecolonies:combattraining",
   "key": "knight_training",
   "kind": "WorkAtHomeBuildingModule",
   "limit": {
    "per_level": 1
   },
   "primary": "Adaptability",
   "rain": false,
   "secondary": "Stamina"
  },
  {
   "key": "living",
   "kind": "LivingBuildingModule"
  },
  {
   "guard": true,
   "job": "minecolonies:marksman",
   "key": "marksman_barracks_work",
   "kind": "GuardBuildingModule",
   "limit": {
    "per_level": 1
   },
   "primary": "Agility",
   "rain": true,
   "research": "minecolonies:effects/marksman",
   "secondary": "Adaptability"
  },
  {
   "guard": true,
   "job": "minecolonies:marksman",
   "key": "marksman_tower_work",
   "kind": "GuardBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Agility",
   "rain": true,
   "research": "minecolonies:effects/marksman",
   "secondary": "Adaptability"
  },
  {
   "crafting_job": "minecolonies:mechanic",
   "key": "mechanic_craft",
   "kind": "BuildingMechanic.CraftingModule"
  },
  {
   "crafting_job": "minecolonies:mechanic",
   "key": "mechanic_do_craft",
   "kind": "BuildingMechanic.DOCraftingModule"
  },
  {
   "job": "minecolonies:mechanic",
   "key": "mechanic_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Knowledge",
   "rain": false,
   "secondary": "Agility"
  },
  {
   "key": "medium_quarry",
   "kind": "QuarryModule",
   "station": true
  },
  {
   "key": "min_stock",
   "kind": "MinimumStockModule"
  },
  {
   "key": "min_stock_postbox",
   "kind": "MinimumStockModule"
  },
  {
   "key": "miner_craft",
   "kind": "SimpleCraftingModule"
  },
  {
   "key": "miner_guard_assign",
   "kind": "null"
  },
  {
   "key": "miner_levels",
   "kind": "MinerLevelManagementModule"
  },
  {
   "key": "miner_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "current": 0,
     "key": "minecolonies:recipemode",
     "options": [
      "com.minecolonies.core.crafting.setting.priority",
      "com.minecolonies.core.crafting.setting.maxstock"
     ]
    },
    {
     "block": "minecraft:cobblestone",
     "key": "minecolonies:fillblock"
    },
    {
     "int": -100,
     "key": "minecolonies:maxdepth"
    },
    {
     "bool": false,
     "key": "minecolonies:useshears"
    }
   ]
  },
  {
   "job": "minecolonies:miner",
   "key": "miner_work",
   "kind": "MinerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Strength",
   "rain": false,
   "secondary": "Stamina"
  },
  {
   "key": "netherminer_menu",
   "kind": "RestaurantMenuModule"
  },
  {
   "crafting_job": "minecolonies:netherworker",
   "key": "netherworker_craft",
   "kind": "BuildingNetherWorker.CraftingModule"
  },
  {
   "key": "netherworker_expedition",
   "kind": "ExpeditionLogModule"
  },
  {
   "key": "netherworker_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "current": 0,
     "key": "minecolonies:recipemode",
     "options": [
      "com.minecolonies.core.crafting.setting.priority",
      "com.minecolonies.core.crafting.setting.maxstock"
     ]
    },
    {
     "bool": true,
     "key": "minecolonies:closeportal"
    }
   ]
  },
  {
   "job": "minecolonies:netherworker",
   "key": "netherworker_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Adaptability",
   "rain": false,
   "secondary": "Strength"
  },
  {
   "crafting_job": "minecolonies:planter",
   "key": "plantation_craft",
   "kind": "BuildingPlantation.CraftingModule"
  },
  {
   "key": "plantation_fields",
   "kind": "BuildingPlantation.PlantationFieldsModule"
  },
  {
   "key": "plantation_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "current": 0,
     "key": "minecolonies:recipemode",
     "options": [
      "com.minecolonies.core.crafting.setting.priority",
      "com.minecolonies.core.crafting.setting.maxstock"
     ]
    }
   ]
  },
  {
   "job": "minecolonies:planter",
   "key": "plantation_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Agility",
   "rain": false,
   "secondary": "Dexterity"
  },
  {
   "job": "minecolonies:pupil",
   "key": "pupil_work",
   "kind": "ChildrenBuildingModule",
   "limit": {
    "per_level": 2
   },
   "primary": "Knowledge",
   "rain": true,
   "secondary": "Mana"
  },
  {
   "job": "minecolonies:quarrier",
   "key": "quarrier_work",
   "kind": "MinerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Strength",
   "rain": false,
   "secondary": "Stamina"
  },
  {
   "key": "rabbitherder_herding",
   "kind": "AnimalHerdingModule"
  },
  {
   "key": "rabbitherder_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": true,
     "key": "minecolonies:breeding"
    }
   ]
  },
  {
   "job": "minecolonies:rabbitherder",
   "key": "rabbitherder_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Agility",
   "rain": false,
   "secondary": "Athletics"
  },
  {
   "guard": true,
   "job": "minecolonies:ranger",
   "key": "ranger_barracks_work",
   "kind": "GuardBuildingModule",
   "limit": {
    "per_level": 1
   },
   "primary": "Agility",
   "rain": true,
   "secondary": "Adaptability"
  },
  {
   "guard": true,
   "job": "minecolonies:ranger",
   "key": "ranger_gate_work",
   "kind": "GuardBuildingModule",
   "limit": {
    "fixed": 2
   },
   "primary": "Agility",
   "rain": true,
   "secondary": "Adaptability"
  },
  {
   "guard": true,
   "job": "minecolonies:ranger",
   "key": "ranger_tower_work",
   "kind": "GuardBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Agility",
   "rain": true,
   "secondary": "Adaptability"
  },
  {
   "key": "restaurant_menu",
   "kind": "RestaurantMenuModule"
  },
  {
   "crafting_job": "minecolonies:sawmill",
   "key": "sawmill_craft",
   "kind": "BuildingSawmill.CraftingModule"
  },
  {
   "crafting_job": "minecolonies:sawmill",
   "key": "sawmill_do_craft",
   "kind": "BuildingSawmill.DOCraftingModule"
  },
  {
   "job": "minecolonies:sawmill",
   "key": "sawmill_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Knowledge",
   "rain": false,
   "secondary": "Dexterity"
  },
  {
   "key": "sheperd_herding",
   "kind": "BuildingShepherd.HerdingModule"
  },
  {
   "key": "sheperd_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": true,
     "key": "minecolonies:breeding"
    },
    {
     "bool": true,
     "key": "minecolonies:dyeing"
    },
    {
     "bool": true,
     "key": "minecolonies:shearing"
    }
   ]
  },
  {
   "job": "minecolonies:shepherd",
   "key": "sheperd_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Focus",
   "rain": false,
   "secondary": "Strength"
  },
  {
   "crafting_job": "minecolonies:sifter",
   "key": "sifter_craft",
   "kind": "BuildingSifter.CraftingModule"
  },
  {
   "job": "minecolonies:sifter",
   "key": "sifter_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Focus",
   "rain": false,
   "secondary": "Strength"
  },
  {
   "key": "simple_quarry",
   "kind": "QuarryModule",
   "station": true
  },
  {
   "crafting_job": "minecolonies:smelter",
   "key": "smelter_orebreak",
   "kind": "BuildingSmeltery.OreBreakingModule"
  },
  {
   "key": "smelter_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "int": 0,
     "key": "minecolonies:warehousemin"
    }
   ]
  },
  {
   "crafting_job": "minecolonies:smelter",
   "key": "smelter_smelting",
   "kind": "BuildingSmeltery.SmeltingModule"
  },
  {
   "job": "minecolonies:smelter",
   "key": "smelter_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Athletics",
   "rain": false,
   "secondary": "Strength"
  },
  {
   "key": "stable_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": true,
     "key": "minecolonies:breeding"
    },
    {
     "current": 0,
     "key": "minecolonies:guardtask",
     "options": [
      "com.minecolonies.core.guard.setting.patrol",
      "com.minecolonies.core.guard.setting.guard",
      "com.minecolonies.core.guard.setting.follow"
     ]
    },
    {
     "bool": true,
     "key": "minecolonies:retreat"
    },
    {
     "bool": true,
     "key": "minecolonies:hiretrainee"
    },
    {
     "current": 0,
     "key": "minecolonies:patrolmode",
     "options": [
      "com.minecolonies.core.guard.setting.patrol.auto",
      "com.minecolonies.core.guard.setting.patrol.manual"
     ]
    },
    {
     "int": 6,
     "key": "minecolonies:patrolinterval"
    },
    {
     "current": 0,
     "key": "minecolonies:followmode",
     "options": [
      "com.minecolonies.core.guard.setting.follow.tight",
      "com.minecolonies.core.guard.setting.follow.loose"
     ]
    }
   ]
  },
  {
   "key": "stablemaster_herding",
   "kind": "BuildingStable.HerdingModule"
  },
  {
   "job": "minecolonies:stablemaster",
   "key": "stablemaster_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Athletics",
   "rain": false,
   "secondary": "Dexterity"
  },
  {
   "key": "stats_module",
   "kind": "BuildingStatisticsModule"
  },
  {
   "crafting_job": "minecolonies:stonemason",
   "key": "stonemason_craft",
   "kind": "BuildingStonemason.CraftingModule"
  },
  {
   "crafting_job": "minecolonies:stonemason",
   "key": "stonemason_do_craft",
   "kind": "BuildingStonemason.DOCraftingModule"
  },
  {
   "job": "minecolonies:stonemason",
   "key": "stonemason_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Creativity",
   "rain": false,
   "secondary": "Dexterity"
  },
  {
   "crafting_job": "minecolonies:stonesmeltery",
   "key": "stonesmelter_smelting",
   "kind": "BuildingStoneSmeltery.SmeltingModule"
  },
  {
   "craft_primary": "Dexterity",
   "craft_secondary": "Athletics",
   "job": "minecolonies:stonesmeltery",
   "key": "stonesmelter_work",
   "kind": "CraftingWorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Athletics",
   "rain": false,
   "secondary": "Dexterity"
  },
  {
   "job": "minecolonies:student",
   "key": "student_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "per_level": 2
   },
   "primary": "Intelligence",
   "rain": true,
   "secondary": "Intelligence"
  },
  {
   "key": "swineherder_herding",
   "kind": "AnimalHerdingModule"
  },
  {
   "key": "swineherder_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": true,
     "key": "minecolonies:breeding"
    }
   ]
  },
  {
   "job": "minecolonies:swineherder",
   "key": "swineherder_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Strength",
   "rain": true,
   "secondary": "Athletics"
  },
  {
   "key": "tavern_living",
   "kind": "TavernLivingBuildingModule"
  },
  {
   "key": "tavern_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": true,
     "key": "minecolonies:playmusic"
    }
   ]
  },
  {
   "key": "tavern_visitor",
   "kind": "TavernBuildingModule"
  },
  {
   "job": "minecolonies:teacher",
   "key": "teacher_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "fixed": 1
   },
   "primary": "Knowledge",
   "rain": true,
   "secondary": "Mana"
  },
  {
   "key": "tool_scepterguard_view",
   "kind": "ToolModuleView"
  },
  {
   "key": "townhall_settings",
   "kind": "SettingsModule",
   "settings": [
    {
     "bool": true,
     "key": "minecolonies:kidspawn"
    },
    {
     "bool": true,
     "key": "minecolonies:enterleave"
    },
    {
     "bool": true,
     "key": "minecolonies:autohousing"
    },
    {
     "bool": true,
     "key": "minecolonies:autohiring"
    },
    {
     "bool": true,
     "key": "minecolonies:tape"
    }
   ]
  },
  {
   "key": "university_research",
   "kind": "null"
  },
  {
   "job": "minecolonies:researcher",
   "key": "university_work",
   "kind": "WorkerBuildingModule",
   "limit": {
    "per_level": 1
   },
   "primary": "Knowledge",
   "rain": true,
   "secondary": "Mana"
  },
  {
   "key": "warehouse_couriers",
   "kind": "CourierAssignmentModule"
  },
  {
   "key": "warehouse_options",
   "kind": "WarehouseModule"
  },
  {
   "key": "warehouse_request_queue",
   "kind": "WarehouseRequestQueueModule"
  },
  {
   "key": "workorderlist",
   "kind": "null"
  }
 ]
}
"##;

# Fabric port trial: Kapibara Mod

Both candidates have an MIT `LICENSE` at the inspected revision and declare MIT in `fabric.mod.json`.

| Fabric mod | Java files | Scope |
|---|---:|---|
| [Cotton, 1.21.1](https://github.com/daemon-tech/Cotton/blob/d6cd17764e92e2a4a456bac526a8e6325b7ee32d/LICENSE) | 5 main + 1 game test | Crop, seeds, grass loot, creative group; no mixins. |
| [Kapibara Mod, 1.21](https://github.com/Mechalinaa/Kapibara-Mod-1.21/blob/9dc602f5774fe4a2dc9f6d38377bacd4659f320f/LICENSE) | 9 | Wood family, food with effects, tags, item groups; one empty `ExampleMixin`. |

Chosen: Kapibara Mod. It exercises item and block registration, food components and
creative inventory callbacks without relying on a crop simulation. [Source](https://github.com/Mechalinaa/Kapibara-Mod-1.21/tree/9dc602f5774fe4a2dc9f6d38377bacd4659f320f/src/main/java/net/mechalina/kapibaramod)
and [port](../examples/ports/kapibaramod). The upstream MIT notice is in `LICENSE`;
`NOTICE.md` identifies the revision and changes.

## Direct mappings

* `KapibaraMod.onInitialize()` becomes `Hooks::register`, `blocks` and `items`. The mod keeps its
  `kapibaramod` namespace, six block IDs and block items, orange fruit and both custom group IDs.
* `ModBlocks.registerBlockItem` and `registerBlock`: `new BlockItem(block, new Item.Settings())`
  maps to `Block::new(name, template).with_item(true)`. Four `PillarBlock` declarations, planks
  and `LeavesBlock` use the matching oak templates. Upstream declares stripped variants without
  registering an axe transform; this port likewise adds no stripping rule.
* `ItemGroupEvents.modifyEntriesEvent(ItemGroups.BUILDING_BLOCKS).register(...)` maps to
  `ItemGroupEvents::modify_entries_event("minecraft:building_blocks").register(...)`. The same
  mapping appends to `minecraft:natural_blocks` and `minecraft:food_and_drinks`. Entry order
  matches `ModBlocks` and `ModItems`, including the different order in the custom wood group.
* `ModFoodComponents.ORANGE_FRUIT` keeps nutrition 4, always edible, and four guaranteed effects:
  regeneration (400 ticks, amplifier 1), resistance and fire resistance (6000, 0), absorption (2400, 3).
  `KapibaraModClient`, the data generator and the `MinecraftServer.loadWorld` injection were empty.
  The commented-out sapling isn't registered in the original.

## Adaptations and API ownership

| Java call | What the port does | Owner |
|---|---|---|
| `new FoodComponent.Builder().nutrition(4).saturationModifier(1.2F).alwaysEdible().build()` | Fixed during this trial: `Properties::food_with_modifier(4, 1.2, true)` converts to 9.6 absolute saturation. `food` still takes absolute units. Covered in `pure-tests/item_properties.rs`. | Library |
| `FoodComponent.Builder.statusEffect(new StatusEffectInstance(StatusEffects.REGENERATION, 400, 1), 1.0F)` | Constructs `minecraft:consumable` → `on_consume_effects` → `minecraft:apply_effects` with `items::set_component`. A typed builder should handle effect lists and probabilities without raw NBT or replacing unrelated settings. | Library |
| `Registry.register(Registries.ITEM, Identifier.of(KapibaraMod.MOD_ID, name), item)` and `Registry.register(Registries.BLOCK, Identifier.of(KapibaraMod.MOD_ID, name), block)` | SDK `ItemsEvent` and `BlocksEvent` collect owned declarations. A shared declaration helper could hide the two batches. | Library |
| `AbstractBlock.Settings.copy(Blocks.OAK_LOG)` | `Block::new` selects the oak log template. The SDK admits a declaration later; returning a live Java-style registered block immediately would need registry access in the registration phase. The port only needs IDs. | Fork for synchronous live objects |
| `Registry.register(Registries.ITEM_GROUP, Identifier.of(KapibaraMod.MOD_ID, "orange_items"), FabricItemGroup.builder().icon(...).displayName(...).entries(...).build())` | Static definitions in `data/kapibaramod/horizon/creative_tab/` preserve titles, icons and lists. A build-time group writer could emit them. | Library |
| `FabricItemGroup.builder().icon(() -> new ItemStack(ModItems.ORANGE_FRUIT))` | A constant icon works here. A genuinely dynamic supplier needs an SDK callback when drawing the tab button. | Fork |
| `entries.add(ModItems.ORANGE_FRUIT)` | The callback collects `ItemKey`s and filters absent `ItemStack::new(key, 1)` results. A typed append helper could hide this conversion. | Library |

### Assets and data

The crate includes only `assets/kapibaramod` and `data/kapibaramod`. Vanilla parent models
are references. The port adds seven 26.3 item model definitions and updates both recipes to
string ingredients. Upstream `ModTags.Blocks.createTag("orangewood_logs")` only creates a block
key; the original plank recipe references an item tag in `minecraft`. The port supplies its
own `#kapibaramod:orangewood_logs` item tag for the four variants. The other unused tag keys
create no data. Vanilla namespace tag additions are excluded, so tool and fuel tag membership
should not be assumed. A tag/recipe migration helper belongs in the **library**.

## Verification

`build.yml` packages `kapibaramod-hmod`, enables it with `horizon_core_api` and `hca_consumer`,
and checks for excluded mods. Build success only checks compilation and packaging. To check
runtime parity, install the library and port together, inspect the two translated tabs and
three vanilla tabs, place logs on each axis, check leaves and loot, craft four planks from
each log variant and three wood from four logs, then eat an orange at full hunger and check
all four effects. These in-game checks have not been run.

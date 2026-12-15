# Порт мода «Боря» (mcfriend)

Оригинал: mcfriend 1.0.0 (Fabric), автор DoNila. Источник: декомпиляция jar; читаемые имена сверяются с исходниками 1.5.31. Разрешение автора: «не монетизировать». Пин движка: `83fb8bb8165b996689d031a7b962da7b6cabf180`.

## Категории API

Статус — соответствие используемой семантике, а не успешность сборки; `stub` не считается реализацией. Строки указаны по ключу в `docs/api-index.md` (номера строк могут измениться).

| Java API / строка индекса | Модуль | Статус | Ограничения |
|---|---|---|---|
| `fabric::ServerTickEvents::*` | `mod/src/fabric/lifecycle.rs` | partial | ServerHost вместо MinecraftServer. |
| ServerPlayConnectionEvents | `mod/src/fabric/networking.rs` | partial | Отдельной строки индекса нет; SDK login/logout, проверить аргументы и фазы. |
| `fabric::PayloadTypeRegistry / register_global_receiver`; `ServerPlayNetworking::send` | `mod/src/fabric/networking.rs` | partial | Направления и обработчики обязательны; типизированные SDK-токены, ограничение кадров. |
| `forge::SavedData / fabric::PersistentState` | `mod/src/saved.rs` | partial | Привязка к текущему уровню, set_dirty записывает снимок. |
| UseBlockCallback | `mod/src/interaction.rs` | partial | Отдельной строки в индексе нет; callback есть, PASS может перейти к использованию предмета. |
| `fabric::PlayerBlockBreakEvents::BEFORE` / `::{AFTER,CANCELED}` | `mod/src/interaction.rs` | partial / stub | BEFORE только серверный; AFTER/CANCELED регистрируются, но не вызываются. |
| `fabric::CommandRegistrationCallback / forge::RegisterCommandsEvent` | `mod/src/commands.rs` | partial | Плоские usage, нет полной модели Brigadier; границы integer проверяются при исполнении. |
| `entity_data::SynchedEntityData / entity_nbt::AdditionalSaveData` | `mod/src/entity_data.rs`, `mod/src/entity_nbt.rs` | partial | Attachments, class-local IDs, серверная запись; не полная объектная модель Java. |
| `mob_ai::{PathfinderMob,Navigation,MoveControl,LookControl,JumpControl}`; `mob_ai::{Goal,GoalRegistrar,VanillaGoals}` | `mod/src/mob_ai.rs`, `mod/src/pure/goal.rs` | partial | Желания контроллеров могут перезаписываться AI; GoalContext со снимками; Brain/Sensor/MemoryModuleType в индексе отсутствуют. |
| `fabric::SoundEvent / forge::SoundEvent`; `registry::Registries / fabric::Registry` | `mod/src/sound.rs`, `mod/src/registry.rs` | partial | Дескриптор и ключ не регистрируют Java SoundEvent; нужны клиентские ресурсы. |
| `screens::Screen / screens::ButtonBuilder / screens::EditBox`; `fabric::HandledScreens::register` | `mod/src/screens.rs`, `mod/src/menu_screens.rs`, `mod/src/menu.rs` | partial | SDK shell и slot layouts, не фабрика Java Screen; фокус и маршрутизация вручную. |
| `fabric::EntityRendererRegistry / EntityModelLayerRegistry / LivingEntityFeatureRendererRegistrationCallback` | `mod/src/client.rs` | partial | Только поддерживаемые SDK семейства сущностей; нет Java renderer/provider context. |

## Инвентаризация

Каждая строка соответствует одному Java-файлу декомпиляции 1.0.0; внутренние классы отдельно не считаются. Оценка предварительная: `full` означает перенос без недостающего игрового API, `partial` — имеются опорные части, `none` — прямого соответствия нет. Зависимости конкретных классов требуют проверки при реализации.

### корень

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `McFriend` | Точка входа мода, регистрация сущностей, предметов, звуков, payload'ов, тиков, команд, миксинов | Fabric ModInitializer, ServerTickEvents, PayloadTypeRegistry, ServerPlayNetworking, ServerPlayConnectionEvents, UseBlockCallback, PlayerBlockBreakEvents, AttackBlockCallback, FabricDefaultAttributeRegistry | mod/src/fabric/lifecycle.rs; mod/src/fabric/networking.rs; mod/src/interaction.rs; mod/src/entity_types.rs | partial | Живые типы мобов, AFTER break и полная семантика регистрации не покрыты |

### box

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `box/Box` | Чтение сундука/ловушки по позиции: поиск Container, проверка видимости лучом, перенос одного предмета между контейнерами | Container(Level.getBlockEntity), BlockState.getBlock, HitResult/ClipContext, Level.clip, ItemStack.copyWithCount | mod/src/world/player.rs; mod/src/fabric/transfer.rs | partial | нет операции чтения слотов произвольного контейнера по позиции (только Player inventory snapshot); нет HitResult/ClipContext; проверка TrappedChestBlock не описана |

### client

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `client/BedPawRenderer` | рисует лапу Бори на кровати в мире (world-render) | WorldRenderContext (WorldRenderEvents), VertexConsumer/RenderLayer, MatrixStack, BlockState, BedBlock, Vec3d | см. API index: fabric::WorldRenderEvents::LAST; render_primitives::{MultiBufferSource,VertexConsumer,RenderType} | partial | только untextured line pairs с uniform-цветом; произвольные UV/normals отвергаются |
| `client/BoryaBagScreen` | экран сумки-мешка Бори | HandledScreen, DrawContext, TextRenderer, PlayerInventory, ScreenHandler, Identifier | см. API index: screens::Screen; gui::GuiGraphics; forge::MenuScreens / fabric::HandledScreens | partial | Java Screen factory и per-screen события (ScreenEvents глобальные, init максимум раз в кадр) |
| `client/BoryaModel` | модель Бори (бипед на базе PlayerEntityModel) | EntityModel, BipedEntityModel/PlayerEntityModel, ModelPart, EntityPose, Hand, ItemStack, ItemTags | см. API index: fabric::EntityRendererRegistry / EntityModelLayerRegistry / LivingEntityFeatureRendererRegistrationCallback | partial | слои пересобираются на каждый reload; Java-класс модели не exposed (только registration слоёв) |
| `client/BoryaRenderer` | рендерер Бори ( EntityRenderer + слои) | EntityRenderer, EntityRendererFactory, FeatureRenderer/ArmorFeatureRenderer, BipedEntityModel, MatrixStack, VertexConsumerProvider | см. API index: fabric::EntityRendererRegistry / ... ; forge::EntityRenderersEvent::RegisterRenderers | partial | фабрика без Java provider context; покрыты не все семейства сущностей; нет overlay |
| `client/BoxRenderer` | рамки выделения области из отладочных пакетов | WorldRenderContext, DebugRenderer, Tessellator/BufferBuilder/BuiltBuffer, VertexFormat, MatrixStack, Box/BlockPos | см. API index: render_primitives::{MultiBufferSource,VertexConsumer,RenderType}; fabric::WorldRenderEvents::LAST | partial | произвольная подача вершин с атрибутами (UV/normal/light) недоступна; текст DebugRenderer вне api-index |
| `client/BubbleHud` | пузырь реплик Бори у игрока (HUD поверх инвентаря) | HudRenderCallback, DrawContext, TextRenderer/OrderedText, Text, Entity/LivingEntity/PlayerEntity | см. API index: fabric::HudRenderCallback / forge::RenderGuiLayerEvent; gui::GuiGraphics | partial | draw_string только plain strings; замер текста и per-screen фильтрации ограничены |
| `client/Bubbles` | пузыри реплик над головами существ в мире | EntityRenderDispatcher, VertexConsumerProvider, MatrixStack, TextRenderer/OrderedText, Entity, Text | см. API index: gui::GuiGraphics; render_primitives | partial | нет доступа к Java рендереу объектов; стилизованный текст отдельными методами |
| `client/ChiselRenderer` | подсказка про разлом блока в мире | WorldRenderContext, DebugRenderer, BlockHitResult/HitResult, BlockState, BlockPos, Direction | см. API index: render_primitives; fabric::WorldRenderEvents::LAST | partial | DebugRenderer.submitText вне api-index; ограничения untextured геометрии |
| `client/EyesDebugRenderer` | отладная отрисовка конуса взгляда и целей глаз | WorldRenderContext, RenderLayer, VertexConsumer, DebugRenderer, MatrixStack, Box/Vec3d | см. API index: render_primitives; fabric::WorldRenderEvents::LAST | partial | только untextured line pairs uniform-цветом; градиенты/нормали отвергаются |
| `client/FaceLayer` | слой лица: глаза, зрачки, блики, вены, лазеры | FeatureRenderer, FeatureRendererContext, RenderLayer, VertexConsumer, OverlayTexture, BipedEntityModel, MatrixStack, Identifier, MathHelper, Vec3d | см. API index: fabric::EntityRendererRegistry / ... / LivingEntityFeatureRendererRegistrationCallback; render_primitives | partial | layers rebuild на reload; нет Java renderer объекта; кастомные quad с UV вне render_primitives |
| `client/FrameMeter` | меряет долгие кадры и пишет в лог | WorldRenderContext (WorldRenderEvents) | см. API index: fabric::WorldRenderEvents::LAST | partial | особых пробелов нет |
| `client/FriendRenderer` | рендерер существа-друга (вайд-стив) | BipedEntityRenderer, EntityRendererFactory, PlayerEntityModel, EntityModelLayers, Identifier | см. API index: fabric::EntityRendererRegistry / ... | partial | тот же лимит supported entity families |
| `client/Heads` | вычисляет позицию головы существа в мире | AnimalModel/ModelWithHead/ModelPart (через инвокер-миксин ModelHeads), EntityRenderer/LivingEntityRenderer, MatrixStack, joml Vector3f | см. API index: нет строки (миксин); fabric::EntityRendererRegistry для контекста | none | нет общего Mixin-эквивалента (api-gaps @Mixin); доступ к частям модели через @Invoker |
| `client/MarkScreen` | окно ввода порядкового номера отметки | Screen, ButtonWidget, EditBoxWidget, DrawContext, KeyBinding, Text, TextRenderer/OrderedText | см. API index: screens::Screen / ButtonBuilder / EditBox; gui::GuiGraphics | partial | init/remove глобальные и не чаще кадра; нет Java Widgets focus/narration |
| `client/McFriendClient` | инициализация клиента: клавиши, рендереры, HUD, тик, сеть | ClientModInitializer, ClientTickEvents, KeyBindingHelper, ClientPlayConnectionEvents, ClientPlayNetworking, EntityRendererRegistry, HudRenderCallback, WorldRenderEvents, FabricLoader, MinecraftClient, KeyBinding | см. API index: fabric::ClientModInitializer / FMLClientSetupEvent; fabric::ClientTickEvents::*; fabric::KeyBindingHelper; fabric::HudRenderCallback; fabric::EntityRendererRegistry; mod/src/loader.rs | partial | FabricLoader::is_development_environment = stub (всегда false); join/logout без Java handler/sender |
| `client/PathDebugRenderer` | отладочные пути Бори линиями в мире | WorldRenderContext, RenderLayer, VertexConsumer, DebugRenderer, MatrixStack, BlockPos/Vec3d | см. API index: render_primitives; fabric::WorldRenderEvents::LAST | partial | ограничения линий; DebugRenderer вне api-index |
| `client/PeeperRenderer` | рендерер Лупыглазыча + FaceLayer | BipedEntityRenderer, EntityRendererFactory, BipedEntityModel, Identifier, FeatureRenderer | см. API index: fabric::EntityRendererRegistry / ... | partial | лимит семейств, нет overlay/Java provider |
| `client/PlacedRenderer` | отображение поставленного игроком (зоны дома) | WorldRenderContext, Tessellator/BufferBuilder/BuiltBuffer, VertexFormat, GlStateManager, ClientPlayNetworking, CustomPayload | см. API index: render_primitives; fabric::WorldRenderEvents::LAST; fabric::ClientPlayNetworking | partial | произвольные буферы; typed direction tokens для сети |
| `client/RouteDebugRenderer` | отладочная отрисовка маршрутов и плиток | WorldRenderContext, Tessellator/BufferBuilder, RenderLayer, DebugRenderer, VertexFormat, MatrixStack, BlockPos/Vec3d/Box | см. API index: render_primitives; fabric::WorldRenderEvents::LAST | partial | то же |
| `client/Tracer` | трассировка движения игрока (числа) | MinecraftClient, ClientPlayerEntity, Vec3d | см. API index: нет (чистая математика) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `client/WalkerRenderer` | рендерер Ходока (бипед-игрок) | BipedEntityRenderer, EntityRendererFactory, PlayerEntityModel, EntityModelLayers, MatrixStack, MathHelper/RotationAxis | см. API index: fabric::EntityRendererRegistry / ... | partial | лимит supported families; renderer factory без Java provider context |
| `client/WalkerWatch` | слежение за ближайшим Ходоком у прицела | MinecraftClient, Entity, Vec3d | см. API index: нет (данные клиента) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |

### client/mixin

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `client/mixin/ExampleClientMixin` | шаблонный миксин в MinecraftClient | @Mixin MinecraftClient, @Inject CallbackInfo | см. API index: нет (api-gaps: @Mixin) | none | нет общего Mixin-эквивалента; форк-хук на нужную фазу |
| `client/mixin/GuiTexts` | аксессор к полям InGameHud | @Accessor InGameHud, ItemStack | см. API index: нет (api-gaps: @Mixin) | none | то же |
| `client/mixin/ModelHeads` | инвокер метода AnimalModel | @Invoker AnimalModel, ModelPart | см. API index: нет (api-gaps: @Mixin) | none | то же |
| `client/mixin/ParticleLightFromWindow` | свет частиц из окна Бори | @Mixin Particle, @Shadow поля/ClientWorld, @Inject CallbackInfoReturnable | см. API index: нет (api-gaps: @Mixin) | none | то же |

### client/okno

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `client/okno/КамераБори` | окно «камера Бори»: свой рендер мира, туман, осадки | ShaderProgram, VertexBuffer, Framebuffer, Tessellator/BufferBuilder/BuiltBuffer, RenderLayer, BlockRenderManager/BlockEntityRenderDispatcher, EntityRenderDispatcher, Camera, LightmapTextureManager, MatrixStack+joml, GL11 | см. API index: render_primitives (api-gaps); fabric::WorldRenderEvents::LAST | none | произвольные шейдеры/конвейер (RenderType.create/RegisterShadersEvent) и vertex submission вне api-index; DrawPoseStack относительно неизвестной SDK-позы |
| `client/okno/МирКопия` | клиентская копия мира для окна (BlockRenderView) | BlockRenderView, ChunkSection/ChunkNibbleArray, BlockState, LightType, Biome/ColorResolver, Registry, PacketByteBuf | см. API index: нет строки | none | нет обвязки реализации клиентского BlockRenderView/доступа к PalettedContainer и свету чанков |
| `client/okno/ОкноБориScreen` | экран окна Бори (состояние, фигура, кукла) | Screen, ScreenHandlerProvider, HandledScreen, InventoryScreen, DrawContext, Framebuffer, Tessellator, MatrixStack, SoundInstance, ItemStack | см. API index: screens::Screen; screens::AbstractSliderButton (n/a); gui::GuiGraphics; menu_screens | partial | Java Screen factory; Framebuffer/vertex вне api-index; remove observe at most once per frame |
| `client/okno/ОкноБориКлиент` | регистрация окна на клиенте: клавиша, тик, пакеты, шейдер | ClientTickEvents, KeyBindingHelper, ClientPlayNetworking, CoreShaderRegistrationCallback, HandledScreens, VertexFormats, GLFW | см. API index: fabric::ClientTickEvents; fabric::KeyBindingHelper; fabric::ClientPlayNetworking; fabric::HandledScreens::register | partial | CoreShaderRegistrationCallback вне api-index (api-gaps RegisterShadersEvent/CoreShaders); is_down без owner registrar |
| `client/okno/СуществаВОкне` | создаёт клиентских «кукол» существ для окна | EntityType.create (client), DataTracker, OtherClientPlayerEntity, EquipmentSlot, Hand, FallingBlockEntity/ExperienceOrb/AbstractDecorationEntity (через mixin-аксессоры) | см. API index: entity_data::SynchedEntityData (частично) | none | нет API клиентского создания/обновления display-сущностей; зависимости от миксинов Бори (FallingBlockAccess и др.) |

### client/skills

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `client/skills/BoryaFace` | рисует морду/ошейник Бори пикселями (для меню) | чистая математика + Arrays | нет | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `client/skills/BranchScreen` | экран одной ветки навыков | Screen, DrawContext, TooltipBackgroundRenderer, PositionedSoundInstance/SoundInstance, ItemStack, RegistryEntry, Window, RotationAxis, SoundEvent | см. API index: screens::Screen; gui::GuiGraphics; client_fx::SoundManager / SimpleSoundInstance | partial | нет Java Screen factory;Widgets callbacks только через routing |
| `client/skills/Branches` | описание ветки навыков (узлы, ступени) | Item, ItemConvertible, ItemStack, Identifier | нет (данные) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `client/skills/FightScreen` | экран ветки «Бой» с анимацией замков | Screen, DrawContext, GameRenderer/Tessellator/BufferBuilder/BuiltBuffer/VertexFormat, ShaderProgram (class_5944 через GameRenderer), Framebuffer/SimpleFramebuffer, SoundInstance, MatrixStack, joml | см. API index: screens::Screen; gui::GuiGraphics; client_fx; render_primitives | partial | нет Java шейдерных стадий (RenderType.create/RegisterShadersEvent — api-gaps); Framebuffer вне api-index; произвольные буферы недоступны |
| `client/skills/MineScreen` | экран ветки «Шахта» (кирки, фонари) | Screen, DrawContext, Tessellator/BufferBuilder, Framebuffer/SimpleFramebuffer, GameRenderer, SoundInstance, MatrixStack, joml | см. API index: screens::Screen; gui::GuiGraphics; client_fx; render_primitives | partial | то же: шейдеры/framebuffer/vertex pipeline вне api-index |
| `client/skills/SkillArt` | готовит текстуры/картинки значков и блеск | NativeImage, TextureManager (registerTexture/close), BufferBuilder, GameRenderer, Resource, GL30 | см. API index: нет строки | none | нет обвязки клиентских текстур/NativeImage и GL30 в api-index; произвольная геометрия — api-gaps render_primitives |
| `client/skills/SkillBranches` | данные всех веток и ступеней навыков | чистая логика + SkillTiers | нет | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `client/skills/SkillClip` | анимационные клипы из JSON ресурсов | ResourceManager/Resource чтение через ResourceManager (reload) | см. API index: Reload: AddReloadListenerEvent (api-gaps: SDK client reload hook exists) | partial | адаптер клиентского reload-listener в Core API не написан; provider behavior не верифицирован |
| `client/skills/SkillGaze` | анимация взгляда/головы в меню навыков | чистая математика + Eyes (мод) | нет | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `client/skills/SkillHover` | состояние наведения на узел навыка + эффекты | SoundEvent/SoundEvents, SkillArt, SkillBranches | см. API index: client_fx::SoundManager / SimpleSoundInstance / Music | partial | Volume scheduling and tick-following — consumer-managed, не Java SoundManager parity |
| `client/skills/SkillOpening` | эффекты открытия меню навыков | SoundEvents, SkillBranches/SkillHover/SkillSounds | см. API index: client_fx::SoundManager / SimpleSoundInstance | partial | то же |
| `client/skills/SkillSounds` | звуки меню навыков (события из мода) | SoundEvent (Registries.SOUND_EVENT), PositionedSoundInstance, SoundInstance, MinecraftClient, Random | см. API index: fabric::SoundEvent / forge::SoundEvent; client_fx::SoundManager / SimpleSoundInstance | partial | нет фазы регистрации sound-event registry (api-gaps Small content); дескриптор не регистрирует Java entry |
| `client/skills/SkillUpgrades` | очередь повышений в меню | чистая логика + SkillHover/SkillArt | нет | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `client/skills/SkillsScreen` | главное меню навыков (кубики, кукла Бори) | Screen, InventoryScreen.drawEntity (class_490), DrawContext, KeyBinding, Framebuffer, Tessellator/BufferBuilder, SoundInstance, MatrixStack, joml, GL11/GL30 | см. API index: screens::Screen; gui::GuiGraphics; render_primitives; client_fx | partial | сырые буферы/шейдеры/framebuffer вне api-index; init раз в кадр; drawEntity вне rows |

### client/wheel

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `client/wheel/WheelScreen` | радиальное меню выбора действия | Screen, DrawContext, RenderLayer/VertexConsumer линии, ClientPlayNetworking, KeyBinding, SoundInstance, CustomPayload, MatrixStack | см. API index: joml | none | partial |

### client

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `client/ВерстакПризрак` | призрак верстака: превью блока в мире | WorldRenderContext, BakedModel, TexturedRenderLayers, WorldRenderer.drawBlock?, VertexConsumer, OverlayTexture, BlockHitResult, BlockPos/Box/Direction | см. API index: render_primitives::{PoseStack,LevelRenderer,ItemRenderer,BlockRenderDispatcher} | partial | SDK draw.block покрывает более узкий контекст; нет полного Java item model context |
| `client/КамераПовтора` | клиентская команда повтора камеры | FabricClientCommandRegistrationCallback, ClientCommandManager, ClientTickEvents, Brigadier LiteralArgumentBuilder, MinecraftClient, Text | см. API index: fabric::CommandRegistrationCallback / forge::RegisterCommandsEvent; fabric::ClientTickEvents::* | partial | flat usages; клиентские команды и bounds validation после парсинга |
| `client/МирЗагруженКлиент` | приём пакета загрузки мира на клиенте | ClientPlayNetworking, CustomPayload, MinecraftClient | см. API index: fabric::PayloadTypeRegistry / register_global_receiver; fabric::ClientPlayNetworking | partial | late registration ошибкой; receiver отдельно от типа до install |
| `client/ПроверкаКлиент` | отладочные проверки клиента (экраны, клавиши) | ClientTickEvents, KeyBindingHelper, ScreenEvents, ScreenKeyboardEvents, FabricLoader, Screen, MinecraftClient, GameRules/GeneratorOptions/LevelInfo | см. API index: fabric::ScreenEvents; fabric::ScreenKeyboardEvents; mod/src/loader.rs | partial | is_development_environment stub; screen-события глобальные observations |

### debug

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `debug/ActionLog` | [прочее] подробный лог действий Бори в файл с метками времени и источником вызова; в релизе: не нужен | Writer/Files, DateTimeFormatter, StackWalker, McFriend.LOGGER, BoryaEntity | mod/src/server.rs; mod/src/fabric/lifecycle.rs | partial | append в файл и timestamp-логгер вне SDK; нет асинхронной записи файлов |
| `debug/BoryaCommand` | [debug-команда] команда /боря с постоянными местами и координатами для тестов; в релизе: не нужен | CommandRegistrationCallback, ArgumentBuilder/LiteralArgumentBuilder, Brigadier, ServerPlayer | mod/src/commands.rs | partial | плоские usages: нет литерала после аргумента, bounds и requirement-предикатов; selectors отдают resolved IDs |
| `debug/BoxReport` | [payload] S2C-пакет отчёта по коробке (есть ли A и B); в релизе: не нужен | CustomPacketPayload, StreamCodec, BlockPos | mod/src/pure/stream_codec.rs; mod/src/fabric/networking.rs | partial | кадр до 4096 байт, discriminator dispatch только main thread |
| `debug/CavePlots` | [прочее] генератор пещерных участков и якорей для тестов; в релизе: не нужен | Block, BlockState, WorldGen и StructurePlacement | mod/src/worldgen.rs | partial | декларативные правила worldgen; StructureTemplate.placeInWorld без процессоров и сущностей |
| `debug/ChiselMode` | [payload] S2C-пакет вкл/выкл режима резца; в релизе: не нужен | CustomPacketPayload, StreamCodec | mod/src/pure/stream_codec.rs; mod/src/fabric/networking.rs | partial | кадр до 4096 байт, нет Java codec parity |
| `debug/ChiselTest` | [прочее] замер времени добычи резцом по игрокам; в релизе: не нужен | ServerPlayNetworking.send, Item, BlockPos, System.currentTimeMillis | mod/src/fabric/networking.rs | partial | отправка требует typed direction tokens; точное время в SDK-тиках не гарантировано |
| `debug/Cut` | [дамп] вертикальные срезы мира в файлы с параметрами пути; в релизе: не нужен | Path.of, Files, NbtCompound, Moves.Body | см. API index: нет в матрице | none | произвольная запись файлов по абсолютному пути вне Core API |
| `debug/HoldKeys` | [payload] S2C-пакет состояния клавиш (вперёд, бег, прыжок); в релизе: не нужен | CustomPacketPayload, StreamCodec | mod/src/pure/stream_codec.rs; mod/src/fabric/networking.rs | partial | typed SDK envelope, нет Java codec parity |
| `debug/HomePlots` | [debug-команда] команда печати и оценки участков дома Бори с координатами; в релизе: не нужен | CommandRegistrationCallback, HomeGuess/Placed/Structures, ServerLevel | mod/src/commands.rs | partial | flat usages без литералов после аргументов; вывод данных игровых классов мода |
| `debug/JumpTest` | [прочее] прогон прыжка тварины с разбегом и замером; в релизе: не нужен | WalkerEntity, ServerPlayNetworking.send, Vec3, Entity.setDeltaMovement | mod/src/fabric/networking.rs; mod/src/entity_types.rs | partial | произвольная скорость и движение неигрока не покрыты; отправка требует direction tokens |
| `debug/Panel` | [оверлей-HTTP] HTTP-панель на localhost: снимки шкал, редактирование, забывание; в релизе: не нужен | com.sun.net.httpserver.HttpServer, FabricLoader, RainTalk | см. API index: нет в матрице | none | HTTP-сервер и веб-оверлей вне SDK; screens/Screen покрывают только mod-screen shell |
| `debug/PathReport` | [payload] S2C-пакет пути: точки, типы шагов, время поиска; в релизе: не нужен | CustomPacketPayload, StreamCodec, Path, List/BlockPos | mod/src/pure/stream_codec.rs; mod/src/fabric/networking.rs | partial | сериализация списков позиций упирается в 4096-байтовый кадр |
| `debug/PlayerTrace` | [дамп] запись пути и действий игрока в файл по его подключении; в релизе: не нужен | ServerTickEvents.END_SERVER_TICK, PlayerBlockBreakEvents.AFTER, UseBlockCallback, ServerPlayConnectionEvents.Join/Disconnect, Files | mod/src/fabric/lifecycle.rs; mod/src/interaction.rs | partial | END tick даёт dyn ServerHost; PlayerBlockBreakEvents.AFTER — stub; запись файлов вне SDK |
| `debug/Replay` | [дамп] повтор сцены: чтение файла повтора, проигрывание и рассылка зрителям; в релизе: не нужен | Path.of, Files, ServerEntityEvents.LOAD, ServerTickEvents, ServerPlayNetworking.send, ServerLifecycleEvents.ServerStopping | mod/src/fabric/lifecycle.rs; mod/src/entity_events.rs; mod/src/fabric/networking.rs | partial | запись файлов вне SDK; ServerEntityEvents.LOAD не гарантирует успешную загрузку; кадр до 4096 байт |
| `debug/RouteReport` | [payload] S2C-пакет маршрута: шаги, каналы, миллисекунды; в релизе: не нужен | CustomPacketPayload, StreamCodec, List/BlockPos | mod/src/pure/stream_codec.rs; mod/src/fabric/networking.rs | partial | кадр до 4096 байт; discriminator dispatch только main thread |
| `debug/SkillsCommand` | [debug-команда] команда правки уровней навыков (инструменты и шахта); в релизе: не нужен | CommandRegistrationCallback, FightProgress/MineProgress | mod/src/commands.rs | partial | flat usages, bounds проверяются только на execution |
| `debug/SkillsPanel` | [оверлей-HTTP] HTTP-панель навыков: страница, данные, установка значений; в релизе: не нужен | HttpServer, HttpExchange, FabricLoader | см. API index: нет в матрице | none | HTTP-сервер вне SDK; нет mod-screen shell для веб-UI |
| `debug/Slice` | [дамп] слоистый дамп блоков вокруг игрока с описаниями; в релизе: не нужен | Level.getBlockState, BlockState, Moves.Body, Player | mod/src/world/mod.rs | partial | block state и property read не описаны; вывод в чат и файл вне SDK |
| `debug/SpeedTest` | [прочее] замер скорости ходьбы тварины по отрезку; в релизе: не нужен | WalkerEntity, ServerPlayNetworking.send, Terrain, Entity.getDeltaMovement | mod/src/fabric/networking.rs | partial | отправка требует typed direction tokens; точная физика неигрока не покрыта |
| `debug/TickMeter` | [прочее] замер длительности поиска пути и бюджета тика; в релизе: не нужен | System.nanoTime, BoryaEntity | см. API index: нет в матрице | none | профилирование и nanoTime вне Core API |
| `debug/TraceMode` | [payload] S2C-пакет вкл/выкл трассировки; в релизе: не нужен | CustomPacketPayload, StreamCodec | mod/src/pure/stream_codec.rs; mod/src/fabric/networking.rs | partial | кадр до 4096 байт |
| `debug/VillagerInBed` | [debug-команда] команда уложить деревню спать рядом с прицелом; в релизе: не нужен | CommandRegistrationCallback, Villager и Bed, ServerLevel | mod/src/commands.rs; mod/src/mob_ai.rs | partial | EntitySleepEvents только для серверных игроков; команда плоская |
| `debug/WeatherPanel` | [оверлей-HTTP] HTTP-панель погоды у Бори с автообновлением; в релизе: не нужен | HttpServer, AtomicReference, ServerTickEvents.END_SERVER_TICK, Weather | mod/src/fabric/lifecycle.rs | partial | HTTP вне SDK; тик даёт dyn ServerHost |
| `debug/ЗаписьСцены` | [дамп] посимвольная запись сцены мира в файл по размеру области; в релизе: не нужен | Files, Writer, Level.getBlockState, BoryaEntity | см. API index: нет в матрице | none | массовая запись файлов и системные пути env вне Core API |
| `debug/ЛогБеты` | [дамп] лог беты: вход игрока, периодические строки по Боре, версия сборки; в релизе: не нужен | ServerLifecycleEvents.SERVER_STARTED, ServerTickEvents, Files, FabricLoader | mod/src/fabric/lifecycle.rs; mod/src/loader.rs | partial | started-тик даёт dyn ServerHost; запись файлов вне SDK; isDevelopmentEnvironment всегда false |
| `debug/Откуда` | [прочее] место вызова в стеке для логов (файл:строка, метод); в релизе: не нужен | StackWalker, Class.getName, ActionLog | см. API index: нет в матрице | none | StackWalker и логгер вне Core API |
| `debug/Отметка` | [дамп] снимок состояния Бори (дом, мешок, здоровье, день) в файл пронумерованной отметкой; в релизе: не нужен | MinecraftServer.getPlayerList, ServerLevel, BoryaEntity, Meter, Files | mod/src/server.rs; mod/src/entity_nbt.rs | partial | tick_count и execute только на следующем тике, pending сбрасывается на stop; запись файлов вне SDK |
| `debug/ОтметкаМир` | [дамп] сохранение кусков мира вокруг игрока при отметке; в релизе: не нужен | Level и ChunkSource, LevelChunk, Path, ServerLevel | mod/src/world/mod.rs | partial | нет произвольного чтения и записи чанков; путь к файлам вне SDK |
| `debug/ПробаПодарка` | [прочее] счётчик вероятностей подарок или мусор для отладки; в релизе: не нужен | ItemStack, Player, NBT-тег | — | partial | ничего, чистый счётчик |
| `debug/Проверка` | [мир-тест] каркас мир-теста: набор пунктов с описанием, постановка сцены, серверные события; в релизе: не нужен | ServerLifecycleEvents, ServerTickEvents, BoryaEntity, ModEntities, Consumer | mod/src/fabric/lifecycle.rs; mod/src/entity_types.rs | partial | тики дают host, не MinecraftServer; game-test API (fabric-api.gametest) вне матрицы; постановка сцены через произвольные координаты и блоки не покрыта |
| `debug/ПроверкаБета` | [мир-тест] сценарии беты 1.4 и 1.9 по рубке, озеру, столбу; в релизе: не нужен | Проверка, BoryaProgress/FightProgress, Placed, Замурован, Wood.Request | mod/src/fabric/lifecycle.rs; mod/src/mob_ai.rs | partial | тест-обвязка вне SDK; семантика goal и AI не покрыта |
| `debug/ПроверкаБета21` | [мир-тест] сценарии беты 2.1: домик, дождь, меч, силы; в релизе: не нужен | Проверка.Пункт/Сцена, BoryaEntity, OpenSkills | mod/src/fabric/lifecycle.rs | partial | тест-обвязка вне SDK; сцены меняют навыки и погоду не через документированные хабы |
| `debug/ПроверкаВторой` | [мир-тест] сценарии 2.0: нора, забор, пещера, дом рядом; в релизе: не нужен | Box, HomeMemory, Блоки, Замурован | mod/src/fabric/lifecycle.rs | partial | тест-обвязка вне SDK; логика домов и нор вне Core API |
| `debug/ПроверкаГолод` | [мир-тест] сценарии голода: портал, площадка, кормление; в релизе: не нужен | Проверка, Поесть, Рыба, Lines, Box | mod/src/fabric/lifecycle.rs | partial | тест-обвязка вне SDK; потребление еды покрыто только через consume_effect |
| `debug/ПроверкаДвенадцатое` | [мир-тест] сценарии мира 1.12: поле, суша, даль, море; в релизе: не нужен | OwnLoading, mind.Settings, BoryaEntity | mod/src/fabric/lifecycle.rs; mod/src/config.rs | partial | тест-обвязка вне SDK; изменение настроек в рантайме требует reload |
| `debug/ПроверкаДеревня` | [мир-тест] сценарий деревни: сундук, игрок, стекло, поиск по мирам; в релизе: не нужен | Проверка, Box, Placed, Structures, Поесть | mod/src/fabric/lifecycle.rs | partial | тест-обвязка вне SDK; поиск структур и сундуков не описан |
| `debug/ПроверкаДерево` | [мир-тест] сценарии рубки: роща, сруб, поле, топор; в релизе: не нужен | Проверка, Wheel, WheelPick, Task.Wood, Axes | mod/src/fabric/lifecycle.rs; mod/src/pure/stream_codec.rs | partial | тест-обвязка вне SDK; wheel-payload ограничен кадром |
| `debug/ПроверкаДомИд` | [мир-тест] сценарии дома, ручья и пещеры с телепортом; в релизе: не нужен | HomeMemory, Placed, Presence, Task.Teleport | mod/src/worldgen.rs; mod/src/fabric/lifecycle.rs | partial | teleport_to — только SDK acceptance, отложено, отмена может вернуть true; тест-обвязка вне SDK |
| `debug/ПроверкаДрака` | [мир-тест] большой набор боёв: кадавр, разбойник, щит, задержка поиска; в релизе: не нужен | Проверка, FightProgress, Lines, ZombieEntity, EntityType | mod/src/fabric/lifecycle.rs; mod/src/entity_types.rs | partial | тест-обвязка вне SDK; спавн произвольной ванильной сущности только через summon, не addFreshEntity |
| `debug/ПроверкаЕда` | [мир-тест] сценарии еды 4–7: малый и большой голод; в релизе: не нужен | Проверка, BoryaEntity | mod/src/fabric/lifecycle.rs | partial | тест-обвязка вне SDK |
| `debug/ПроверкаЖелезо` | [мир-тест] сценарии железа: инструменты всех ступеней, меч и кирка; в релизе: не нужен | ПроверкаДерево.ДОМ, Box, OpenSkills | mod/src/fabric/lifecycle.rs; mod/src/items.rs | partial | тест-обвязка вне SDK; уровни навыков как материалы не покрыты |
| `debug/ПроверкаИнвентарь` | [мир-тест] сценарий инвентаря Бори: стопки, сундук, домик; в релизе: не нужен | Box, HomeMemory, Проверка | mod/src/world/player.rs; mod/src/fabric/lifecycle.rs | partial | тест-обвязка вне SDK; slot snapshot только для игрока |
| `debug/ПроверкаКамень` | [мир-тест] сценарии копки камня: выкопанное поле, ступени; в релизе: не нужен | ПроверкаДерево.ДОМ, КопаетКамень, OpenSkills | mod/src/fabric/lifecycle.rs | partial | тест-обвязка вне SDK |
| `debug/ПроверкаКирки` | [мир-тест] крупный набор сценарии кирки: стена, высоко, лава, вода, глубоко; в релизе: не нужен | Проверка, КиркаХозяйки, Terrain, MineProgress, ПодЗемлёй | mod/src/fabric/lifecycle.rs; mod/src/items.rs | partial | тест-обвязка вне SDK; прочность и урон инструмента — только live equipped slot |
| `debug/ПроверкаЛёжа` | [мир-тест] сценарий обморока: алмазы, доски, кадавр; в релизе: не нужен | Проверка, Level.getChunk, Heightmap, ItemStack | mod/src/world/mod.rs; mod/src/fabric/lifecycle.rs | partial | тест-обвязка вне SDK; чтение яркости не описано |
| `debug/ПроверкаМысли` | [мир-тест] сценарий мыслей вслух: даль 28 блоков, затем подойти; в релизе: не нужен | Проверка, mind.Settings | mod/src/fabric/lifecycle.rs; mod/src/config.rs | partial | тест-обвязка вне SDK; порог слышимости вне SDK |
| `debug/ПроверкаПодарки` | [мир-тест] сценарии подарков: кирка, топор, лопата, мотыга, чары 1.8; в релизе: не нужен | МешокБори, OpenSkills, ItemStack | mod/src/fabric/lifecycle.rs; mod/src/enchantments.rs | partial | тест-обвязка вне SDK; enchantment read без модификаторов других модов |
| `debug/ПроверкаПодарокМусор` | [мир-тест] сценарий подарок или мусор: мак за спиной, три подарка; в релизе: не нужен | Проверка, ItemStack, голодный | mod/src/fabric/lifecycle.rs | partial | тест-обвязка вне SDK |
| `debug/ПроверкаПостройки` | [мир-тест] сценарии построек: шахта, рельсы, тележка, паутина; в релизе: не нужен | Проверка, Terrain, Постройки, Lines | mod/src/fabric/lifecycle.rs; mod/src/worldgen.rs | partial | тест-обвязка вне SDK; structure template без процессоров |
| `debug/ПроверкаРоща` | [мир-тест] сценарии рощи: лес, сруб, колесо; в релизе: не нужен | Проверка, Роща, Wheel, WheelPick | mod/src/fabric/lifecycle.rs; mod/src/pure/stream_codec.rs | partial | тест-обвязка вне SDK |
| `debug/ПроверкаСам` | [мир-тест] крупные сценарии сам в шахту: провал пола, жила, сохранение; в релизе: не нужен | Проверка, СамВШахту, ЗлойВШахте, SavedData, NbtCompound | mod/src/fabric/lifecycle.rs; mod/src/saved.rs | partial | тест-обвязка вне SDK; SavedData — attachment к уровню, а не Java-объект |
| `debug/ПроверкаСписок` | [мир-тест] сценарии проводов: дом по дороге, сломанный дом, кровать; в релизе: не нужен | Проверка, HomeGuess/HomeMemory/Placed, Task.Foe | mod/src/fabric/lifecycle.rs | partial | тест-обвязка вне SDK |
| `debug/ПроверкаСтройка` | [мир-тест] сценарии стройки: домик, яма, лёт; в релизе: не нужен | Проверка, HomeMemory | mod/src/fabric/lifecycle.rs | partial | тест-обвязка вне SDK |
| `debug/ПроверкаХодьба` | [мир-тест] сценарии ходьбы: маленькая и глубокая пещера, шахта; в релизе: не нужен | Проверка, FightProgress, OpenSkills, Foe, Цветок | mod/src/fabric/lifecycle.rs; mod/src/mob_ai.rs | partial | тест-обвязка вне SDK; navigation и look control — SDK handles, не Java |
| `debug/ПроверкаШахта` | [мир-тест] крупные сценарии шахты: вход, туннель, зал; в релизе: не нужен | Проверка, Where, Terrain, ПодЗемлёй | mod/src/fabric/lifecycle.rs; mod/src/world/mod.rs | partial | тест-обвязка вне SDK |

### diary

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `diary/Diary` | журнал событий Бори + сохранение в NBT | NbtCompound/NbtList, ConcurrentHashMap | нет (данные) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `diary/Trifles` | сводка «мелочей» по времени | чистая логика + LinkedHashMap | нет | full | — |
| `diary/When` | «когда» словами: время суток и погода | World.getTime/getBiome, BlockPos, Biome | см. API index: нет (чтение данных) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `diary/Where` | «где» словами: рельеф, вода, постройки | ServerWorld, Heightmap, BiomeTags/StructureTags/FluidTags, RegistryEntry, BlockState, ChunkSectionPos | см. API index: world::Level (ближайшая строка) | none | heightmap/теги/сканы блоков не покрыты; getEntitiesOfClass/hierarchy ограничены (api-gaps World facade) |

### drop

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `drop/Drops` | Сбор лежащих ItemEntity в области: фильтр по предикату, забор в инвентарь, звук подбирания | Level.getEntitiesOfClass, ItemEntity, Entity.discard, Level.playSound(SoundEvents.ITEM_PICKUP) | mod/src/world/mod.rs; mod/src/sound.rs | partial | play_sound не умеет исключать слушателя; getEntitiesOfClass без полного spatial walk; звук мода не регистрируется в реестре |
| `drop/Toss` | Бросок предмета Борей: под ноги, дугой вверх, с задержкой и последующим подбиранием | ItemEntity(setDeltaMovement), Level.addFreshEntity, Vec3, Entity.setThrower, Player.swinging | mod/src/world/mod.rs; mod/src/entity_types.rs | partial | нет операции вставки уже построенной сущности (Level.addFreshEntity); level_spawn_item создаёт только支持 типы; нет хука player pickup (ItemEntity.playerTouch) |

### entity

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `entity/BoryaBag` | Инвентарь Бори: экран с ячейками для кирки, топора, еды, брони, стрел, блоков; открывается по атаке игрока | ScreenHandler, SimpleInventory, FabricDefaultAttributeRegistry, AttackEntityCallback, PlayerInventory | mod/src/menu.rs; mod/src/pure/inventory.rs; mod/src/interaction.rs; mod/src/entity_types.rs | partial | нет ItemPart для custom slot validation; нет client-side screen factory registration (HandledScreens); нет-synched inventory tick |
| `entity/BoryaEntity` | Главная сущность Бори: ИИ, навыки, диалоги, домашняя логика, предметы, движение, задачи | PathfinderMob, Brain, GoalSelector, LivingEntity, FabricDefaultAttributeRegistry, SynchedEntityData, EntityData, EntityAttributeCreationEvent | mod/src/entity_types.rs; mod/src/mob_ai.rs; mod/src/entity_data.rs; mod/src/fabric/mod.rs; mod/src/pure/goal.rs | partial | нет Brain/Sensor/MemoryModuleType API; нет LivingEntityUseItemEvent.Finish hook; атрибуты только по шаблону и через registrar; нет per-instance SynchedEntityData.defineId |
| `entity/FriendEntity` | Базовая дружеская сущность: цели, сбор предметов, добыча, взгляд на игрока | PathfinderMob, Goal, GoalSelector, LivingEntity, EntityData, SynchedEntityData | mod/src/entity_types.rs; mod/src/mob_ai.rs; mod/src/pure/goal.rs; mod/src/entity_data.rs | partial | GoalRegistrar ограничен EntityPart и GoalContext; нет LivingEntityTickEvent; нет EntityInteractSpecific callback |
| `entity/Hop` | Прыжок: контроль состояния прыжка для MoveControl | MoveControl, LivingEntity | mod/src/mob_ai.rs | partial | контроллеры SDK могут быть перезаписаны AI; JumpControl ограничен SDK |
| `entity/MineGoal` | Цель добычи: поиск руды, путь к ней, качание киркой | Goal, BlockState, World, PlayerInventory, ItemStack | mod/src/mob_ai.rs; mod/src/pure/goal.rs; mod/src/world/mod.rs | partial | нет BlockBreaking progress callback; нет Item.mineBlock hook; нет custom mining speed |
| `entity/ModEntities` | Регистрация типов сущностей: Friend, Walker, Borya с атрибутами | FabricDefaultAttributeRegistry, EntityType.Builder, DeferredRegister | mod/src/entity_types.rs; mod/src/fabric/mod.rs; mod/src/pure/deferred_register.rs | partial | нет living mob category; нет spawn egg; нет EntityAttributeCreationEvent hook для live entities |
| `entity/OwnLoading` | Удержание чанков за Бори (ticket + alarm) через ServerLifecycleEvents | ChunkTicketManager, ServerLifecycleEvents, ChunkPos, ForceChunk | mod/src/worldgen.rs; mod/src/fabric/lifecycle.rs | partial | нет ChunkTicketManager API; нет ForceChunk hook; нет custom ticket types |
| `entity/PickUpGoal` | Цель подбора предметов: поиск рядом, подход, подбор | Goal, ItemEntity, World.getEntities | mod/src/mob_ai.rs; mod/src/pure/goal.rs; mod/src/world/mod.rs | partial | нет ItemEntity.onItemPickup hook; нет PlayerEvent.ItemPickupEvent |
| `entity/SearchGoal` | Цель поиска: случайная ходьба, оглядывание, сканирование | Goal, Random, LookControl, MoveControl | mod/src/mob_ai.rs; mod/src/pure/goal.rs | partial | нет LookControl/MoveControl hooks; нет custom wander behavior API |
| `entity/Steering` | Кастомное управление движением: свой ход, боковой стрейф, прыжки | MoveControl, Navigation, LivingEntity | mod/src/mob_ai.rs | partial | нет MoveControl/Navigation hook; нет custom path execution |
| `entity/WalkerEntity` | Сущность Walker: расширенный pathfinding, задачи, маршруты, инвентарь | PathfinderMob, Brain, GoalSelector, LivingEntity, ChunkTicket | mod/src/entity_types.rs; mod/src/mob_ai.rs; mod/src/worldgen.rs | partial | нет Brain API; нет custom GoalRegistrar; нет ChunkTicketManager |
| `entity/ЗлыеВокругБори` | Спавн враждебных мобов рядом с Бори через SpawnNearBorya миксин | MobSpawner, SpawnPlacement, ServerWorldEvents, Random | mod/src/spawning.rs; mod/src/entity_events.rs | partial | нет SpawnPlacement hook; нет custom spawn conditions; нет BiomeModifications.add_spawn parity |
| `entity/МешокБори` | Кастомный инвентарь Бори: слоты для инструментов, оружия, блоков, запасных | SimpleInventory, ItemStack, Item | mod/src/pure/inventory.rs; mod/src/items.rs | none | нет ItemHandler capability; нет InventoryStorage.of для detached inventory |
| `entity/МирЗагружен` | Payload для синхронизации загрузки мира клиентом | PayloadTypeRegistry, PacketByteBuf, CustomPacketPayload | mod/src/fabric/networking.rs | partial | typed SDK payload и ограничение кадра 4096 байт; нет clientbound registry sync |
| `entity/Появление` | Приветствие Бори при заходе игрока, первичная настройка дома | ServerPlayConnectionEvents, PayloadTypeRegistry, ServerPlayNetworking, PersistentState | mod/src/entity_events.rs; mod/src/fabric/networking.rs; mod/src/saved.rs | partial | нет ServerPlayerEvents.COPY_FROM; снимки SavedData вместо живого состояния; нет PlayerEvent.Clone parity |

### face

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `face/Aim` | математика прицеливания зрачков | чистая математика | нет | full | — |
| `face/Blink` | математика интервалов моргания | чистая математика | нет | full | — |
| `face/Clip` | геометрия «окон» глаза и зрачка | чистая математика | нет | full | — |
| `face/EyeWand` | предмет-указка для взгляда | Item, ActionResult, ItemUsageContext, useOnEntity, RegistryKey dimension, Text, Formatting, Vec3d | см. API index: items::{Item,Properties}; world::Player | partial | use_on/use ограничены; нет client prediction |
| `face/Eyes` | большая машина взгляда/мимики Бори | DataTracker/TrackedData, NbtCompound, MobEntity/LivingEntity/AnimalEntity, DamageSource, MathHelper, Vec3d | см. API index: entity_data::SynchedEntityData / entity_nbt::AdditionalSaveData | partial | defineId/onSyncedDataUpdated отсутствуют; saved attachments limited |
| `face/Face` | record лица + сохранение в NBT | NbtCompound, Vec3d | нет (данные) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `face/FacePanel` | HTTP-панель настройки лица | com.sun.net.httpserver.HttpServer, FabricLoader.getConfigDir, Files/Path | mod/src/loader.rs (get_config_dir) | partial | World phase only; relocated config не детектируется |
| `face/Faced` | интерфейс «имеет лицо» | — | нет | full | — |
| `face/Peeper` | существо Лупыглазыч с глазами | PathAwareEntity, EntityType, DefaultAttributeContainer, SwimGoal, DamageSource, DataTracker/TrackedDataHandlerRegistry, NbtCompound | см. API index: entity_types::EntityType::builder; mob_ai::{Goal,...}; fabric::FabricDefaultAttributeRegistry; entity_data | partial | нет Java factory/category; Misc only; атрибуты от vanilla template; defineId недоступен |
| `face/Peepers` | регистрация Лупыглазыча и указки | Registries.register(ENTITY_TYPE/ITEM), EntityType.Builder, FabricDefaultAttributeRegistry, ItemGroupEvents, RegistryKey | см. API index: entity_types::EntityType::builder; fabric::FabricDefaultAttributeRegistry; registry::Registries; fabric::ItemGroupEvents | partial | tabs append-only; creation starts from vanilla template |
| `face/Trick` | библиотека мимик («выходок») из JSON | Gson JsonObject/JsonParser, InputStream, charset | нет (данные) | full | — |

### food

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `food/Food` | Выбор еды из сумки: что съедобно, сколько восстановит, лучший и скромный вариант под свободное место | ItemStack.get(DataComponents.FOOD), FoodProperties.nutrition, Container.size/getItem | mod/src/components.rs; mod/src/world/player.rs | partial | компонент minecraft:food только NBT-backed дескриптор, без типизированного FoodProperties builder; нет Java builder parity (effect) |

### home

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `home/BoryaBed` | Кровать Бори: позиция, голова/ноги, проверка валидности, спавн частиц | BlockPos, Direction, BlockState, ServerLevel | mod/src/entity_types.rs; mod/src/client_fx.rs | partial | нет BedBlock API; нет Forge SleepEvent; нет custom bed logic |
| `home/BoryaBedSync` | Периодическая отправка кроватей игрокам через ServerPlayNetworking | ServerPlayNetworking, ServerTickEvents, MinecraftServer | mod/src/fabric/networking.rs; mod/src/fabric/lifecycle.rs | partial | нет ServerTickEvents END_TICK parity; нет connection-aware packet sending |
| `home/BoryaBeds` | Payload: список кроватей Бори для синхронизации клиенту | PayloadTypeRegistry, PacketByteBuf, CustomPacketPayload | mod/src/fabric/networking.rs | partial | нет PayloadTypeRegistry parity; нет clientbound registry sync |
| `home/HomeEvents` | События дома: обустройство, почти дом, стал домом, трекинг зон | Diary, BoryaEntity, HomeGuess, Zones, BlockPos | mod/src/entity_data.rs; mod/src/saved.rs | partial | снимки SavedData вместо живого состояния; нет EntityData callbacks; нет Diary/advancement hooks |
| `home/HomeGuess` | Оценка зон дома: BFS по клеткам, веса материалов, природность, обжитость | BlockPos, BlockState, Material, Biome, ChunkCache | mod/src/worldgen.rs; mod/src/world/mod.rs | partial | нет BiomeModifications API; нет ChunkCache для simulated reads; нет custom scoring |
| `home/HomeMemory` | Память Бори о доме: дом, ждёт, игрок, ночи, проверка каждые 200 тиков | BoryaEntity, HomeGuess, ServerLevel, ServerPlayerEntity | examples/ports/mcfriend/src/home.rs | partial | Подтверждение и NBT-codec; игровой тик использует ограниченную оценку кандидатов |
| `home/HomeZones` | Payload: зоны дома (полигоны, вероятность, улики, признаки, ступень Бори) | PayloadTypeRegistry, PacketByteBuf, CustomPacketPayload | mod/src/fabric/networking.rs | partial | нет PayloadTypeRegistry parity; нет complex geometry serialization |
| `home/NightSkip` | Пропуск ночи если все Бори спят/идут спать, уведомления игрокам | ServerLevel, ServerPlayerEntity, SleepStatus, Text | mod/src/entity_events.rs | partial | нет EntitySleepEvents.START_SLEEPING; нет CanPlayerSleepEvent; нет SleepStatus API |
| `home/Placed` | PersistentState: отметки поставленных блоков, саженцы, сброс, чанки | PersistentState, ChunkPos, BlockPos, BlockState | mod/src/saved.rs; mod/src/world/mod.rs | partial | снимки SavedData вместо живого состояния; нет ChunkWatcher; нет BlockChangeEvent |
| `home/PlacedAsk` | Payload: запрос отметок установленных блоков в радиусе | PayloadTypeRegistry, PacketByteBuf, CustomPacketPayload | mod/src/fabric/networking.rs | partial | нет PayloadTypeRegistry parity; нет clientbound query-response |
| `home/PlacedMarks` | Payload: массив long позиций установленных блоков | PayloadTypeRegistry, PacketByteBuf, CustomPacketPayload | mod/src/fabric/networking.rs | partial | нет PayloadTypeRegistry parity; нет bulk position serialization |
| `home/Presence` | PersistentState: время пребывания игроков в зонах (полураспад 120к тиков) | PersistentState, ChunkPos, UUID, ServerTickEvents | mod/src/saved.rs; mod/src/fabric/lifecycle.rs | partial | снимки SavedData вместо живого состояния; ServerHost вместо MinecraftServer; нет time-decay hooks |
| `home/Structures` | Маппинг vanilla structure names → русские названия, размещение | StructureTemplateManager, StructurePlacement, Registry | mod/src/worldgen.rs | partial | нет StructureTemplateManager API; нет StructurePlacement hooks; нет custom structures |
| `home/Zones` | Алгоритм зонирования: flood-fill клеток → постройки → зоны → слияние | BlockPos, LongOpenHashSet, Geometry | mod/src/worldgen.rs | none | нет geometry/polygon API; нет spatial indexing |

### item

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `item/Call` | предмет «позвать Ходока» | Item, TypedActionResult, Hand, ItemStack, ServerPlayerEntity, ServerWorld, SoundCategory/SoundEvents, Text | см. API index: items::{Item,Properties}; world::Player | partial | use/use_on через SDK ItemPart; tick только server-player; drop overflow без остатка |
| `item/Chisel` | предмет-зубило: отметить блок | Item, ActionResult, ItemUsageContext, TypedActionResult, Hand | см. API index: items::{Item,Properties} | partial | нет item-scoped mine_block хука (api-gaps); use_on ограничен |
| `item/Exit` | предмет «выход на поверхность» | Item, TypedActionResult, Hand, ServerWorld, BlockPos, Text | см. API index: items::{Item,Properties}; world::Level | partial | то же; setBlock/проверки уровня ограничены |
| `item/Frame` | предмет-рамка: выделить область и срез | Item, ActionResult, ItemUsageContext, TypedActionResult, ServerPlayNetworking/CustomPayload, BlockPos, files/JSON | см. API index: items::{Item,Properties}; fabric::ServerPlayNetworking | partial | use_on; send requires hosts; file IO допустим |
| `item/Gauge` | предмет-мерка для замеров прыжка | Item, ActionResult, ItemUsageContext, TypedActionResult, BlockPos/Vec3i, BlockView, ServerPlayerEntity | см. API index: items::{Item,Properties}; world::ItemStackExt | partial | hurt_and_break только live equipped slot |
| `item/Marker` | предмет-маркер разметки точек | Item, ActionResult, ItemUsageContext, ServerPlayNetworking/CustomPayload, BlockPos, Vec3d | см. API index: items::{Item,Properties}; fabric::ServerPlayNetworking | partial | то же |
| `item/ModItems` | регистрация предметов мода + вкладка | Registries.register(ITEM), Item.Properties, ItemGroup, ItemGroupEvents.modify_entries, RegistryKey/RegistryKeys | см. API index: items::{Item,Properties}; registry::Registries / fabric::Registry; fabric::ItemGroupEvents::modify_entries_event | partial | tabs append-only; generated block items share block id; регистрация через consumer registrar |
| `item/Recorder` | предмет-самописец трассировки | Item, ActionResult, ItemUsageContext, TypedActionResult, ServerPlayNetworking/CustomPayload | см. API index: items::{Item,Properties}; fabric::ServerPlayNetworking | partial | то же |
| `item/Stamp` | предмет-оттиск: ставит сохранённый мир из JSON | Item, ActionResult, ItemUsageContext, BlockArgumentParser, BlockState/Blocks, World.setBlock?, Registries, Path/JSON | см. API index: items::{Item,Properties}; world::Level::set_block | partial | нет client write и произвольных update bits (напр. 8) |
| `item/КиркаХозяйки` | кирка прежней хозяйки: создание и проверка | DataComponentTypes(item_name/custom_data?), LoreComponent, NbtComponent, ItemStack, Items, Formatting, MineProgress (мод) | см. API index: fabric::DataComponentType / forge::DataComponentType | partial | stack access видит explicit patch, не effective default; NBT-backed descriptors only |
| `item/Чары` | чтение уровней зачарований предмета | EnchantmentHelper.getItemEnchantmentLevel, Enchantment/RegistryKey/RegistryHolder, Object2IntMap.Entry | см. API index: enchantments::EnchantmentHelper / ItemStackEnchantmentsExt | partial | read без inherited defaults и геймплейных модификаторов; нет tag membership query |

### meter

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `meter/Meter` | Одна шкала состояния (сытость/отношения/внимание/энергия): значение, границы, уровни, скорость в минуту | чистая Java | — | full | ничего, переносится как есть |
| `meter/Meters` | Набор шкал Бори с сохранением в NBT и отслеживанием смены уровня | NbtCompound, Map, Belts.of | mod/src/entity_nbt.rs; mod/src/entity_data.rs | partial | NBT-codec владеет только своим соединением, нет Java codec parity; сохранение не-Java сущности не описано |
| `meter/Tiredness` | Расход и восстановление энергии: копка, стройка, бег, сон, обморок, отдых | BoryaEntity.meters, Entity.isSleeping/setHealth, ServerLevel.getGameTime | mod/src/entity_types.rs; mod/src/mob_ai.rs | partial | register_tick только серверный после bookkeeping; сон неигрока (EntitySleepEvents — только игроки) не покрыт |

### mind

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `mind/Llm` | HTTP-запрос к локальной LLM (JSON входа и выхода) в однопоточном демон-пуле | HttpURLConnection, Gson JsonObject/JsonArray, CompletableFuture, ExecutorService | см. API index: нет в матрице | none | HTTP-клиент и JSON-модель вне Core API; нет типизированного сетевого клиента и пула потоков |
| `mind/Mind` | Очередь мыслей: не больше одной обработки за раз, сохраняет промпс и ответ в лог | CompletableFuture.whenComplete, AtomicBoolean, ConcurrentLinkedQueue, McFriend.LOGGER | см. API index: нет в матрице | none | нет фонового исполнителя и логгера мода; асинхронная очередь вне SDK |
| `mind/Prompt` | Системный промпт характера Бори и реакция на находку (чистые строки) | String.formatted, чистая Java | — | full | ничего |
| `mind/Settings` | Файл настроек мода в JSON: URL, модель, лимиты и все игровые параметры, чтение при старте | Gson, Files/Path, FabricLoader.getGameDir | mod/src/config.rs; mod/src/loader.rs | partial | getConfigDir и getGameDir только в World-фазе, без обнаружения релокации; ModConfig поддерживает Common/Client/Server, не произвольный JSON; нет фазы STARTUP |
| `mind/Transcript` | Лог диалогов в HTML рядом с игрой: 60 записей, автообновление страницы | Files, Path, FabricLoader.getGameDir, DateTimeFormatter | mod/src/loader.rs; mod/src/server.rs | partial | запись файла в корень инстанса: instance_dir только World-фаза; серверные тики дают только задачу на следующий тик |

### mixin

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `mixin/BiomeForced` | Форсирует осадки в биоме через Weather.навязано (method_48163, method_48162) | Biome.getPrecipitation, Biome.getGenerationSettings, @Inject HEAD cancellable | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/BlockItemPlacing` | Трекинг начала/конца установки блока игроком для Placed логики | BlockItem.useOn, UseOnContext, @Inject HEAD/RETURN | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/ChunkBlockChange` | Ловит смену блока в чанке, уведомляет Placed о смене | Chunk.setBlockState, ServerLevel, @Inject RETURN | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/DespawnNearBorya` | Переопределяет дистанцию деспауна мобов до Бори через ЗлыеВокругБори.ближе | Entity.distanceToSqr, @Redirect INVOKE | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/ExampleMixin` | Пустой пример миксина на MinecraftServer.method_3735 | MinecraftServer, @Inject HEAD | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/FallingBlockAccess` | Accessor к полю блока падающего блока (field_7188) | FallingBlockEntity, @Accessor @Mutable | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/HangingAccess` | Invoker для установки стороны висящей сущности (item frame, painting) | HangingEntity, @Invoker | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/ItemAgeAccess` | Accessor к возрасту ItemEntity (field_7204) для деспауна | ItemEntity, @Accessor | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/LookAtPlayerGoalAccess` | Accessors к полям LookAtPlayerGoal: target class, look distance, probability, only horizontal | LookAtPlayerGoal, @Accessor | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/MobHearsBorya` | Заменяет LookAtPlayerGoal на HearBorya, реагирует на голос Бори | GoalSelector, Brain, HearBorya, Hears, @Inject TAIL | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/MobTargetsBorya` | Добавляет Бори в цели мобов (TargetGoal), проверяет Foe.прячетсяЗа | NearestAttackableTargetGoal, @Inject TAIL, Enemies.Цель | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/MobVoice` | Трекинг времени последнего звука моба для Enemies.Голос | LivingEntity.playSound, LivingEntity.hurt, @Inject HEAD, Enemies.Голос | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/OrbAccess` | Accessor к опыту ExperienceOrb (field_6159) | ExperienceOrb, @Accessor @Mutable | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/ServerLevelToWindow` | Перехватывает отправку частиц и событий уровня для ЧастицыОкну | ServerLevel.sendParticles, ServerLevel.levelEvent, @Inject HEAD | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/SkipNightWithBorya` | Пропуск ночи только если Бори спит (NightSkip.можно) | ServerLevel.canSleep, SleepStatus, @Redirect INVOKE | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/SpawnNearBorya` | Переопределяет дистанцию спавна мобов до Бори через ЗлыеВокругБори.ближе | NaturalSpawner.spawnEntity, @Redirect INVOKE | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/SynchedEntityDataAccess` | Accessor к массиву SynchedEntityData (field_13331) для чтения всех записей | EntityData, @Accessor | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |
| `mixin/TargetGoalSwitch` | Переключение цели моба на ближайшую подходящую через Enemies.ближеДругой | TargetGoal.canContinueToUse, @Inject HEAD cancellable, Enemies.Цель | см. таблицу миксинов ниже | none | См. замену или TODO(Fork) ниже |

### move

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `move/Breaking` | Расчёт скорости ломания блоков инструментами, добыча, эффективность | BlockState, ItemStack, Tool, MiningSpeed, PlayerCapabilities | mod/src/items.rs; mod/src/abilities.rs | partial | нет Item.mineBlock hook; нет Forge BlockEvent.BreakEvent; нет PlayerCapabilities API |
| `move/Campfires` | Опасность от костров: урон, задымление, обход | BlockState, CampfireBlock, BlockPos | mod/src/world/mod.rs; mod/src/mob_ai.rs | none | нет CampfireBlock API; нет custom block hazard hooks |
| `move/Carved` | Кэшированное представление чанков для поиска пути (клонирование + горячие блоки) | ChunkAccess, BlockState, Section | mod/src/worldgen.rs | none | нет ChunkAccess API; нет LevelReader для simulated worlds |
| `move/Danger` | Агрегированная опасность: мобы, погода, высота, лава, костры | Hazard, MobSpawner, Weather, BlockState | mod/src/mob_ai.rs; mod/src/spawning.rs | none | нет MobSpawner query API; нет Weather hooks |
| `move/Escape` | A* поиск пути к безопасной точке с учётом тепла/опасности | Router, Heat, Flood, Hazard, PriorityQueue | mod/src/mob_ai.rs | partial | нет Pathfinder API; нет custom heuristic hooks |
| `move/Flood` | Уровни воды/течения вокруг точки: BFS по чанкам, toll за воду | ChunkAccess, FluidState, Section | mod/src/fluids.rs; mod/src/worldgen.rs | partial | нет FluidState API; нет FlowingFluid hooks; нет Forge FluidInteractionRegistry |
| `move/Hazard` | Интерфейс опасности: body(feet), toll(feet, walkCost) | — | mod/src/mob_ai.rs | none | нет обобщённого Hazard API в Horizon |
| `move/Heat` | Тепловая карта: источники жара (лава, огонь, магма), распространение, toll | ChunkAccess, FluidState, BlockState, Section | mod/src/fluids.rs; mod/src/worldgen.rs | partial | нет FluidState API; нет custom heat propagation |
| `move/Move` | Record: шаг пути (from, to, cost, kind, breaks) | BlockPos, Enum | examples/ports/mcfriend/src/movement.rs | partial | Модель шага есть; генерация и выполнение отсутствуют |
| `move/Moves` | Генерация возможных ходов: 직진, диагонали, паркур, лезание, мост, колонны | BlockState, VoxelShape, BlockPos, Direction | mod/src/mob_ai.rs; mod/src/world/mod.rs | partial | нет MoveControl/Navigation API; нет VoxelShape collision hooks |
| `move/Route` | Record: список Move, reached, visited, exhausted, clipped | Move, List | examples/ports/mcfriend/src/movement.rs | partial | Есть splice, позиции, стоимость и why; Router не перенесён |
| `move/Router` | A* поиск сウォчером, sticky nodes, banned leaps, carved/placed/drained | PriorityQueue, Map, Set, Heuristic | mod/src/mob_ai.rs | partial | нет Pathfinder API; нет custom node expansion |
| `move/Snapshot` | Снимок мира для оффлайн pathfinding: чанки, секции, неизвестные блоки | LevelAccessor, ChunkAccess, Section | mod/src/worldgen.rs | none | нет LevelReader для simulated worlds; нет ChunkAccess API |
| `move/Surface` | Поиск выхода на поверхность: небо, сухой столбец, async far search | LevelHeightAccessor, ChunkCache, CompletableFuture | mod/src/worldgen.rs | none | нет LevelHeightAccessor; нет async world access |
| `move/Terrain` | Проходимость, подходит ли под высоту, урон, горение, двери, ловушки | BlockState, VoxelShape, FluidState, Block | mod/src/world/mod.rs; mod/src/abilities.rs | partial | нет VoxelShape collision API; нет BlockEntity interaction hooks |
| `move/Thinker` | Асинхронный поиск пути в пуле потоков, лимиты времени/узлов, sticky | ExecutorService, Router, Snapshot, Future | mod/src/mob_ai.rs | none | нет async pathfinding API; нет thread pool management |
| `move/Tools` | Набор инструментов в руке/сумке, выбор лучшего для блока, кэш | ItemStack, MiningSpeed, Tool, ConcurrentHashMap | mod/src/items.rs; mod/src/abilities.rs | partial | нет Item.miningSpeed hook; нет Tool API; нет PlayerCapabilities |
| `move/Стройка` | Опасность от строительных блоков: расстояние до ближайшего | Hazard, BlockPos, List | mod/src/mob_ai.rs | none | нет Hazard API в Horizon |

### nodes

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `nodes/Action` | Интерфейс действия ноды: start, tick, stop, doing, gazes | Step, Run | mod/src/pure/goal.rs | none | нет Goal/Action API в Horizon |
| `nodes/ChestWords` | Вопросы/действия для сундуков: поиск, открытие, класть, брать, правила | Question, Action, Run, Box, Book, BoryaEntity | mod/src/pure/inventory.rs; mod/src/mob_ai.rs | partial | нет ScreenHandler/Menu API; нет InventoryStorage capability |
| `nodes/Question` | Функциональный интерфейс вопроса: ask(Run) -> String | Run | mod/src/pure/goal.rs | none | нет decision tree API |
| `nodes/Rules` | Предикаты правил: лишнее, еда, съедобная, отрава, инструмент, что-нибудь | ItemStack, FoodComponent, Tool, TagKey | mod/src/items.rs; mod/src/components.rs | partial | нет DataComponent API; нет TagKey registry; нет ItemStack component access |
| `nodes/Run` | Контекст выполнения ноды: who, level, chest, player, lookAt, gift, giver | BoryaEntity, ServerLevel, BlockPos, PlayerEntity, ItemStack | mod/src/entity_types.rs; mod/src/entity_data.rs | none | нет Run/Context API для behavior trees |
| `nodes/Step` | Record: running + outcome, константы RUNNING/DONE, done(outcome) | Boolean, String | examples/ports/mcfriend/src/nodes.rs | partial | Представлен результат шага; исполнитель TreeTask отсутствует |
| `nodes/Tree` | Builder для деревьев решений: sheets, nodes, arrows, validation, Task | Task, Map, List, Builder pattern | examples/ports/mcfriend/src/nodes.rs | partial | Частичная валидация и TreeTask; Builder и игровые Action не подключены |
| `nodes/TreeTask` | Task реализация: выполнение дерева, стек вызовов, walk, claims, begin, tick, done | Task, Run, Tree, Deque, Gaze | mod/src/pure/goal.rs; mod/src/mob_ai.rs | none | нет Task/Goal API; нет behavior tree executor |
| `nodes/Words` | Фабрика вопросов/действий: meter, belt, flag, mark, counter, bag, chest, talk, eat, give | Meter, Diary, Box, Book, TalkAction, ItemStack, BoryaEntity | mod/src/entity_data.rs; mod/src/pure/inventory.rs; mod/src/mob_ai.rs | partial | нет Meter/Attachment API; нет Diary/Advancement; нет Dialogue system |

### nodes/built

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `nodes/built/Belts` | Пороговые значения для meter belts: сытость, отношения, внимание | Double array | mod/src/entity_data.rs | none | нет Meter/Attachment API |
| `nodes/built/Built` | Список встроенных задач: Poest.make() | Task, List | mod/src/pure/goal.rs | none | нет Task registry API |
| `nodes/built/DictionaryCheck` | Тестовый вызов всех Words методов для проверки словаря | Words, Question, Action | mod/src/entity_data.rs; mod/src/pure/goal.rs | none | нет testing framework для behavior trees |
| `nodes/built/Poest` | Задача «Поесть»: дерево с meter belt, флагами, счетчиками, talk, eat, give | Tree, Words, Task, Meter, TalkAction, ItemStack | mod/src/pure/goal.rs; mod/src/entity_data.rs | partial | нет Behavior Tree API; нет Dialogue system; нет Meter persistence |

### note

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `note/Notes` | Именованные флаги, метки-таймеры и счётчики для сценариев Бори | HashMap, NbtCompound | mod/src/entity_nbt.rs | partial | NBT-codec parity отсутствует; произвольные Java-коллекции не хранятся как есть |

### okno

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `okno/ДелоСтрокой` | «чем занят» Бори → строка и значок | Item, Items, ItemStack, ItemEntity (мод Task/Мастерит) | см. API index: нет (логика + предметы) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `okno/КуклаБори` | кукла Бори для клиентского окна | EntityType, DataTracker, EquipmentSlot, Hand, Direction, MathHelper, extends BoryaEntity (мод) | см. API index: entity_data::SynchedEntityData; entity_types::EntityType::builder | partial | нет Java factory; living mob category/spawn egg не поддержаны |
| `okno/МирВокругБори` | снимает срез мира/света вокруг Бори для окна | WorldChunk, ChunkSection, PalettedContainer, ChunkNibbleArray, ChunkLightingView, LightType, BlockState, ServerWorld, PacketByteBuf | см. API index: world::Level (ближайшая строка) | none | level API покрывает только play_sound/get_entities/send_particles/set_block; чтение чанков/палитр/света не описано |
| `okno/ОкноБори` | серверное меню окна Бори (броня, руки) | ScreenHandler, ScreenHandlerType, Slot/SlotActionType, Inventory/DefaultedList, Registries.register(MENU), EquipmentSlot, ItemStack, FeatureFlags | см. API index: forge::AbstractContainerMenu; registry::Registries | partial | quick move только chest-style один проход; data slots требуют mod block entity; integer data broadcast через block entity |
| `okno/ОкноБориМир` | сетевой пакет срезка мира | CustomPayload, PacketCodec/RegistryByteBuf, Identifier | см. API index: fabric::PayloadTypeRegistry; network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs} | partial | typed SDK byte-list envelope 4096 байт; NBT до 2 МиB; не Java codec parity |
| `okno/ОкноБориОткрыть` | сетевой пакет «открыть окно» | CustomPayload, PacketCodec/RegistryByteBuf | см. API index: fabric::PayloadTypeRegistry; network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs} | partial | то же |
| `okno/ОкноБориСервер` | серверная логика окна: тик, пакеты, меню | ServerTickEvents, PayloadTypeRegistry, ServerPlayNetworking, NamedScreenHandlerFactory/SimpleNamedScreenHandlerFactory, ServerPlayerEntity, MinecraftServer, ServerPlayConnectionEvents | см. API index: fabric::ServerTickEvents::*; fabric::PayloadTypeRegistry; fabric::ServerPlayNetworking | partial | колбэк получает &mut dyn ServerHost, не MinecraftServer; queue errors ≠ доставка |
| `okno/ОкноБориСостояние` | сетевой пакет состояния Бори | CustomPayload, PacketCodec/RegistryByteBuf, ItemStack, Meter (мод) | см. API index: fabric::PayloadTypeRegistry; network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs} | partial | то же |
| `okno/ОкноБориСущества` | сетевой пакет существ вокруг Бори | CustomPayload, PacketCodec/PacketCodecs, DataTracker, EntityType, Registries, EquipmentSlot, FallingBlockEntity/AbstractDecorationEntity, GameProfile | см. API index: fabric::PayloadTypeRegistry; network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}; entity_data | partial | codec NBT-limited; snapshot entities parity неполная |
| `okno/ОкноБориФигура` | сетевой пакет фигуры/экипировки Бори | CustomPayload, PacketCodec, DataTracker, EquipmentSlot, Hand, Direction | см. API index: fabric::PayloadTypeRegistry; network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}; entity_data | partial | то же |
| `okno/ЧастицыОкну` | частицы и world-event для окна | ParticleS2CPacket, WorldEventS2CPacket, ParticleEffect, ServerWorld, ServerPlayerEntity, BlockPos | см. API index: world::Level::{play_sound,...,send_particles}; fabric::ParticleFactoryRegistry | partial | send_particles возвращает статус, не получателей; particle providers ограничены |

### perception

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `perception/Descriptions` | Словарь описание руды по внешнему виду вместо названий (чистая таблица) | Block, чистая Java | — | partial | ничего |
| `perception/Ears` | Слух Бори: слушатель игровых событий в радиусе, память звуков, молнии и взрывы | GameEventListener, PositionedSource, GameEvent и реестры, ServerLevel, DynamicRegistries | см. API index: нет в матрице | none | нет эквивалента GameEventListener/PositionedSource и регистрации слушателя; game_event и dynamic registries не покрыты |
| `perception/Eyes` | Зрение: поиск руд в радиусе и конусе обзора с проверкой света | Level.clip(ClipContext), BlockState, ConventionalBlockTags.ORES, Entity.getViewVector | mod/src/world/mod.rs | partial | ClipContext/HitResult и block-tag query не описаны в матрице; getEntitiesOfClass без полного spatial walk |
| `perception/Weather` | Погода вокруг Бори: дождь и гроза, под крышей или на нём, слепой осмотр по высоте | Level.isRaining, Heightmap/Types, Biome, Level.getBrightness | см. API index: нет в матрице | none | чтение погоды, sky-visible и яркости не покрыто ни одним хабом; принудительная установка погоды отсутствует |

### place

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `place/Book` | Мировая книга remembered-мест: persistent state по имени, заметки на позиции, уборка по расписанию | SavedData(Level.getDataStorage), NbtCompound, HolderLookup.Provider | mod/src/saved.rs; mod/src/entity_nbt.rs | partial | SavedData — attachment к текущему уровню, set_dirty пишет снимок, нет живого Java-объекта с загрузкой по имени |
| `place/Watch` | Слежение за поставленной игроком коробкой: отмечает позиции в тиках сервера | UseBlockCallback, ServerTickEvents.END_SERVER_TICK, ServerLevel, BlockItem | mod/src/fabric/lifecycle.rs; mod/src/interaction.rs | partial | END_SERVER_TICK даёт &mut dyn ServerHost, а не MinecraftServer; UseBlockCallback (правый клик по блоку) не описан в матрице |
| `place/ЦелитсяВБорю` | Мгновенная реакция: отметить клетку под прицелом игрока и сломанный рядом блок | UseBlockCallback, PlayerBlockBreakEvents.AFTER, ServerLevel.getEntitiesOfClass, BoryaEntity | mod/src/interaction.rs; mod/src/world/mod.rs | partial | PlayerBlockBreakEvents.AFTER — stub (никогда не вызывается); UseBlockCallback не покрыт; нет клиентского предсказания |

### skills

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `skills/BoryaProgress` | прогресс ветки «Боря» (очки за время) | ServerWorld (время), OpenSkills/WorldSkills (мод) | см. API index: нет (логика) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `skills/FightProgress` | прогресс ветки «Бой» | чистая логика + WorldSkills | нет | full | — |
| `skills/MineProgress` | прогресс ветки «Шахта» | чистая логика + WorldSkills/OpenSkills | нет | full | — |
| `skills/OpenSkills` | открытые ветки/узлы навыков | чистая логика + WorldSkills | нет | full | — |
| `skills/SkillTiers` | ступени веток по всем мирам | ConcurrentHashMap + FightProgress/MineProgress/OpenSkills (мод) | нет | full | — |
| `skills/WorldSkills` | мировое сохранение навыков (PersistentState) | PersistentState, ServerLifecycleEvents.SERVER_STARTED/STOPPED, ServerTickEvents, ServerWorldEvents, NbtCompound/NbtList/NbtInt | см. API index: forge::SavedData / fabric::PersistentState; fabric::ServerTickEvents::* | partial | attachment на current level; set_dirty пишет snapshot; SERVER_STARTED/STOPPED вне строки (api-gaps lifecycle events); player/level semantics не покрыты |
| `skills/ОкноШахты` | сетевой пакет открытия окна шахты | CustomPayload, PacketCodec/PacketByteBuf | см. API index: fabric::PayloadTypeRegistry; network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs} | partial | 4096-байт envelope; registration до install |

### talk

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `talk/Bubble` | очередь реплик над существом + синхронизация | DataTracker/TrackedData, NbtCompound, MobEntity, Vec3d, TrackedDataHandlerRegistry | см. API index: entity_data::SynchedEntityData / entity_nbt::AdditionalSaveData | partial | defineId не участвует в vanilla наследовании; onSyncedDataUpdated нет клиентского хука |
| `talk/HearBorya` | цель моба «услышать Борю» | Goal (class_1352), MobEntity, EnumSet, Priority (мод Threat) | см. API index: mob_ai::{Goal,GoalRegistrar,VanillaGoals} | partial | цели только через consumer EntityPart на конструкторе; GoalSpec недоступен; selector — отдельная модель |
| `talk/Hears` | интерфейс «слышит Борю» | — | нет | full | — |
| `talk/Lines` | загрузка и разбор файлов реплик мода | InputStream/ResourceManager paths, Identifier, EntityType, Biome, Random (class_5819), Registries | см. API index: нет (ресурсы как classpath + чистый разбор) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `talk/Met` | учёт встреч с существами + сохранение | NbtCompound/NbtList/NbtString, Identifier | нет (данные) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `talk/Remark` | выбор реплики по ситуации | BoryaEntity/мод-Lines/Wood, Identifier | см. API index: нет (логика) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `talk/Said` | кулдауны реплик + сохранение | NbtCompound, Identifier | нет (данные) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `talk/Sounds` | голоса Бори: регистрация и проигрывание | Registries.register(SOUND_EVENT), SoundEvent, SoundCategory, SoundEvents, world.playSound | см. API index: registry::Registries / fabric::Registry; fabric::SoundEvent / forge::SoundEvent; world::Level::play_sound | partial | нет фазы регистрации sound registry (api-gaps Small content); play_sound без excluded listener |
| `talk/Speaks` | интерфейс «умеет говорить» | — | нет | full | — |
| `talk/Talk` | диалоговые линии с кнопками в чате | Text/MutableText/ClickEvent/HoverEvent/Style, ItemStack, MinecraftServer.execute, FabricLoader.getConfigDir, Diary (мод) | см. API index: server::MinecraftServer; mod/src/loader.rs | partial | execute только на следующем tick; config dir World-only |
| `talk/TalkAction` | диалоговый шаг: спросить, принести вещь | ItemEntity, PlayerEntity, ServerPlayerEntity, Vec3d, Action/Run/Step (мод) | см. API index: нет (логика на переданных объектах) | partial | Использует игровые типы/вызовы; полная семантика не подтверждена |
| `talk/TalkCommand` | команда проверки разговора | CommandRegistrationCallback, Brigadier IntegerArgumentType/LongArgumentType/LiteralArgumentBuilder, ServerCommandSource, Text/Formatting | см. API index: fabric::CommandRegistrationCallback / forge::RegisterCommandsEvent | partial | flat usages; bounds проверяются только при исполнении; нет source predicate |
| `talk/TalkPanel` | HTTP-панель управления речью Бори | com.sun.net.httpserver.HttpServer, FabricLoader.getConfigDir, BoryaEntity (мод), Identifier | mod/src/loader.rs (FabricLoader::get_config_dir) | partial | config dir только World phase; relocated config не детектируется |

### task

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `task/Afar` | Уходит далеко от игрока, возвращается | Entity, ServerWorld, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Ashore` | Выбор из воды на сушу: навигация, дыхание | Entity, FluidState, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/BedCarry` | Переносит кровать: ломает, несёт, ставит | ServerWorld, BlockPos, BlockState (BedBlock), ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/BedShelter` | Кроватное укрытие: кровать, навес от дождя | ServerWorld, BlockPos, BlockState (BedBlock), BlockEntity | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Boom` | Взрыв: крипер, ТНТ, защита, отскок | Explosion, Entity, LivingEntity, DamageSource | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Breach` | Прорыв: ломает блоки на пути | ServerWorld, BlockPos, BlockState, ToolItem | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Bunker` | Бункер: строит защиту, стены, вход | ServerWorld, BlockPos, BlockState, StructureTemplate | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Burrow` | Выкапывает проход к цели: руда, завалы | ServerWorld, BlockPos, BlockState, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Enemies` | Трекер врагов: видимость, звук, цели, группы, приметы | MobEntity, LivingEntity, ServerWorld.getEntitiesByClass, Entity.distanceTo, Brain, MemoryModuleType | examples/ports/mcfriend/src/combat.rs | partial | Только память зрения/слуха и выбор ближайшего видимого; к игре не подключено |
| `task/Faint` | Обморок: лежит, восстанавливает силы | Entity, LivingEntity, Health, DamageSource | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Fallen` | Упал: проверка урона, лечение | Entity, LivingEntity, Health, DamageSource | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Fear` | Страх перед мобами (пчёл): убегает, пятится, смотрит | MobEntity, LivingEntity, ServerWorld.getEntitiesByClass, Entity.distanceTo, BlockPos, Vec3d, PathNavigation | mod/src/mob_ai.rs | none | Игровая задача не реализована |
| `task/Fight` | Бой с мобами: ближний/дальний бой, щит, прыжки, уклонение | MobEntity, LivingEntity, PlayerEntity, ServerWorld, ItemStack, DamageSource, EnchantmentHelper, ProjectileEntity | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Foe` | Враг: обнаружение, оценка угрозы, реакция | MobEntity, LivingEntity, Brain, Threat, MemoryModuleType | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Follow` | Идёт за игроком: навигация, тоннели, столбы, плавание | PlayerEntity, ServerWorld, BlockPos, Vec3d, PathNavigation, BlockState, FluidState | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Gaze` | Система взгляда: слежение, поглядывания, ротация | Entity, PlayerEntity, MobEntity, LookControl | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Grumble` | Ворчит: фразы в чат, звуки | PlayerEntity, ChatMessage, SoundEvent | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Hide` | Прячется: поиск укрытия, тишина | Entity, ServerWorld, BlockPos, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/HomeIdle` | Домашнее безделие: сидит, ложится в кровать | Entity, ServerWorld, BlockPos (Bed), EntitySleepEvents | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Idle` | Безделует: смотрит вокруг, ждёт | Entity, ServerWorld, Random | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/NothingToDo` | Ничего не делает: заглушка для планировщика | - | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Pickup` | Подбирает предметы рядом: навигация к ItemEntity | ItemEntity, Entity.distanceTo, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Pillar` | Столб: строит вверх до цели | ServerWorld, BlockPos, BlockState, ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/RainTalk` | Говорит о дожде: фразы в чат | PlayerEntity, ChatMessage, World.isRaining | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Shelter` | Укрытие: поиск или строительство укрытия | ServerWorld, BlockPos, BlockState, ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Sights` | Проверка видимости: луч, перекрытия блоков | Entity, World, BlockState, VoxelShape | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Sleep` | Сон: поиск кровати, уступка, навес от дождя, пробуждение | ServerWorld, BlockPos, BlockState (BedBlock), PlayerEntity, ServerPlayerEntity.sleep, VillagerProfession | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Spots` | Поиск мест: рядом, на земле, у игрока | ServerWorld, BlockPos, BlockState, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Survey` | Осмотр: поиск угроз, интересных объектов | ServerWorld, MobEntity, Entity.distanceTo | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Task` | Базовый интерфейс задачи: claims/begin/tick/end/done | Entity, LivingEntity, MobEntity, ServerWorld, BlockPos, ItemStack, Vec3d | examples/ports/mcfriend/src/tasks.rs | partial | doing/откуда и связь с Java-контекстом ещё не перенесены |
| `task/Tasks` | Планировщик задач: приоритеты, прерывание, логирование | Entity, LivingEntity, ServerWorld, Logger | examples/ports/mcfriend/src/tasks.rs | partial | Пока зарегистрирован только адаптер Follow; уведомления bubble и остальные условия блокировки TODO |
| `task/Teleport` | Телепорт: энд-перлы, команды | ServerPlayerEntity, EnderPearlEntity, CommandSource | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Tell` | Рассказывает: фразы в чат | PlayerEntity, ChatMessage, Text | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Threat` | Анализ угроз: цели мобов, нейтральные, память мозга | MobEntity, Brain, MemoryModuleType (AttackTarget, WalkTarget) | mod/src/mob_ai.rs | none | Анализ угроз не реализован |
| `task/TiredTalk` | Говорит об усталости: фразы | PlayerEntity, ChatMessage, Tiredness (custom) | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Watched` | Отслеживание взгляда: кто на ком смотрит | Entity, PlayerEntity, MobEntity | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Water` | Вода: плавание, дыхание, выход на сушу | Entity, FluidState, WaterBreathing | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Wood` | Добыча дерева: рубка, столбы, верстак, крафт топора, доставка | ServerWorld, BlockPos, BlockState (LogBlock), ItemStack, PlayerEntity.getInventory, Container, RecipeManager | examples/ports/mcfriend/src/wood.rs | partial | Проверка дерева и наблюдение рубки игроком; задача и разрушение блоков не подключены |
| `task/Блоки` | Работа с блоками: копание, размещение, проверки | ServerWorld, BlockPos, BlockState, ItemStack (BlockItem), ToolItem | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Броски` | Броски: энд-перлы, снежки, яйца | Entity, ProjectileEntity (EnderPearl, Snowball), PlayerEntity | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Вернуть` | Возврат предметов игроку: навигация, вручение | PlayerEntity, ItemStack, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ВерстакПоказ` | Показ верстака: открытие GUI крафта | PlayerEntity, ScreenHandler, CraftingScreenHandler | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Вылазка` | Вылазка из укрытия: проверка безопасности | ServerWorld, MobEntity, Entity.distanceTo | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Голод` | Проверка голода: поиск еды, поедание | PlayerEntity, HungerManager, FoodComponent, ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ГрустьОКирке` | Грусть о сломанной кирке: фразы | ItemStack, ToolItem, ChatMessage | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ДелаетВещи` | Крафт предметов по рецептам: верстак, ингредиенты | RecipeManager, CraftingInventory, ItemStack, Container | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ДеревянныеВещи` | Рецепты и крафт деревянных вещей: топоры, верстаки | RecipeManager, CraftingInventory, ItemStack, ToolItem, BoatEntity | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ДержитРыбу` | Удержание рыбы в руке: показ, фразы | ItemStack, PlayerEntity | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ДержитЦенное` | Удержание ценных предметов: не выбрасывает | ItemStack, PlayerEntity | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ДоСундука` | Навигация к сундуку: открытие, взаимодействие | ServerWorld, BlockPos, BlockEntity (ChestBlockEntity), PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Добывает` | Добыча руды в шахте: навигация к жилкам, копание, удача | ServerWorld, BlockPos, BlockState (OreBlock), ItemStack, ToolItem, EnchantmentHelper | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ДолгийБег` | Долгий бег: марафон, управление усталостью | Entity, Tiredness (custom), Sprint, MovementInput | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ДомЖителя` | Дом жителя: кровать, рабочее место, POI | ServerWorld, BlockPos, BlockState (BedBlock, Workstation), VillagerProfession, PointOfInterest | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ДомойПешком` | Идёт домой пешком: навигация, телепорт при застревании | PlayerEntity, ServerWorld, BlockPos, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Дорога` | Поиск пути к цели: навигация, препятствия, телепорт | ServerWorld, BlockPos, PathNavigation, PathNode, NodeProcessor | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ДругойМир` | Проверка измерений: переход между мирами | ServerWorld, RegistryKey<World>, DimensionType | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ЖелезныеВещи` | Крафт железных вещей: инструменты, броня, наковальня | RecipeManager, CraftingInventory, ToolItem, ArmorItem, AnvilScreen | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ЗаПодарком` | Поиск подарка: сундуки в структурах | ServerWorld, BlockPos, BlockEntity (ChestBlockEntity), Container, LootTable | mod/src/pure/goal.rs | partial | Логика зависит от контекста задач и игровой сущности; проверить при переносе |
| `task/ЗаСаженцами` | Поиск саженцев: навигация, сбор | ServerWorld, BlockPos, BlockState (SaplingBlock), ItemStack, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Замурован` | Замурован: ищет выход, ломает блоки | ServerWorld, BlockPos, BlockState, ToolItem | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ЗапасБлоков` | Учёт строительных блоков: выбор, размещение, потребности | ItemStack, BlockItem, PlayerEntity.getInventory, BlockState | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ЗапасДерева` | Учёт запасов дерева: бревна, палки, верстаки, потребности | ItemStack, PlayerEntity.getInventory, Container, RecipeManager | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ЗапасЖелеза` | Учёт железных ресурсов: руда, слитки, инструменты, броня | ItemStack, ToolItem, ArmorItem, EnchantmentHelper, RecipeManager | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ЗлойВШахте` | Злой в шахте: обнаружение мобов, бой | MobEntity, LivingEntity, Enemies, Threat, Brain | mod/src/mob_ai.rs | none | Поиск и бой в шахте не реализованы |
| `task/ИграетСКристаллами` | Игра с кристаллами энда: размещение, взрыв | ServerWorld, BlockPos, BlockState (EndCrystal), EntityType, Explosion | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ИзРощиДомой` | Из рощи домой: навигация через лес | Entity, ServerWorld, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Инвентарь` | Управление инвентарём: сортировка, выбор слотов | PlayerEntity.getInventory, ItemStack, Container | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Инструмент` | Состояние инструмента в руке: прочность, зачарования | ItemStack, ToolItem, EnchantmentHelper | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Инструменты` | Выбор инструмента под задачу: эффективность, зачарования | ItemStack, ToolItem, EnchantmentHelper, BlockState | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/КСундуку` | Навигация к сундуку: открытие, перемещение предметов | ServerWorld, BlockPos, BlockEntity (ChestBlockEntity), Container, ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Кирка` | Управление киркой: выбор, прочность, хозяйкина, крафт | ItemStack, ToolItem (PickaxeItem), EnchantmentHelper, RecipeManager | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/КопаетКамень` | Копание камня: кирка, скорость, зачарования | ServerWorld, BlockPos, BlockState (StoneBlock), ToolItem, EnchantmentHelper | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Лаз` | Лаз по стенам: движение вертикально | Entity, BlockState (Climbable), MoveControl | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Лишнее` | Поиск лишних предметов для сброса в сундук | ItemStack, PlayerEntity.getInventory, Container | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Мастерит` | Крафт сложных вещей: несколько шагов, ингредиенты | RecipeManager, CraftingInventory, ItemStack, Container | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Мастерская` | Крафт у верстака: рецепты, ингредиенты, процесс | BlockEntity (CraftingTableBlockEntity), CraftingInventory, RecipeManager | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/НоваяКирка` | Крафт новой кирки: рецепт, ингредиенты, фразы | ItemStack, ToolItem, RecipeManager, CraftingInventory | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ОтдаётРуду` | Отдача руды игроку: логика передачи | PlayerEntity, ItemStack, Container | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Печка` | Плавка: топка, топливо, рецепты, опыт | BlockEntity (FurnaceBlockEntity), RecipeManager, ItemStack, FuelRegistry | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Плавильня` | Плавка руды в горне: опыт, автоматизация | BlockEntity (BlastFurnaceBlockEntity), RecipeManager, ItemStack, FuelRegistry | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ПоТоннелю` | Навигация по тоннелю: поддержка, повороты | ServerWorld, BlockPos, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ПодЗемлёй` | Состояние под землёй: жилы, руды, оброненное, сундуки | ServerWorld, BlockPos, BlockState, BlockEntity, Container, ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ПодбираетРуду` | Подбирает оброненную руду: навигация к ItemEntity | ServerWorld, ItemEntity, Entity.distanceTo, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Поесть` | Еда: поиск, поедание, насыщение | ItemStack (FoodItem), PlayerEntity, HungerManager | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ПоказываетРуду` | Показ руды в руке: фразы, взгляд на предмет | ItemStack, PlayerEntity, ChatMessage | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Получил` | Реакция на получение предмета: фразы | ItemStack, PlayerEntity, ChatMessage | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ПослеСна` | После сна: пробуждение, фразы, проверка дня | PlayerEntity, ChatMessage, ServerWorld.isDay | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Постройка` | Строительство: поиск мест, размещение блоков, схемы | ServerWorld, BlockPos, BlockState, ItemStack (BlockItem), StructureTemplate | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Постройки` | Учёт построек: поиск, проверка, хранение | ServerWorld, BlockPos, BlockEntity, StructureTemplate | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Посылка` | Доставка предметов игроку: навигация, вручение | PlayerEntity, ItemStack, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Прислушивается` | Реакция Бори на услышанный звук, поведение рядом с игроком | MobEntity, PlayerEntity, BlockPos, Vec3d | mod/src/mob_ai.rs; mod/src/world/mod.rs | partial | Сенсор звука и движение проверить при переносе |
| `task/ПроситКусочек` | Просит еду у игрока: фразы, ожидание | PlayerEntity, ChatMessage, ItemStack (FoodItem) | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ПроситсяВШахту` | Просьба идти в шахту: кнопка, фразы, ожидание | PlayerEntity, ChatMessage, ScreenHandler | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ПроситсяДнём` | Просьба днём: условия, фразы | PlayerEntity, ChatMessage, ServerWorld.isDay | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ПроситсяНочью` | Просьба ночью: условия, фразы | PlayerEntity, ChatMessage, ServerWorld.isDay | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Разглядывает` | Разглядывает предмет/блок: фразы, взгляд | BlockPos, BlockState, ItemStack, PlayerEntity | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Разгрузиться` | Полная разгрузка инвентаря во все сундуки дома | ServerWorld, BlockPos, BlockEntity (ChestBlockEntity), Container, ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Разгрузка` | Разгрузка инвентаря в сундук: поиск, размещение | ServerWorld, BlockPos, BlockEntity (ChestBlockEntity), Container, ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Разлука` | Разлука с игроком: фразы, ждёт возвращения | PlayerEntity, ChatMessage, Entity.distanceTo | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Разобрать` | Разбор построек: поиск, копание, сбор блоков | ServerWorld, BlockPos, BlockState, ItemStack, ToolItem | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Роща` | Учёт рощи: деревья, костная мука, стадия роста | ServerWorld, BlockPos, BlockState, ItemStack (BoneMealItem) | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/РудаВСундук` | Складывает руду в домашние сундуки: поиск, сортировка | ServerWorld, BlockPos, BlockEntity (ChestBlockEntity), Container, ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/РудуТебе` | Отдача руды игроку: навигация, вручение | PlayerEntity, ItemStack, PathNavigation | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Рыба` | Рыба в руке: показ, еда, фразы | ItemStack (FishItem), FoodComponent, PlayerEntity | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/СажаетРощу` | Посадка рощи: поиск места, посадка саженцев | ServerWorld, BlockPos, BlockState (SaplingBlock), ItemStack, BoneMealItem | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Сажалка` | Посадка отдельных саженцев: копание, посадка | ServerWorld, BlockPos, BlockState (SaplingBlock), ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/СаженцыВСундук` | Складывание саженцев в сундук: навигация, сортировка | ServerWorld, BlockPos, BlockEntity (ChestBlockEntity), Container, ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/СамВШахту` | Инициатива идти в шахту: проверки, фразы | ServerWorld, PlayerEntity, ChatMessage | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/СамПросится` | Сам просится: инициатива просьб | PlayerEntity, ChatMessage | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/СвояШахта` | Управление шахтой: вход, этажи, кирка, жилы | ServerWorld, BlockPos, BlockState, ItemStack | examples/ports/mcfriend/src/mine.rs | partial | Только учёт ступеней, пола и своих клеток; к игровому миру не подключено |
| `task/Следит` | Следит за игроком/мобом: взгляд, ротация головы | PlayerEntity, MobEntity, Entity, LookControl | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Снаряжение` | Управление экипировкой: меч, лук, щит, кирка, броня | PlayerEntity, ItemStack, EquipmentSlot, EnchantmentHelper | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Теснота` | Детекция тесноты: низкие потолки, сталактиты, завалы | ServerWorld, BlockPos, BlockState, VoxelShape | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Трасса` | Трасса: путь, метки, оптимизация маршрута | ServerWorld, BlockPos, PathNavigation, PathNode | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Тушится` | Тушится: огонь, вода, фразы | Entity, Fire, World, FluidState | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/УВхода` | У входа: ожидание, охрана, встреча | PlayerEntity, ServerWorld, BlockPos | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Уверенность` | Оценка силы боя: сумма весов, запас, метки | MobEntity, ItemStack, EnchantmentHelper, AttributeInstance | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Уступает` | Уступает кровать/место: фразы, уходит | PlayerEntity, ServerWorld, BlockPos (BedBlock) | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Уход` | Уход: фразы прощания, телепорт | PlayerEntity, ServerWorld, ChatMessage | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/УчитсяКопать` | Обучение копанию: показ кирки, фразы | ItemStack, ToolItem, PlayerEntity, ChatMessage | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/ХодЗлого` | Ход злого: патруль, поиск цели, агрессия | MobEntity, PathNavigation, Brain, MemoryModuleType | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Цветок` | Один цветок: сбор, показ, фразы | ServerWorld, BlockPos, BlockState, ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Цветы` | Сбор цветов: навигация, костная мука | ServerWorld, BlockPos, BlockState (FlowerBlock), ItemStack, BoneMealItem | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Ценности` | Оценка ценности предметов: редкость, зачарования | ItemStack, EnchantmentHelper, Rarity | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Шахта` | Шахта: жилы, этажи, освещение, навигация | ServerWorld, BlockPos, BlockState, BlockEntity | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |
| `task/Ягоды` | Сбор ягод: кусты, стадия роста, костная мука | ServerWorld, BlockPos, BlockState (BerryBushBlock), ItemStack | mod/src/mob_ai.rs; mod/src/world/mod.rs; mod/src/world/player.rs | partial | Навигация и world/inventory facade частичные; конкретные операции проверить по исходнику |

### wheel

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `wheel/Wheel` | Колесо действий: список пунктов и папок, выполнение команд Боре по id | ServerPlayNetworking.send, BoryaEntity, ModEntities, SoundEvent, ServerLevel | mod/src/fabric/networking.rs; mod/src/forge/channel.rs; mod/src/sound.rs | partial | отправка требует SDK typed direction tokens и host; звук мода не регистрируется; discriminator dispatch только main thread |
| `wheel/WheelAsk` | C2S-payload на что смотрю при открытии колеса | CustomPacketPayload, StreamCodec/FriendlyByteBuf, ResourceLocation id | mod/src/pure/stream_codec.rs; mod/src/fabric/networking.rs | partial | StreamCodec — typed SDK Vec<u8> не более 4096 байт; поздняя регистрация ошибкой; нет Java codec parity |
| `wheel/WheelPick` | S2C-payload выбран пункт колеса | CustomPacketPayload, StreamCodec | mod/src/pure/stream_codec.rs; mod/src/fabric/networking.rs | partial | кадр до 4096 байт, нет Java codec parity |
| `wheel/WheelShow` | S2C-payload показать колесо: вопрос, ответы, папки, кровать | CustomPacketPayload, StreamCodec, List/String | mod/src/pure/stream_codec.rs; mod/src/fabric/networking.rs | partial | кадр до 4096 байт; сериализация списков и records ограничена SDK-конвертом |

### wood

| Класс | Что делает | Java API | Модуль | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `wood/Axes` | Ступень и ранг топора по материалу и скорости добычи плюс зачарования | ItemStack.getItem instanceof AxeItem/TierItem, Tiers, ItemStack.getDestroySpeed, EnchantmentHelper | examples/ports/mcfriend/src/wood.rs | partial | Ранжирование и лимиты; извлечение материала, скорости и инвентаря отсутствует |
| `wood/Chops` | Мировая память срубленных деревьев: загрузка с уровнем, отметка сломанного бревна | ServerWorldEvents.LOAD, PlayerBlockBreakEvents.AFTER, SavedData, NbtCompound, LongOpenHashSet | examples/ports/mcfriend/src/wood.rs; src/events.rs | partial | Успешная рубка игрока в overworld записывается; другие измерения и использование историй задачами не подключены |
| `wood/Request` | DTO заказа на дерево: шаги, брёвна, сундук, флаги, сериализация в NBT | NbtCompound, LongArrayList/LongOpenHashSet (fastutil), Vec3, BlockPos | examples/ports/mcfriend/src/wood.rs | partial | Сохранение сырого compound и проверка шага; полное состояние и действия не подключены |
| `wood/Trees` | Разбор дерева: находит брёвна, живую листву, улей и размер | Level.getBlockState, BlockState.isIn(ItemTags.LOGS), LeavesBlock, Heightmap, ServerLevel | mod/src/world/mod.rs | partial | block-tag query и property read (getValue) не описаны в матрице; взаимодействие со structure и home вне Core APIdebug/ActionLog.java |

Счёт: **full: 14**, **partial: 324**, **none: 57**; всего **395**.

### Проверка task/*

Сверка 15 крупнейших по размеру 1.0.0: `Wood` (167644), `Foe` (159938), `СамВШахту` (140383), `Поесть` (102711), `Fight` (74126), `ДелаетВещи` (72016), `ПодЗемлёй` (70191), `NothingToDo` (67119), `Sleep` (63880), `Постройки` (63623), `Кирка` (62324), `ЗапасБлоков` (44649), `ДеревянныеВещи` (43704), `Follow` (40848), `Добывает` (39310 байт): содержат реальные обращения к intermediary-типам и `method_*`, а не только самостоятельную Java-логику. В частности встречаются `class_1308` (моб), `class_1657` (игрок), `class_1799` (стек), `class_2338` (позиция); по фактическим возможностям world и mob facade оценены `partial`. Это **не доказательство** покрытия каждой операции: имена intermediary и большие методы требуют построчного разбора при реализации. Остальные task-файлы оценены по импортам и `class_*`, консервативно `partial`; первый TSV пропустил `Прислушивается`, добавлен по самому исходнику. `partial` здесь не обещает достижимости полной функциональности без Fork.

## Реестр мода

Источники: `McFriend.java`, `entity/ModEntities.java`, `item/ModItems.java`, `talk/Sounds.java`; значения ниже относятся к 1.0.0, не к более новым исходникам.

| Категория | Зарегистрировано | Соответствие |
|---|---|---|
| Сущности | `friend`, `walker`, `borya`, атрибуты через `FabricDefaultAttributeRegistry` | `mod/src/entity_types.rs`, `mod/src/fabric/mod.rs`: partial, SDK builder только Misc и без Java factory / полноценной регистрации живого моба. |
| Предметы | `wand`, `marker`, `gauge`, `chisel`, `frame`, `stamp`, `call`, `exit`, `recorder` | `mod/src/items.rs`, `mod/src/client.rs`: partial, декларации и append в вкладку, поведение предметов отдельно. |
| Звуки | `calm1`…`calm6`, `mad1`…`mad5`; категории joy/fear/ask/angry имеют 0 записей | `mod/src/sound.rs`: partial; sound descriptor — не регистрация Java registry; нужны resources. |
| S2C payload | `PathReport`, `RouteReport`, `HoldKeys`, `ChiselMode`, `TraceMode`, `BoxReport`, `ВерстакПоказ`, `PlacedMarks`, `HomeZones`, `WheelShow`, `BoryaBeds`, `ОкноШахты`, `ОкноБориСостояние`, `ОкноБориФигура`, `ОкноБориМир`, `ОкноБориСущества` | `mod/src/fabric/networking.rs`, `mod/src/pure/stream_codec.rs`: partial, typed direction, handler и лимит. |
| C2S payload | `PlacedAsk`, `WheelAsk`, `WheelPick`, `МирЗагружен`, `ОкноБориОткрыть` | Там же, partial; входящие получатели регистрируются до install. |
| Меню и экраны | `BoryaBag`, `Peepers`, `WeatherPanel`, `SkillsPanel`, `ОкноБориСервер` | `mod/src/menu.rs`, `mod/src/menu_screens.rs`, `mod/src/screens.rs`: partial; не Java-фабрики. |
| События / данные | тики сервера/мира, подключение, use/attack/break, `OwnLoading`, `Появление`, `Placed`, `Presence` | `mod/src/fabric/lifecycle.rs`, `mod/src/fabric/networking.rs`, `mod/src/interaction.rs`, `mod/src/saved.rs`: partial; break AFTER — stub. |
| Команды | `BoryaCommand`, `TalkCommand`, `SkillsCommand` | `mod/src/commands.rs`: partial; плоский разбор вместо полного Brigadier. |

### Миксины: место замены

`TODO(Fork)` — требуемое место в движке, не утверждение, что SDK уже даёт нужную семантику. Где есть приближение, совпадение фаз и результатов всё равно нужно проверить.

| Миксин | Замена / место отсутствующего хука |
|---|---|
| `BiomeForced` | TODO(Fork): чтение осадков/климата `Biome`, runtime override. |
| `BlockItemPlacing` | `mod/src/forge/event.rs` EntityPlaceEvent — частичная замена после установки; TODO(Fork) BlockItem.useOn HEAD/RETURN для полного охвата. |
| `ChunkBlockChange` | TODO(Fork): `LevelChunk.setBlockState` после всех изменений, включая неигровые. |
| `DespawnNearBorya` | TODO(Fork): проверка удаления `Mob` по расстоянию до despawn. |
| `ExampleMixin` | Пустая инъекция; убрать, замена не нужна. |
| `FallingBlockAccess` | TODO(Fork): доступ к полю состояния FallingBlock (`field_7188`). |
| `HangingAccess` | TODO(Fork): вызов проверки размещения HangingEntity (`method_6892`). |
| `ItemAgeAccess` | TODO(Fork): доступ к возрасту ItemEntity (`field_7204`). |
| `LookAtPlayerGoalAccess` | TODO(Fork): доступ к полям LookAtPlayerGoal (`field_6485`, `field_6482`, `field_6481`, `field_33761`); `mod/src/mob_ai.rs` не раскрывает Java goal. |
| `MobHearsBorya` | TODO(Fork): hook слуха Mob, место целевого `@Inject` в Mob. |
| `MobTargetsBorya` | TODO(Fork): проверка цели в TargetGoal. |
| `MobVoice` | TODO(Fork): два места Mob, управление голосом/звуком. |
| `OrbAccess` | TODO(Fork): поле опыта ExperienceOrb (`field_6159`). |
| `ServerLevelToWindow` | TODO(Fork): оба места ServerLevel, смена мира/окна; проверить конкретные intermediary targets при реализации. |
| `SkipNightWithBorya` | TODO(Fork): ServerLevel, условие пропуска ночи с участием Бори. |
| `SpawnNearBorya` | `mod/src/spawning.rs` даёт лишь декларативные правила; TODO(Fork): runtime проверка NaturalSpawner для Бори. |
| `SynchedEntityDataAccess` | `mod/src/entity_data.rs` даёт собственные class-local IDs; TODO(Fork) для прямого доступа к таблице `field_13331`. |
| `TargetGoalSwitch` | TODO(Fork): переключение в NearestAttackableTargetGoal; SDK goals через `mod/src/mob_ai.rs` не гарантируют вмешательство в vanilla goal. |

### Debug-зависимости в игровой логике

По поиску использований вне `debug/` (отдельно от регистрации в `McFriend`): `ActionLog` (BoryaEntity, Fight, Bubble), `Откуда` (BoryaEntity, Eyes, Foe, Bubble), `Panel` и `WeatherPanel` (BoryaEntity), `SkillsPanel` и `WeatherPanel` (TalkPanel), `PathReport` (FriendEntity), `RouteReport` (WalkerEntity, Marker, ModItems), `TickMeter` (WalkerEntity), `ПробаПодарка` (Броски). Их нужный функциональный срез сохранить или заменить; пакет как таковой в релиз не переносить.

Дополнительно ссылки из диагностических предметов и клиентских инструментов: `BoxReport`, `ChiselTest`, `Cut`, `JumpTest`, `Slice`, `SpeedTest`, `TraceMode`, `Отметка`, `Проверка`. Если сами эти инструменты не входят в релиз, зависимости можно исключить вместе с ними; факт ссылки не доказывает, что это обязательная игровая механика. Также `PathReport`/`RouteReport` используются debug-рендерами. Регистрации debug-команд и debug-тестов в `McFriend` сами по себе не делают их обязательными.

## План переноса

1. Регистрация: сущности `friend/walker/borya`, предметы, звуки и payload; проверить фактическую доступность living mob в SDK до обещания рабочего порта.
2. Сущность Бори: серверное состояние, attachment/NBT, синхронизация; модель и рендер на поддерживаемой семейством SDK сущности либо Fork.
3. Перевести `assets/` и `data/` в формат 26.3; сверить модели, локализации, звуки, рецепты, теги и права на ресурсы.
4. События: тики, вход/выход, use/attack/break. Для AFTER нужен подтверждённый результат разрушения, а не имитация pre-hook.
5. `task/*` по подгруппам: движение, дом, древесина, шахта/стройка, драка; отдельно зависимости восприятия, еды и инвентаря. Портировать малыми проверяемыми срезами.
6. `talk/` и `skills/`, включая необходимые функциональные части debug; без debug-инструментов по умолчанию.
7. Клиент: колесо, экраны навыков, лицо и `okno`; проверить модель, ввод, sync и ресурсы.
8. Команды после игровой логики; дерево Brigadier адаптировать к возможностям SDK.
9. Необязательный отдельный этап: `mind/Llm`, HTTP к OpenAI-совместимому сервису; явное включение, конфигурация, защита данных и обработка ошибок.

## Прямые соответствия

### Группа 1 — регистрация

* `ModItems` 1.0.0 → девять `Item` в `examples/ports/mcfriend/src/items.rs`, максимальный стек 1; callback добавляет их в существующую `minecraft:tools_and_utilities` в порядке оригинала. Собственного creative tab в `ModItems` нет. Поведение и модели ещё не перенесены.
* `ModEntities` → объявления ID `friend`, `walker`, `borya`, размеры 0,6 × 1,8 через `EntityType::builder`, без строк атрибутов для неживых Misc-типов. Для живого тела-кошки выставляются: здоровье 20; скорость friend 0,25, walker/borya 0,27738461538461534; шаг walker/borya 0,6; mining efficiency и block break speed добавлены со значениями по умолчанию.
* `PayloadTypeRegistry` → 5 C2S и 16 S2C ID из 1.0.0. Работают `world_loaded`, `placed_ask`, а также ограниченное колесо `wheel_ask`/`wheel_show`/`wheel_pick` для включения и выключения следования; остальные обработчики остаются частичными или пустыми. Кадры ограничены 4096 байтами; SDK использует версию `mcfriend-registration-1`.
* `Sounds.register()` → 11 дескрипторов `calm1`–`calm6`, `mad1`–`mad5`. Остальные категории в 1.0.0 объявлены с количеством 0.

Это проверка деклараций, а не свидетельство игровой совместимости.

### Группа 2 — сущность Бори

* Первый вход в мир: один раз сохраняется решение в level attachment `mcfriend:appeared`; в первые 1200 тиков в обычном мире создаётся `minecraft:cat`. Кошка получает persistent attachment `mcfriend:borya` с UUID игрока, именем, вложенными `nbt` и `tracked`; дескриптор сохраняется и синхронизируется tracking-клиентам. Для исходных custom ID регистрации группы 1 сохранены.
* `tracked` содержит соответствия `FACE`, `SAYS`, `VEIN`, `VEIN_HOLD`, `LIE`, `SHOWS`, `LOOKS`, `TIGHT`, `HUNT`. `SAYS` инициализирован по `Bubble.начало`; `FACE` пока пустой compound, а не полный `Face.CALM`. Значения `LIE = -1`, остальные числовые и логические — 0.
* Начальное состояние включает прямые NBT-поля Бори, часть исходных значений и контейнеры для будущих групп; attachment кодирует весь compound без отбрасывания неизвестных ключей. Это ещё не импорт оригинального NBT и не реализация сериализаторов дочерних `home`, `task`, `diary`, `inventory` и др.
* На `minecraft:cat` ставится per-mob goal; перед каждой активацией он проверяет наличие метки, так что обычные кошки его не исполняют. `FollowOwnerGoal` пользуется owner attachment библиотеки: расстояния 4/2 и UUID первого игрока; это каркас, а не полный `task/Follow`.
* `ALLOW_DEATH` для помеченной кошки восстанавливает 1 HP и сохраняет `Погиб` при обычной смерти; `/kill` и void оставлены смертельными. `living_incoming_damage` уменьшает бесхозный `minecraft:magic` сильнее 1 в 2,5 раза.

### Группа 4 — события и состояние

* `ServerTickEvents` сбрасывает счётчик установки в начале тика; `talk::register` отдельно подписывает один обработчик разговоров в конце тика. В конце тика также остаются каркасы синхронизации кроватей и `Wand.watchTools`; `level_tick_post` обновляет Presence и вызывает каркас враждебного спавна.
* `Placed` и `Presence` сохраняются через `mod/src/saved.rs` как снимки `mcfriend:placed` и `mcfriend:presence`. Ячейки сгруппированы по чанкам в `cells`; Presence хранит UUID, `cells`, биты float `seconds`, `ticks`, с полураспадом 120000 и очисткой каждые 1200 тиков. Точка входа `Появление` теперь тоже использует `saved.rs`, сохраняя прежний ключ `mcfriend:appeared`.
* JOIN сбрасывает готовность клиента и запускает существующее появление; DISCONNECT забывает готовность и кэш кроватей. `МирЗагружен` принимает только пустой frame и отмечает игрока. `PlacedAsk` читает VarInt, ограничивает радиус 8–64 и возвращает `PlacedMarks`; размер ограничен 511 координатами из-за 4096-байтного SDK frame. `HomeZones` пока отвечает пустым списком.
* Два `UseBlockCallback` зарегистрированы отдельно в порядке оригинала. Успешное разрушение печи отслеживается через SDK `player_destroyed_block` (а не stub `PlayerBlockBreakEvents::AFTER`) с UUID и временем, сроком 200 тиков. Debug `ChiselTest`, `TickMeter`, `SpeedTest`, `JumpTest` не подключены.
* `wood/Chops` частично перенесён в `wood::ChopHistory`: до 40 записей и пяти пород на игрока, граница серии 600 тиков. Разрушение бревна игроком рядом с живой листвой записывается в сохранение уровня; поиск и рубка Борей пока не используют эту историю.
* `HomeMemory.save/load` представлен codec'ом в `home.rs`: геометрия дома, ступень, вероятность, владелец и счётчики ночей; новые данные Бори инициализируются через него. Сам поиск дома и применение этих данных пока не подключены.
* `BedMemory` сохраняет `Кровать.где` и `назначена` в исходном формате NBT, не теряя поля переносимой кровати. Сервер раз в 20 тиков отправляет изменившийся список загруженных изголовий через `mcfriend:borya_beds`; клиент проверяет и хранит кадр до отключения. Пока список строится по Борям в радиусе 128 блоков от подключённых владельцев; TODO(Fork): перечисление всех загруженных Бори в измерении. Метка на клиенте ещё не рисуется.
* В оригинале показ кровати выполняется не правым кликом, а прицелом и выбором «Это твоя кровать» в колесе: сервер проверяет расстояние, нормализует ножную часть к изголовью и требует, чтобы кровать находилась в доме. Эти проверки и WheelAsk/WheelPick подключены. Каждые 200 тиков сервер оценивает поставленные игроком блоки, подтверждает кандидат двумя наблюдениями и сохраняет дом; при двух кроватях может назначить вторую, исключая точки возрождения игроков. Оценка пока консервативная: требует две закрытые и покрытые крышей клетки возле кровати, не учитывает полные обходы выхода, содержимое сундуков, присутствие и природность и отказывается от более чем 2048 клеток (оригинал — 32768). TODO: перенести полное извлечение признаков и обновление/смену существующего дома. Правый клик по занятой Борей кровати будит его и оставляет её игроку на 200 тиков.
* `Enemies` → `combat::Enemies`: память наблюдений, задержка реакции и выбор ближайшего видимого кандидата; ограниченный боевой цикл подключён к серверному тику. `mine::MineTrail` и `MineTrip` хранят состояние шахты; ограниченный исполнитель подключён к WheelPick и серверному тику.

## Обходы

* Шахта — **не полный порт** `СамВШахту` и `ЗлойВШахте`: исполнитель строит маршрут поиском `Трасса` к Y=-58 с поворотами, площадками и лимитом 120000 узлов; после достижения цели или наиболее глубокой найденной точки поход заканчивается, продолжения до квоты, возврата с добычей, обработки врагов и дождя нет. Повторный заказ сохраняет существующую лестницу и ведёт Борю к её последней ступени; неполные или удалённые более чем на 200 блоков шахты отклоняются (оригинал далёкую забывает). Поиск пути до низа упрощён до Navigation. Нужна ванильная кирка в основной руке; износ и подбор добычи не реализованы, камень без дропа, руда с дропом и начислением mine XP. Ответ на принятый заказ — одна оригинальная фраза `mine_solo_go` через `talk` в личный чат; оригинальный пузырь, случайный выбор вариантов и остальные шахтные реплики не подключены. Поход исполняется только рядом с подключённым владельцем.
* Реализация `Трасса` сохраняет эвристику, цену поворота, ограничение трёх площадок подряд, штраф опасности и проверку самопересечения. Отличия: поиск обрабатывает 16 узлов за тик вместо 1000, не сохранённый поиск начинается заново после выгрузки, а готовый маршрут сохраняется. Нет полного `Terrain`/`Heat`, установки пола и обработки сыпучих блоков: из соображений безопасности допускаются только известные полнотелые полы и камни/руды, загруженные блоки без жидкости и построек поблизости; сыпучий блок прямо над проходом запрещён. Если мир изменился и следующая колонка стала недопустимой, поход прекращается вместо перепланирования. Эти ограничения могут не позволить найти маршрут, доступный оригиналу. Из-за размера поиска и стоимости запросов мира производительность и игровой сценарий требуют проверки на клиенте.
* Маркер `mcfriend_mine_dug` выводится после трёх подготовленных ступеней, только если сломан хотя бы один блок. `tools/mcfriend-test.sh` открывает навык только в тестовой копии и вызывает общий WheelPick, проверяя удаление не менее трёх камней и контрольный камень; игровой прогон пока не выполнен.
* `HomeGuess` пока приближён: распознаёт только зоны поставленных блоков с двумя закрытыми клетками под крышей возле кровати; учитывает часть улик и материалов, но не полный обход выхода, содержимое сундуков, присутствие и природность. Скан отказывается от более чем 2048 клеток вместо 32768 оригинала, а уже признанный дом не переносит в новое место. Игровую оценку нужно сверить с оригиналом.
* Бой — пока **не полный порт** `Fear/Threat/Enemies/Foe/Fight`: после двух тиков видимости реагирует на враждебного моба, уже нацеленного на игрока или Борю; при открытом навыке и достаточном запасе сил атакует безоружным ударом 2 HP раз в 12 тиков, иначе отступает через Navigation. Дистанционное оружие, снаряжение, сложные решения об укрытии, реакции на мирных страшных существ и отдельный природный спавн `ЗлыеВокругБори` не реализованы. Текущий расчёт опасности и веса опыта — неполная таблица; опыт начисляется за смерть врага, которого Боря бил, пока Боря загружен. TODO(Fork): безопасный натуральный спавн с чанками и лимитами, не создавать враждебных мобов без правил ванили.
* `tools/mcfriend-test.sh` открывает ветку боя **только в тестовом пакете** (в оригинале она обязательна для Fight), затем сравнивает здоровье зомби и контрольного зомби рядом с обычной приручённой кошкой. Игровой тест ещё нужно прогнать.
* Выбор `дерево` в WheelPick создаёт заказ, сразу ища дерево в радиусе 10 блоков от Бори; оригинал сначала проверяет условия, инструмент и затем ищет дерево в задаче. Проверка защиты консервативно отказывает возле любых отмеченных блоков игрока и внутри любых построек генерации; ульи ищутся по тегу. TODO(Fork): отмечать выращенные игроком деревья: сейчас признак выращивания недоступен, поэтому разрешение владельца на них не запрашивается. При неизвестной информации о загруженности, постройке или улье дерево не выбирается.
* Рубка выбранного и записанного в `Дрова.treeLogs` дерева исполняется на серверном тике только для загруженного Бори рядом с подключённым владельцем. Временный путь использует Navigation кошки, проверку расстояния вместо луча и ломает блоки снизу по сохранённому списку; дроп остаётся на земле, износ инструмента и зачарование Efficiency пока не применяются. TODO(Fork): точное перемещение и проверка видимости, подбор дропа и износ. Таймер сбрасывается при выгрузке; сам заказ сохраняется. `mcfriend_wood_chopped` печатается в лог по окончании дерева, если Боря срубил хотя бы одно бревно.
* `tools/mcfriend-test.sh` включает в **тестовой копии пакета** команду `mcfriend test_wood`; она вызывает тот же серверный обработчик `дерево`, что и WheelPick. В обычном пакете команда не регистрируется. Тест проверяет маркер в логе, исчезновение всех трёх брёвен и сохранность контрольного дерева.

* При разрушении блоков `level_destroy_block` можно вызвать с `drop=true`; SDK
  не принимает `breaker`, поэтому источник `GameEvent` и `THIS_ENTITY` в
  контексте лута отличаются от оригинала.

### Группа 1 — ограничения и расхождения

* Исходник 1.0.0 `item/ModItems.java` регистрирует ровно девять ID, включая `wand`: классы `item/КиркаХозяйки.java` и `item/Чары.java` — вспомогательные, а не зарегистрированные предметы. Кириллических item ID у оригинала нет; не следует выдумывать два новых ID. SDK `crates/horizon-core/src/identifier.rs` допускает только ASCII в идентификаторе, поэтому кириллические ID невалидны. Предыдущий TSV ошибочно включил эти классы в реестр.
* SDK на пине через `GeneralEntityCategory` допускает только `Misc`: объявления сущностей — **неживые placeholders**, не `CREATURE` и не наследники `Mob`. Их не использовать для игрового сохранения. `EntityTypeBuilder` фиксирует tracking 5 вместо 10 у `borya`. TODO(Fork): `crates/horizon-mod-api/src/parts/entity_types.rs::declare_general_entity`, расширить регистрацию живых типов и корректных tracking/category. Код SDK `hooks/general_entity_tick.rs` описывает только general entities. Движок игнорирует строки атрибутов для неживых Misc-типов, поэтому они больше не регистрируются; поддерживаемые значения выставляются живой кошке при появлении. Атрибуты добычи и все наследованные значения исходного моба не перенесены.
* `SoundEvent` в библиотеке — только именованный дескриптор, а не реестровая запись; `assets/mcfriend/sounds.json` и аудиофайлы отложены до этапа данных. Пин SDK `hooks/sound_events.rs` описывает воспроизведение, не регистрацию звуков; подтверждённый доступный путь — ресурсы по имени.
* Payload codec передаёт ограниченные сырые байты внутри SDK `Vec<u8>` envelope, поэтому канал не совместим напрямую с Fabric. Отправка и приём колеса подключены, но сервер разрешает только следование владельцу; другие команды и выбор кровати не реализованы.
* Шаблон `minecraft:stick` — временная основа для всех девяти предметов; дальнейшие группы обязаны заменить неподходящие компоненты и добавить поведение/ресурсы. До переноса данных проверка вида и функциональности невозможна.

### Группа 2 — тело `minecraft:cat`

* **Fork, `docs/fork-plan.md` п. 12:** тело Бори — ванильная кошка, не `mcfriend:borya`. Метка — именно persistent/synced attachment, проверка без создания значения; custom ID остаётся зарегистрированным как прежний неживой placeholder. Vanilla кошка имеет свои размеры, физику, анимацию и поведение. Атрибуты max health 20, speed 0,27738461538461534 и step height 0,6 выставляются отдельно; отказ движения логируется. Замена тела может потребовать миграции сохранённых миров.
* Регистрация `EntityPart` относится ко **всем** кошкам, но goal ограничен меткой. SDK `crates/horizon-mod-vocab/src/entity/goals.rs::GoalRegistrar::add_goal` только добавляет goal и не удаляет vanilla goals; TODO(Fork): выборочное удаление целей в селекторах конкретного помеченного экземпляра. Приоритет 0 не гарантирует точную замену кошачьего AI.
* Старт рядом с игроком использует его точную позицию, не `Spots.near`; не перенесены начальные предметы, приветствие, проверка `Уход.ушёл`, удержание чанков `OwnLoading`, повторная загрузка, полная логика тиков и миграция старых сохранений. Первое решение записывается до спавна как в 1.0.0; отказ создания или настройки кошки не вызывает повторную попытку.
* Данные tracker организованы как один saved/synced compound библиотеки `attachments`, а не Java `DataTracker` с отдельными пакетами. Субсистемы пока не обновляют соответствующие поля. Тики лица, диалогов, состояния сознания, задач и реакции на урон ещё не портированы; импорт NBT и обработка optional полей/таймеров требуют следующих групп.
* `ALLOW_DEATH` не может полностью проверить damage tag `bypasses_invulnerability` через библиотечный `mod/src/damage.rs`: whitelist `/kill` и void не учитывает другие или добавленные datapack'ом типы. TODO(Library): запрос принадлежности damage type к tag. Также непрямую магию зелий/облака и остальные эффекты урона необходимо перенести после доступа к источнику на `LevelRandomHost`; игровые проверки не проводились.
* Рендер не подменён: `hooks/register_entity_renderers.rs` регистрирует renderer **на весь тип**, а `hooks/render_living_pre.rs` позволяет рисовать и отменить модель, но render state не содержит synced attachment/доступа к Host для проверки метки. Замена renderer всех кошек опасна; TODO(Fork): `crates/horizon-mod-vocab/src/hooks/render_living_pre.rs::render_living_pre` — дать per-entity synced attachment в render context, затем Library-адаптер `mod/src/client.rs`. В `assets/mcfriend/models/` оригинала только item JSON; тело создаётся Java-моделью, перевод модели/текстур остаётся этапу клиента.

### Группа 4 — ограничения

* `Placed`: SDK `entity_place` запускается до записи, поэтому сохраняется кандидат игрока, а отметка фиксируется на `level_tick_post`, только если состояние на месте совпадает. Это приближение не охватывает второй блок кровати/двери, промежуточные изменения в том же тике, рост деревьев, жидкости и неигровые изменения, отслеживавшиеся миксинами оригинала. TODO(Fork): `crates/horizon-mod-vocab/src/hooks/entity_place.rs::entity_place` — границы успешного `BlockItem.useOn` и полный список фактических изменений; `hooks/block_changed.rs::block_changed` имеет только read-only host.
* `OwnLoading` записывает последний чанк помеченной кошки через `saved.rs`, но пробуждение и удержание чанков не реализованы. `HomeMemory` хранится в NBT сущности: codec представлен, но определение дома и игровые действия ещё не подключены. Ledger `Chops` пока фиксирует только события overworld; оригинал складывает события других измерений в сохранение overworld.
* TODO(Fork): `crates/horizon-mod-vocab/src/host/living.rs::living_start_sleeping` и `living_set_sleeping_pos` отказывают обычным мобам. Серверный сон на заранее назначенной кровати обходит это через `Sitting` кошки и сохраняемую `hcaSleepingPos`: визуально Боря **сидит**, а не лежит; настоящую занятость кровати и vanilla `isSleeping` это не устанавливает. Утром или при обнаружении сломанной/занятой кровати флаг и `Sitting` сбрасываются. `tools/mcfriend-test.sh` пока назначает кровать тестовой командой `mcfriend test_bed`, проверяет сон/пробуждение, уступание через `interact` и приручённую контрольную кошку.
* Сон/освобождение кровати и `ДелаетВещи.щелчок` возвращают PASS; bed sync, hostile tick и Wand пока заглушки. Тик разговоров подключён отдельно, но реплики и игровые действия остаются неполными. Presence использует оценку ночи по времени суток; межмировые случаи требуют игровой проверки.
* Серверные payload выполняются в SDK-envelope и не совместимы напрямую с Fabric. Кадр `PlacedMarks` ограничен 511 точками; home-зоны ещё не вычисляются. Клиентский `wheel_show` подключён, но дерево навыков и лицо не синхронизируются и не работают в полном объёме.

## Ручная проверка

Игровой прогон выполняется пользователем на ноутбуке; его результаты ещё не получены. Проверить создание и сохранение Бори после перезапуска, навигацию и препятствия, добычу/стройку/драку, вход/выход, события use/break, передачу payload, колесо и экраны, анимацию и звук.

## Итог

Порт частичный: следование и часть серверной/клиентской инфраструктуры подключены; рубка, сон, драка и шахта в игровом цикле ещё не реализованы. В декомпиляции 1.0.0 каталог `build/` отсутствует, поэтому отдельный перенос `build/*` пропущен; это не означает, что `place/*` уже перенесён.

### Группа 5a: ядро задач

`tasks.rs` переносит выбор по убыванию rank, удержание против rank < 60, завершение и пропуск только что завершённой задачи, прерывание, 600 тиков паузы при возвращённой ошибке. Первый адаптер Follow подключён к помеченной кошке через `Goal`; полный исходный Follow не перенесён. Недостающие задачи и `ordered`/`fleeing`/`выбирается`, уведомления bubble и восстановление после Rust panic остаются TODO; обработка `Result` не эквивалентна Java RuntimeException. Тесты ядра запускаются отдельно через `rustc --test`.

### Группа 5a: wood

`wood.rs`: перенесены части `Axes`, модель `Trees`, история `Chops` и контейнер `Request`. WheelPick создаёт заказ для ближайшего безопасного дерева; серверный исполнитель обрабатывает шаги `ИДТИ` и `РУБИТЬ`. Ограничения исполнителя перечислены в разделе «Обходы».

### Группа 5a: движение

`movement.rs` переносит структуры `Move`, все виды шагов и `Route` (объединение, позиции, стоимость и причины остановки), но маршрутизатор `Router`, `Moves`, прыжки, лестницы, проверка препятствий и выполнение ломания/установки не реализованы. Каркас Follow по-прежнему обращается к SDK `FollowOwnerGoal`, не к этим маршрутам. TODO(Fork): достоверные collision snapshots, управление путём и защита от вытеснения желаний vanilla AI; TODO(Library): интерфейс проверяемого ломания блоков с сохранением Placed и дропов.

### Группа 5a: дом

`home.rs` переносит подтверждение дома двумя наблюдениями, подсчёт последовательных ночей и формулу вероятности/порогов `HomeGuess`; `home_zones.rs` переносит группировку поставленных блоков и объединение выпуклых зон. `home_guess.rs` подключает серверный поиск кандидатов и сохранение дома с ограничениями, перечисленными выше; это не полная реализация `home/*`.

### Группа 5a: nodes

`nodes.rs`: виды узлов, Step, статическая проверка и исполнитель TreeTask: entry/walk, стек вызовов, предел 256 шагов, повторный запуск action и stop. Builder с диагностикой дубликатов, игровые Action/Question и конкретные деревья не реализованы и к планировщику не подключены.

### Группа 5a: тики планировщика

SDK Goal помеченной кошки теперь активен и вызывает планировщик каждый тик, включая периоды без движения; обычные кошки отфильтрованы по attachment. Пока единственная задача — адаптер FollowOwnerGoal, поэтому это не полный реестр задач и не исходный Router. Goal удерживает MOVE/LOOK для Бори; вытеснение и прочие vanilla цели требуют игровой проверки.
<!-- Integration checkpoint: server modules are registered, but registration is
not equivalent to gameplay parity. Talk text/buttons, most item actions, meter
attachment/ticks, and task-specific skill calls are still unimplemented. The
conversation tick has exactly one END_SERVER_TICK listener in talk::register.
CI must verify the combined SDK build; isolated rustc checks use API shims. -->
<!-- Client checkpoint: wheel/skills screens, face module, key mappings and
wheel_show receiver are registered. WheelAsk/WheelPick currently support only
follow/stop for the nearby marked owner's cat; bed targeting and all other
wheel actions are unimplemented. Skill synchronization/purchases, face rendering
and the original visual effects remain incomplete. The assets' faces.json is empty. -->
<!-- Wood WIP: player log breaks with nearby non-persistent leaves are now
recorded in a bounded persistent Chops ledger in the overworld. The original
also records breaks in other dimensions in the overworld ledger; that case is
not yet wired. This is observation only: Wood tasks, navigation, safe breaking,
drop collection, skill awards and speech are not yet implemented. -->
<!-- Home WIP: HomeMemory now reads and writes original home geometry, stage,
owner and night fields; new Borya state uses this serializer. HomeGuess,
bed assignment, sleeping and actual return-home navigation remain unconnected. -->
<!-- Combat WIP: combat.rs has the Enemies sight/hearing memory and nearest
visible-target selection. It is not connected to game entities: Fear, Threat,
Foe, hostile spawning, attacks, fleeing and skill awards remain unimplemented. -->
<!-- Mine WIP: mine.rs tracks СвояШахта staircase feet, floor and owned
three-block spaces. It is not connected to a task, world, persistence or
skill system; digging and ЗлойВШахте are not implemented. -->
<!-- Build package check: /root/work/incoming/borya-dec/net/donila/friend/build
does not exist in the supplied 1.0.0 decompilation. Per request, blueprint
build/* is skipped; existing place/* classes are not thereby implemented. -->

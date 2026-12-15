# Порт мода Pawbound Companions (borya_colors)

Оригинал: Pawbound Companions 1.0.0 (Fabric), mod id `borya_colors`, автор не указан. Аддон к «Боре» (mcfriend 1.0.0). Источник: декомпиляция jar `/root/work/incoming/pawbound-dec`; лицензия в jar не указана, текст лицензии отсутствует — до выяснения прав ресурсы и код не распространять. Порт опирается на порт Бори `examples/ports/mcfriend` и его решение «тело Бори = `minecraft:cat` с меткой `mcfriend:borya`». Пин движка: `83fb8bb8165b996689d031a7b962da7b6cabf180`.

Аддон не создаёт своего моба: он расширяет Борю (цвет, имя, диалоги, социальные игры) и подменяет методы мода-базы миксинами. Поэтому объём порта — в основном данные и вызовы в уже перенесённые части `examples/ports/mcfriend`, а не новое игровое содержимое.

## Инвентаризация

42 top-level класса (внутренние не считаются). Строки — по `/root/work/incoming/inv/pawbound.tsv`; колонки те же. Статус отражает реализованное поведение, а не факт компиляции: `full` — перенос без известных недостающих возможностей, `partial` — существенная часть реализована с ограничениями, `none` — поведение не подключено. Игровая проверка ещё не проводилась.

### ru/boryacolors

| Класс | Что делает | Ключевые Java/MC API (yarn) | Раздел api-index.md | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `BoryaColors` | Инициализация мода: взаимодействие, имя и покраска красителем | ModInitializer, UseEntityCallback, ActionResult, DyeColor, ItemStack/DataComponentTypes (`item_name`), `Items.NAME_TAG`, ServerPlayerEntity, `Level.playSound`/SimpleSoundInstance | `fabric::UseEntityCallback / forge::PlayerInteractEvent::EntityInteract`; `items::{Item,Properties}`; `world::Level::play_sound` | partial | Инициатор определяется эвристикой; SDK трактует FAIL как fall-through, нет client prediction и звуков оригинала. |
| `ColorState` | Интерфейс состояния покраски (цвет/старт) | — | нет | partial | Серверное состояние и reveal перенесены; клиентская перекраска и preview отсутствуют. |
| `DyeRemarks` | Реплики Бори о новой покраске | Bubble/Lines (мод), BoryaEntity, Dialogue (мод) | нет (логика) | partial | Выбор реплики реализован; очередь и мимика Bubble мода-базы недоступны. |

### ru/boryacolors/client

| Класс | Что делает | Ключевые Java/MC API (yarn) | Раздел api-index.md | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `BoryaColorsClient` | Клиент: reload ресурсов, тик частиц покраски | ClientModInitializer, ResourceManagerHelper/SimpleSynchronousResourceReloadListener, ClientTickEvents, MinecraftClient, `ParticleManager.addParticle`/ParticleTypes, Random | `Reload: AddReloadListenerEvent` (api-gaps); `fabric::ClientTickEvents::*`; `fabric::ParticleFactoryRegistry` | partial | Адаптер клиентского reload-listener не написан; local spawn не гарантированно видим; нет world access в particle ticks |
| `BuddyClient` | Клиент: пакеты окна имени и тик | NamingScreen, `ClientPlayNetworking.registerGlobalReceiver`, ClientTickEvents, ClientPlayConnectionEvents, CustomPayload | `fabric::PayloadTypeRegistry / register_global_receiver`; `fabric::ClientTickEvents::*` | partial | Receiver отдельно от типа до install; контекст без Java sender/handler |
| `ColorMotion` | Загрузка Blockbench-анимации покраски из ресурсов | ResourceManager (reload), Gson JsonArray, `ModelPart.rotate` (pitch/yaw/roll) | `Reload` (api-gaps); `fabric::EntityRendererRegistry / EntityModelLayerRegistry` | none | Нет подключённого проигрывателя и точки изменения позы рендерера; TODO(Fork), `src/client/render_gaps.rs`. |
| `ColorTextures` | Генерирует пёстрые текстуры Бори по цветам | `NativeImage.read`/register, TextureManager (`registerTexture`/`close`), `DyeColor.getSignColor`, Identifier, `MinecraftClient.getResourceManager` | нет строки | none | Нет обвязки клиентских текстур/NativeImage и dynamic texture ids; при неудаче — откат к оригиналу |
| `NamingScreen` | Экран ввода имени компаньона | Screen, EditBoxWidget/TextFieldWidget, ButtonWidget, DrawContext, Text/translatable, `ClientPlayNetworking.send`, language code | `screens::Screen / ButtonBuilder / EditBox`; `gui::GuiGraphics`; `fabric::ClientPlayNetworking` | partial | Init/focus limit; per-screen события глобальные; send требует hosts |
| `NativeDialogueHud` | Реплики двух Бори в зоне чата | DrawContext, TextRenderer/OrderedText, BubbleHud (мод), GuiTexts (миксин мода), ChatHud accessor (`visibleMessages`/`getLineHeight`), MinecraftClient | нет (зависит от миксинов) | partial | `src/client/dialogue_hud.rs`: два ближайших говорящих; фиксированная позиция может перекрывать чат, нет доступа к ChatHud/таймерам мода-базы. |
| `OriginalCaptions` | Перевод реплик Бори на язык клиента (gzip-каталоги + шаблоны) | Gson, GZIPInputStream, MessageDigest/HexFormat, `FabricLoader.getConfigDir`, Files/Path, Lines (мод), Identifier | `mod/src/loader.rs` (`get_config_dir`) | partial | Прямой SHA-256 lookup и пользовательские переопределения работают на уровне кода; шаблоны требуют каталога Lines мода-базы, wheel-подмена не подключена. |
| `SkillMenuAppearance` | Выбор активного Бори и его цвета для меню навыков | MinecraftClient, ClientPlayerEntity, `Entity.getSquaredDistanceTo`, Companion/ColorState (мод-BoryaEntity) | нет (логика на клиентских данных) | partial | Выбор и цвет реализованы в `src/client/appearance.rs`; экран/иконки навыков мода-базы их пока не используют. |
| `SocialMotion` | Загрузка социальных анимаций из ресурсов | ResourceManager (reload), Gson, `ModelPart.rotate` | `Reload` (api-gaps); EntityModelLayerRegistry | none | Нет подключённого проигрывателя и хука позы; TODO(Fork), `src/client/render_gaps.rs`. |

### ru/boryacolors/companions

| Класс | Что делает | Ключевые Java/MC API (yarn) | Раздел api-index.md | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `Action` | Перечень социальных действий и длительностей | — | нет | full | — |
| `BuddyCommands` | Команды `/buddy name, recall, play, reload` | CommandRegistrationCallback, Brigadier LiteralArgumentBuilder/StringArgumentType.greedyString, ServerCommandSource, Text/translatable, BoryaEntity (мод) | `fabric::CommandRegistrationCallback / forge::RegisterCommandsEvent` | partial | Команды и greedy `name:text` зарегистрированы через SDK; поведение зависит от неполных manager/social и ещё не проверено в игре. |
| `BuddyPackets` | Регистрация пакетов имя/статус имени | `PayloadTypeRegistry.playS2C/playC2S`, CustomPayload, PacketCodec/RegistryByteBuf, Identifier | `fabric::PayloadTypeRegistry / register_global_receiver`; `network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}` | partial | Тип и приёмник регистрируются раздельно до install; envelope 4096 байт; не Java payload registration |
| `Companion` | Интерфейс компаньона (владелец, действие, друзья) | — | нет | partial | Данные attachment реализованы; защитные и базовые подсистемы Бори не подключены полностью. |
| `CompanionManager` | Жизненный цикл компаньона: спавн, имя, промпты, тик | ServerLifecycleEvents, `ServerEntityEvents.ENTITY_LOAD/UNLOAD`, ServerPlayConnectionEvents, ServerEntityWorldChangeEvents, ServerTickEvents, ServerPlayNetworking, `EntityType.create`, `World.getEntitiesOfClass`, `addFreshEntity`, PersistentState, BoryaEntity/ModEntities (мод) | `fabric::ServerLifecycleEvents` (api-gaps); `fabric::ServerEntityEvents`; `fabric::ServerTickEvents`; `world::Level::get_entities`; `entity_types` | partial | Есть спавн кошки, снимок, имя и тик; нет координации спавна mcfriend, защиты и гарантированного сохранения между измерениями. |
| `CompanionStore` | Мировое сохранение компаньонов (PersistentState) | PersistentState, PersistentState.Type, NbtCompound/NbtList, `MinecraftServer.getWorld`/overworld | `fabric::PersistentState / forge::SavedData` | partial | Attachment на current level; set_dirty пишет snapshot, не live object |
| `Dialogue` | Загрузка диалогов по локалям и вывод реплик в пузырь | Gson/TypeToken, Files/Path, `FabricLoader.getConfigDir`, Lines/Bubble/Eyes (мод), BoryaEntity, DyeColor | `mod/src/loader.rs`; `entity_data` (косвенно) | partial | Каталоги/переопределения и tracked.SAYS реализованы; серверная локаль, очередь и мимика оригинала недоступны. |
| `Names` | Нормализация и валидация имён | Normalizer NFKC | нет | full | — |
| `OwnerContext` | ThreadLocal текущего владельца (для миксинов) | — | нет | full | — |
| `SocialEngine` | Игры двух Бори: встреча, прятки, догонялки, танец | MinecraftServer, ServerWorld, RaycastContext/BlockHitResult, spawnParticles, `entity.teleport`/`setPosition`, BoryaEntity/Task (мод) | `world::Level::send_particles`; `worldgen::ServerPlayer::teleport_to` | partial | Игры и частицы перенесены; движение и проверка задач заменены приближениями и не проверены в игре. |
| `SocialTask` | Задача «играет с друзьями» в Task-системе Бори | Task/BoryaEntity (мод) | нет (логика) | partial | Адаптер есть, но в реестр Task мода-базы не установлен; используется серверный тик. |

### ru/boryacolors/mixin

| Класс | Что делает | Ключевые Java/MC API (yarn) | Раздел api-index.md | Статус | Чего не хватает |
|---|---|---|---|---|---|
| `BoryaEntityMixin` | Добавляет цвет/таймер покраски в BoryaEntity | `@Mixin BoryaEntity`; `@Inject initDataTracker/tick/readCustomDataFromNbt/writeCustomDataToNbt`; SynchedEntityData/TrackedData, NbtCompound, `Level.playLevelEvent` | `entity_data::SynchedEntityData / entity_nbt::AdditionalSaveData`; `api-gaps @Mixin` | partial | `defineId` не участвует в vanilla наследовании; NBT root callbacks внутри сериализации (attachment codec — только поддерево). Зависит от порта Бори: BoryaEntity |
| `BoryaModelMixin` | Поворачивает части модели по анимации в BoryaModel | `@Mixin net.donila.friend.client.BoryaModel`; `@Inject setupAnim` HEAD/TAIL; EntityModel/ModelPart поля, MathHelper | нет (api-gaps @Mixin); EntityModelLayerRegistry | none | Нет общего Mixin-эквивалента; запись полей ModelPart вне api-index. Зависит от порта Бори: BoryaModel |
| `ChatHudAccessor` | Доступ к `visibleMessages`/`getLineHeight` чата | `@Accessor/@Invoker ChatHud`, ChatLine | нет (api-gaps @Mixin) | none | Нет общего Mixin-эквивалента; нужен форк-хук или API чата. Цель — ванильный класс |
| `CompanionEntityMixin` | Реализует Companion в BoryaEntity: владелец, действие, защита | `@Mixin BoryaEntity`; MixinExtras `@WrapMethod tick`; `@Inject initDataTracker/damage/read/write`; `@Desc ждётОтвета`; regex `^неВСвоёмМире$`; SynchedEntityData, NbtCompound, DamageSource, Eyes/BoryaProgress/FightProgress/Wheel (мод) | `entity_data`; `LivingDeathEvent/LivingDamageEvent` (api-gaps table); `api-gaps @Mixin` | partial | Damage-cancel ограничен pre/post с limited host; `defineId`/`onSyncedDataUpdated` отсутствуют. Зависит от порта Бори: BoryaEntity |
| `EntityMovementMixin` | Замораживает движение при покраске/ожидании имени | `@Mixin Entity (class_1297)`; `@ModifyVariable move(MovementType, Vec3d)` argsOnly; CompanionManager (мод) | нет (api-gaps @Mixin) | none | Нет хука в `Entity.move`; нужен форк. Цель — ванильный класс |
| `NamingProtectionMixin` | Защищает игрока от урона до имени | `@Mixin ServerPlayerEntity (class_3222)`; `@Inject damage` HEAD cancellable; DamageSource | нет (api-gaps @Mixin) | none | Damage-cancel в Java-классе через миксин; нет общего эквивалента. Цель — ванильный класс |
| `NativeDialogueHudMixin` | Подменяет `BubbleHud.draw` нативным HUD | `@Mixin net.donila.friend.client.BubbleHud`; `@Inject draw` HEAD cancellable; DrawContext | нет (api-gaps @Mixin) | partial | Свой HUD подключён; отмена чужого `BubbleHud.draw` и согласование режимов пока недоступны. |
| `OriginalAppearanceMixin` | Подменяет появление/вход Бори логикой компаньонов | `@Mixin net.donila.friend.entity.Появление`; `@Inject` regex `^вошёл$^появиться$^первыеДни$`; ServerPlayerEntity, MinecraftServer, CompanionManager | нет (api-gaps @Mixin) | none | Нет эквивалента подмене методов мода. Зависит от порта Бори: Появление |
| `OriginalBubbleLanguageMixin` | Переводит текст пузыря на RETURN | `@Mixin net.donila.friend.talk.Bubble`; `@Desc текст()->String`; `@Shadow MobEntity who`; CallbackInfoReturnable | нет (api-gaps @Mixin) | partial | Прямой перевод по SHA-256 применяется в своём HUD; подстановочные шаблоны и перехват чужого Bubble отсутствуют. |
| `OriginalWheelLanguageMixin` | Переводит подписи колеса действий | `@Mixin net.donila.friend.wheel.WheelShow$Ответ`; `@Desc текст()/почему()`; CallbackInfoReturnable | нет (api-gaps @Mixin) | none | То же. Зависит от порта Бори: WheelShow |
| `OwnerWheelMixin` | Колесо выбирает только своего Бори | `@Mixin net.donila.friend.wheel.Wheel`; `@Inject` regex `^ближний$`; ServerPlayerEntity; CompanionManager | нет (api-gaps @Mixin) | none | То же. Зависит от порта Бори: Wheel |
| `OwnerWorldMixin` | Фильтрует `getPlayers` мира до владельца | `@Mixin ServerWorld (class_3218)`; `@Inject getPlayers()Ljava/util/List;`; OwnerContext ThreadLocal | нет (api-gaps @Mixin) | none | Нет хука фильтрации игроков мира. Цель — ванильный класс |
| `SkillArtMixin` | Перекрашивает скин значка навыка под цвет Бори | `@Mixin net.donila.friend.client.skills.SkillArt`; `@Inject` regex `^картинка$`; Identifier, DyeColor; SkillPictureAccessor | нет (api-gaps @Mixin) | none | Инъекция в метод мода по имени. Зависит от порта Бори: SkillArt |
| `SkillBranchNameMixin` | Подменяет названия веток навыков | `@Mixin net.donila.friend.client.skills.SkillBranches$Ветка`; `@Shadow id()`; `@Desc название()->String`; Text/translatable; SkillMenuAppearance | нет (api-gaps @Mixin) | none | То же. Зависит от порта Бори: SkillBranches |
| `SkillPictureAccessor` | Доступ к пикселям картинки SkillArt | `@Mixin net.donila.friend.client.skills.SkillArt$Картинка`; `@Accessor p` | нет (api-gaps @Mixin) | none | Аксессор к приватному вложенному классу мода. Зависит от порта Бори: SkillArt |
| `SkillsScreenMixin` | Заголовок меню с именем Бори + копия внешности | `@Mixin net.donila.friend.client.skills.SkillsScreen`; `@Redirect <init>` INVOKE `Text.translatable`; `@Desc свойБоря()->BoryaEntity`; ColorState, SkillMenuAppearance | нет (api-gaps @Mixin) | none | Сам экран навыков мода-базы ещё не подключён; выбрать внешность можно, применить к нему — нет. |
| `SocialTasksMixin` | Добавляет SocialTask в список задач Бори | `@Mixin net.donila.friend.task.Tasks`; `@Shadow @Final List<Task> all`; `@Inject <init>` RETURN; `Task::rank` | нет (api-gaps @Mixin) | none | Инъекция в конструктор мода. Зависит от порта Бори: Tasks |
| `WalkerRendererMixin` | Текстура Ходока по цвету + вращение при покраске | `@Mixin net.donila.friend.client.WalkerRenderer`; `@Inject getTextureLocation` HEAD cancellable / `setupRotations` TAIL; Identifier, PoseStack/RotationAxis, ColorMotion/ColorTextures | нет (api-gaps @Mixin); `render_primitives` | none | Инъекция в рендерер мода; matrices относительно неизвестной SDK-позы. Зависит от порта Бори: WalkerRenderer |
| `WheelNoticeLanguageMixin` | Переводит action-bar «Выбрано: …» | `@Mixin InGameHud (class_329)`; `@ModifyVariable setOverlayMessage(Text, boolean)`; Text/translatable | нет (api-gaps @Mixin); `client_fx::set_overlay_message` | none | ModifyVariable в ванильном методе; локальный action bar через show_action_bar без такой фазы. Цель — ванильный класс |

## Миксины: цели и замена

Цели взяты из `pawbound-companions-refmap.json` там, где миксин там есть (8 из 19); для остальных — из декомпиляции и TSV, refmap их не маппит. Цель-класс Бори (`net/donila/friend/*`) в порте mcfriend — это attachment `mcfriend:borya` и его обработчики, а не Java-класс; поэтому «прямой вызов/расширение» означает поле в tracked/saved compound и обычный код в соответствующем модуле, без инъекции.

| Миксин | Цель (refmap / декомпиляция) | Чем заменяется в порте |
|---|---|---|
| `BoryaEntityMixin` | `net/donila/friend/entity/BoryaEntity` — `initDataTracker`, `tick`, `readCustomDataFromNbt`, `writeCustomDataToNbt` (refmap) | `examples/ports/borya_colors/src/borya_colors.rs`: цвет/таймер в attachment и серверный тик. Рендер и звуки пока отсутствуют. |
| `CompanionEntityMixin` | `net/donila/friend/entity/BoryaEntity` — `initDataTracker`, `tick`, `damage`, `readCustomDataFromNbt`, `writeCustomDataToNbt`, `ждётОтвета`, `неВСвоёмМире` (refmap) | `examples/ports/borya_colors/src/companions/companion.rs`: владелец/действие/друзья в attachment; полная защита и интеграция с задачами отсутствуют. |
| `OriginalAppearanceMixin` | `net/donila/friend/entity/Появление` — `вошёл`, `появиться`, `первыеДни` | Не заменён: оба порта могут создавать Борю независимо. Нужна общая точка координации с `mcfriend`; см. «Обходы». |
| `OriginalBubbleLanguageMixin` | `net/donila/friend/talk/Bubble` — `текст()` | Собственный `src/client/dialogue_hud.rs` переводит прямые строки из `tracked.SAYS`; подмены метода чужого Bubble и перевода шаблонов нет. |
| `OriginalWheelLanguageMixin` | `net/donila/friend/wheel/WheelShow$Ответ` — `текст()`, `почему()` | Прямой вызов/расширение (`src/packets.rs` — payload'ы колеса). Колесо в порте mcfriend пока не реализовано; до этого — TODO(port mcfriend). |
| `OwnerWheelMixin` | `net/donila/friend/wheel/Wheel` — `ближний()` | Прямой вызов/расширение (`src/borya.rs` — поиск помеченной кошки владельца, `src/packets.rs` — выбор в payload). TODO(port mcfriend) до появления колеса. |
| `NativeDialogueHudMixin` | `net/donila/friend/client/BubbleHud` — `draw` | Аддон рисует собственный HUD через `fabric::HudRenderCallback`; отмена или согласование чужого `BubbleHud.draw` не реализованы. |
| `BoryaModelMixin` | `net/donila/friend/client/BoryaModel` — `setupAnim` | Прямой вызов/расширение: вращение частей — в модели порта mcfriend, а не отдельной инъекцией. Модель в порте mcfriend не перенесена (только регистрация) — TODO(port mcfriend, `fabric::EntityModelLayerRegistry`). |
| `SkillArtMixin` | `net/donila/friend/client/skills/SkillArt` — `картинка()` | Прямой вызов/расширение (клиентский этап порта mcfriend). Навыки и текстуры не перенесены — TODO(port mcfriend); в api-index нет NativeImage/динамических текстур. |
| `SkillPictureAccessor` | `net/donila/friend/client/skills/SkillArt$Картинка` — поле `p` | Прямой вызов/расширение: внутри своего кода пиксели доступны напрямую, аксессор не нужен. Зависит от `SkillArt` — TODO(port mcfriend). |
| `SkillBranchNameMixin` | `net/donila/friend/client/skills/SkillBranches$Ветка` — `название()` | Прямой вызов/расширение (`src/state.rs`/данные веток). Экран веток не перенесён — TODO(port mcfriend). |
| `SkillsScreenMixin` | `net/donila/friend/client/skills/SkillsScreen` — `<init>`, `свойБоря` (refmap) | Прямой вызов/расширение: заголовок и внешность задаются при открытии своего экрана. Редирект конструктора невоспроизводим; `screens::Screen` — shell без Java-фабрики. TODO(port mcfriend). |
| `SocialTasksMixin` | `net/donila/friend/task/Tasks` — `<init>`, `Task::rank` | `SocialTask` не установлен в реестр мода-базы; временный серверный тик выполняет социальные сессии. TODO(port mcfriend, `mob_ai::Goal`). |
| `WalkerRendererMixin` | `net/donila/friend/client/WalkerRenderer` — `getTextureLocation`, `setupRotations` | Прямой вызов/расширение (`src/borya.rs` — цвет Ходока/Бори в данных, рендер на клиентском этапе порта). Renderer не перенесён — TODO(port mcfriend). |
| `EntityMovementMixin` | `net.minecraft.class_1297 Entity.move` — ванильный класс | TODO(Fork): хука в `Entity.move` нет, `api-gaps @Mixin`. Нужен хук до/после перемещения с возможностью заморозки для помеченной сущности. |
| `NamingProtectionMixin` | `net.minecraft.class_3222 ServerPlayerEntity.damage` — ванильный класс | TODO(Fork): нет pre-damage veto. Ближайшее — `damage::DamageSource` (partial, только тип) и `forge::LivingDeathEvent` (post). `LivingDamageEvent` в api-index отсутствует. |
| `OwnerWorldMixin` | `net.minecraft.class_3218 ServerWorld.getPlayers` — ванильный класс | TODO(Fork): нет хука списка игроков мира. `world::Level::get_entities` (partial) игроков так не фильтрует. |
| `ChatHudAccessor` | `net.minecraft.class_338 ChatHud` — `visibleMessages`, `getLineHeight` (refmap) | TODO(Fork): нет чтения истории чата. `fabric::ServerMessageEvents / ClientReceiveMessageEvents` — pre-delivery, существующие строки не отдаёт. |
| `WheelNoticeLanguageMixin` | `net.minecraft.class_329 InGameHud.setOverlayMessage` — ванильный класс (refmap) | TODO(Fork): `client_fx::set_overlay_message` (partial) только отправляет свой action bar, но не перехватывает чужой. |

## Ресурсы

Всего 14 файлов в `assets/borya_colors` плюс один файл в `assets/mcfriend`. Java-кода ресурсы не требуют, но часть из них — не «ассеты» в обычном смысле, а каталоги переводов, которые парсит `OriginalCaptions`/`Dialogue`.

| Путь | Содержимое | Как переносить |
|---|---|---|
| `dialogue/ru_ru.json`, `uk_ua.json`, `en_us.json` | Данные диалогов: 26 ключей (`first`, `named`, `rejoin`, `meet`, `meet_reply`, `friends`, `invite`, `accept`, `dance_start`, `tag_start`, `tag_caught`, `hide_start`, `hide_found`, `game_end`, `idle`, `rain`, `night`, `recall`, `gift`, `goodbye`, `color`, `other_player`, `fish`, `worry`, `dye_general`, `dye_color`), значения — массивы строк с подстановками `{name}`. | Данные: переносить как есть в `assets/borya_colors/dialogue/`, читать при загрузке данных; в порте — чистая структура + выбор строки. Локаль выбирается по языку клиента, отсутствующая — падение на `en_us`. |
| `native_dialogue/en_us.json.gz`, `uk_ua.json.gz` | Переводы субтитров Бори: 8120 пар «sha256 исходной русской строки → перевод» (английский, украинский). | `tools/pawbound-unpack-captions.py` раскрывает gzip рядом с оригиналами в `assets/borya_colors/`; `original_captions.rs` ищет SHA-256 от исходной строки. Шаблоны пока не подключены. |
| `native_ui/en_us.json.gz`, `uk_ua.json.gz` | 122 пары «sha256 строки → перевод» для UI-реплик («Fight.», «Bori's not here.» и т. п.). | Раскрываются тем же скриптом; lookup реализован, но интерфейс wheel мода-базы пока его не вызывает. |
| `lang/en_us.json`, `ru_ru.json`, `uk_ua.json` | Обычные ключи локализации `borya_colors.*` (26 ключей): `wheel.waiting`, `skill_points`, `skills`, `naming.title/input/example` и др.; `%s`/`%1$s`. | Обычные lang-файлы в `assets/borya_colors/lang/`; ключи сохранить, формат `%s` совместим с SDK-локализацией. |
| `animations/dye_spin.json` | Одна анимация покраски: поля `animation`, `fps`, `length`, `smoke_burst_tick`, `reveal_tick`. | Данные: переносить как JSON, интерпретировать чистым кодом (`ColorMotion`); кадры — вращения частей. |
| `animations/social.json` | Социальные анимации: карта действий (`intro` и др.) → массив кадров, каждый кадр — позы `root/head/body/right_arm/left_arm/right_leg/left_leg` в радианах. | Данные: переносить как JSON, применять к модели в клиентском этапе (`SocialMotion`); расчёт — чистые функции, без рендера. |
| `pawbound.png` | Иконка мода 2101 байт. | Копировать в `assets/borya_colors/`, указать в `fabric.mod.json`-аналоге/`horizon-mod.toml`. |
| `assets/mcfriend/lang/uk_ua.json` | Украинская локаль Бори, положенная аддоном поверх базового мода. | Слить с `assets/mcfriend/lang/uk_ua.json` порта mcfriend (проверить, не перекрывает ли существующие ключи) или перенести как отдельный слой, если SDK не допускает двух источников. |

## План переноса

1. Данные и локали: `dialogue/*`, `lang/*`, gzip-каталоги, анимации; чистые парсеры + тесты на ключи SHA-256 и подстановки.
2. Модель состояния: цвет/таймер/владелец/действие/друзья как поля attachment `mcfriend:borya`; серверные команды `/buddy` и пакеты имени.
3. Социальные игры и `SocialTask` — после переноса системы задач Бори; рейкаст и телепорт — через `world::Level`/`worldgen`.
4. Клиент: экран имени, HUD реплик, частицы покраски, текстуры по цвету, анимации — по мере готовности клиентского этапа порта mcfriend.
5. Миксины: всё, что целится в ванильные классы, — только после форк-хуков; до этого поведение выключено.

## Прямые соответствия

* `companions/store.rs` использует `SavedData`, `dialogue_assets.rs` загружает встроенные каталоги и пользовательские файлы, `buddy_packets.rs` регистрирует оба направления с ограничениями строк, команды идут через SDK command hooks.
* `client/naming.rs` подключает `screens::Screen`, виджеты и обмен именем; `client/dialogue_hud.rs` рисует до двух ближайших говорящих, `client/appearance.rs` выбирает внешность. `client/original_captions.rs` использует SHA-256 и раскрытые gzip-каталоги.
* `CompanionStore` → `fabric::PersistentState`/`forge::SavedData` (`mod/src/saved.rs`), ключ мира; снимок, не live-объект.
* `BuddyPackets` → типизированные payload'ы `mod/src/fabric/networking.rs`; ID `borya_colors:*` сохранить, обработчики — в `src/packets.rs` порта.
* `Names` → чистый NFKC-нормализатор, переносится без API.
* `Action`, `Names` и `OwnerContext` → чистая логика; `ColorState`, `Companion`, `DyeRemarks`, `SkillMenuAppearance` и `SocialTask` используют доступные данные, но ещё зависят от неперенесённых частей Бори.
* `Dialogue` → загрузка JSON из ресурсов + выбор строки; замена `FabricLoader.getConfigDir` на ресурсный путь, config-dir оставить только для пользовательских переопределений.
* Серверные события: рабочий образец `examples/ports/mcfriend/src/events.rs` регистрирует `ServerLifecycleEvents`, `ServerTickEvents` и `ServerPlayConnectionEvents` через библиотечные события, а не методы `Registrar::hook_*`.
* Пакеты: `buddy_packets.rs` использует экземпляр `PayloadTypeRegistry`, `PayloadType`, `FriendlyByteBuf`, `StreamCodec::new` и `install`, как рабочий образец mcfriend.

## Обходы

* **Тестовый harness.** TODO(Library): `hca_build` — поддержка нескольких `HCA_MOD_DIR`. До этого `tools/pawbound-test.sh` использует локальную копию сборки для `horizon_core_api`, `mcfriend` и `borya_colors`; `tools/lib/harness.sh` не изменён.
* **Неполная интеграция.** Экран имени и собственный HUD реализованы, но в игре не проверены. Очередь/мимика Bubble и интеграция `SocialTask` с системой задач mcfriend отсутствуют; временный серверный тик выполняет социальные сессии. Не считать это полным игровым портом.
* **Хранение и перемещения.** `SavedData` доступен только в текущем измерении, а не гарантированно в overworld; точная проверка полной верхней грани и часть оригинальной логики навигации ещё требуют API. При смене измерения необходима отдельная игровая проверка сохранения снимка и целостности компаньона.
* **Появление Бори.** Исходный `OriginalAppearanceMixin` заменяет логику появления мода-базы; в текущем порте нет общей точки отключения `mcfriend`-спавна. При совместном запуске возможен лишний Боря; необходима интеграция с фабрикой и жизненным циклом мода-базы до игровой эксплуатации.
* **Язык и реплики.** Язык игрока через серверный API не доступен; сервер выбирает `en_us`, а клиентский HUD использует язык клиента для прямого перевода оригинальных реплик. Публикация в `tracked.SAYS` не заменяет очередь и мимику исходной системы Bubble; шаблоны переводов не подключены.
* **Игрок взаимодействия.** `entity_interact` не передаёт инициатора (TODO(Fork): `crates/horizon-mod-vocab/src/hooks/entity_interact.rs::entity_interact`). Порт ищет игроков в том же измерении, прошедших серверную проверку досягаемости и держащих в нужной руке идентичный стек (тип, количество, урон и компоненты). Если кандидат не ровно один, событие пропускается и пишется сообщение в журнал. Это эвристика: единственный подходящий кандидат не доказывает, что именно он инициировал событие; сравнение с владельцем остаётся обязательным.
* **Тело Бори.** Наследуется решение порта mcfriend: `minecraft:cat` + `mcfriend:borya`. Цвет/имя/действие — поля attachment, не `SynchedEntityData`; `BoryaEntityMixin`/`CompanionEntityMixin` не нужны как миксины, но нужен эквивалент `onSyncedDataUpdated` для клиента.
* **Урон до имени.** `NamingProtectionMixin` отменяет урон игроку; в SDK нет pre-damage veto для игрока. До форка защита не реализуется; нельзя подменять её `LivingDeathEvent` — тот срабатывает после смерти и не отменяет урон.
* **Заморозка движения.** `EntityMovementMixin` меняет аргумент `move`. В SDK нет `move`-хука; вариант — не давать цели/навигации двигать помеченную кошку, но это не полная заморозка и не покрывает внешние импульсы.
* **Фильтр игроков мира.** `OwnerWorldMixin` сужает `getPlayers` до владельца. Без форка — фильтровать на стороне вызова (передавать владельца явно), что не поможет чужому коду мода-базы.
* **Чат и action bar.** `ChatHudAccessor` и `WheelNoticeLanguageMixin` требуют чтения/подмены ванильного HUD. `ClientReceiveMessageEvents` — pre-delivery и не даёт истории; `client_fx::set_overlay_message` только пишет свой текст.
* **Рендер и текстуры.** `ColorTextures`, `ColorMotion` и `SocialMotion` не подключены; точные TODO(Fork) для динамических текстур и хуков позы — в `src/client/render_gaps.rs`. Выбранные сущность/цвет пока не применяются в SkillsScreen мода-базы.
* **Мод-база как зависимость.** Шесть миксинов целятся в классы Бори; в порте mcfriend это обычный код, поэтому аддон должен вызывать его функции, а не инжектить. Пока порт mcfriend не содержит соответствующих подсистем (колесо, навыки, задачи, HUD), эти миксины остаются TODO(port mcfriend).
* **Социальные игры.** Сессия хранится один раз и обновляется серверным тиком; нужна игровая проверка остановки, поиска укрытия и обоих участников. Интеграция с системой задач Бори отсутствует; TODO(Library): публичная граница взаимодействия между портами.
* **Лицензия.** Не указана; до выяснения не публиковать код и ресурсы аддона.

## Ручная проверка

Игровой запуск ещё не выполнялся: в текущей среде нет `$HOME/.local/share/ElyHorizon/horizon/sdk`. `bash -n tools/pawbound-test.sh` прошёл; скрипт упаковывает три мода и готовит изолированный мир для проверки `/buddy name|recall|play`, владельца, reveal цвета в attachment и ванильного `CollarColor`. Отсутствие тела Бори теперь считается ошибкой теста. Совместная работа модов будет проверена только при игровом запуске.

Проверены `cargo check --offline --tests` в изолированном проекте, три теста имён/NFKC, стандартные векторы SHA-256 и побайтовое совпадение четырёх раскрытых каталогов с gzip (8120/122 записи на локаль). Это проверка компиляции и чистой логики, не игровой тест; полный `cargo test` в прежнем прогоне превысил лимит 10 минут при сборке SDK.

На доступном клиенте отдельно проверить: ввод/предложения/Enter и отключение после подтверждения имени; два говорящих рядом с открытым чатом; цвета и анимации; прямые и шаблонные переводы трёх локалей; сохранение после перезапуска/смены мира; `/buddy name|recall|play|reload`; отсутствие второго Бори при совместном запуске с mcfriend и поведение ванильной кошки.

## Итог

Из **42** классов: **3 full, 21 partial, 18 none** по таблице выше; это оценка реализации, не подтверждение работы в игре. Сборка и чистая логика проверены, экран имени и HUD добавлены, но клиент и совместный запуск с mcfriend не тестировались. Главные ограничения: ванильные миксины (движение, урон игроку, `getPlayers`, ChatHud, action bar) требуют **Fork**; динамические текстуры и анимации не подключены, колесо/навыки/задачи Бори и шаблонные переводы требуют **Fork/Library/port mcfriend**. Возможны второй Боря и потеря состояния при смене измерения; до устранения и проверки не использовать как готовый порт. Лицензия не определена.

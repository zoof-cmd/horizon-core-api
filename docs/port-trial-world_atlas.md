# Пробный native-перенос: World Atlas

Источник: [publicusr/atlas](https://github.com/publicusr/atlas/tree/4ae6942c424c89d5134f4dc145a5107fb2b433d9), закреплённая ревизия `4ae6942c424c89d5134f4dc145a5107fb2b433d9`, World Atlas 0.4.1, лицензия MIT (`LICENSE`, Copyright (c) 2026 publicusr).

Это **не Java-порт**: в исходнике 0 Java-файлов, `atlas` уже является клиентским Rust/WASM-модом Horizon через `mod_api`, а `atlas-explore` — отдельный crate. Задача — перенести существующий WASM-мod и crate `atlas-explore` в native-пакет на Horizon `83fb8bb8165b996689d031a7b962da7b6cabf180` (`nightly-2026-12-13-83fb8bb`). Исходный `atlas/Cargo.toml` закрепляет более ранний SDK `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`; `horizon-mod.toml` объявляет `api = "0.2"`, `side = "client"` и `capabilities = ["registries"]`.

Это предкодовая инвентаризация. **Прямой SDK без адаптера** означает, что файл уже использует `mod_api` и не требует Java-shaped Core API. **Pure Rust** означает, что игровой API и адаптер не нужны. Оценки «полное/частичное» для Java-классов здесь не применяются; ближайшие адаптеры в `docs/api-index.md` преимущественно частичные и не должны заменять прямой SDK без необходимости.

## Инвентаризация `atlas/src` — 20 файлов

| Файл | Назначение | Используемые `mod_api` / API | Соответствие Core API | Основное ограничение |
|---|---|---|---|---|
| `bubble.rs` | Панель создания/редактирования waypoint, координаты, цвет, иконка и действия. | `ClientHost`, `DrawContext`, `Flow`; `modifiers`, `mod_key`, сохранение через `State`. | Прямой SDK без адаптера. | Собственный mod-screen UI, не Java `Screen`; временный `Waypoint::id` существует только в процессе. |
| `compass.rs` | Компас, маркеры waypoint и подпись отслеживаемой точки. | `DrawContext`, `GuiDraw`, `PoseOp`, `Text`. | Прямой SDK без адаптера. | Перекрывающиеся маркеры отбрасываются; для boss bar нужен отдельный hook смещения. |
| `explore.rs` | Сетка, slime chunks, структуры, фильтр seed и server-side проверка кандидатов. | `ClientHost`, `ServerHost`, `ServerTickEvent`, `ConfigPath`, `DrawContext`, `LevelRef`; crate `atlas-explore`. | Прямой SDK без адаптера. | На внешнем сервере seed вводится вручную; биом не проверяется, stronghold приблизителен; только integrated server + loaded chunks. |
| `export.rs` | Покадровый экспорт показанного слоя карты в PNG. | `ClientHost`, `ConfigPath`, `DATA_FILE_MAX`, `data_files`; `render`, `png`. | Прямой SDK без адаптера. | До 40 регионов в ширину, 8192 px по стороне и менее 64 MiB; смена слоя отменяет экспорт. |
| `faces.rs` | Таблица 92 лиц существ и имена sprite для радара/иконок. | Данные связаны с `radar.json` и `DrawContext` в других файлах. | Pure Rust + ресурсы; адаптер не нужен. | Только vanilla-таблица 26.3; неизвестный моб получает dot, игрок — default face, не его skin. |
| `gfx.rs` | Общие примитивы панелей, маркеров, стрелок и текста. | `DrawContext`: `fill`, `fill_gradient`, `quad`, `sprite`, `text`. | Прямой SDK без адаптера. | Низкоуровневый immediate GUI; Core `gui::GuiGraphics` имеет лишь частичное другое соответствие. |
| `icons.rs` | Формы, item/mob-иконки, кэш и picker с поиск/прокруткой. | `ClientHost`, `DrawContext`, `Identifier`, `ItemKey`, `ItemStack`, `GuiDraw`; `item_key(s)`, `hover_name`, `translate`. | Прямой SDK без адаптера. | Неизвестная иконка заменяется diamond; item keys и имена загружаются порциями по кадрам. |
| `lib.rs` | Корневое состояние, настройки, регистрация, жизненный цикл, сохранение и все hooks. | `#[mod_api::horizon_mod]`, `Hooks`, `ClientHost`, `ServerHost`, `HostSide`, `Registrar`, события, key/settings, `ConfigPath`, `Text`, `WorldQuad`. | Прямой SDK без адаптера. | 24 hooks перечислены ниже; server hooks доступны в integrated server, работа нарезана из-за лимита hook около 100 ms. |
| `mapscreen.rs` | Полноэкранная карта, панели, список waypoint и ввод. | `ClientHost`, `DrawContext`, `Flow`, `Identifier`; settings, `item_key`, `mod_key`. | Прямой SDK без адаптера. | Не готовый screen adapter; до 600 waypoint за кадр и ограниченная coarse mosaic при pan. |
| `mapview.rs` | View, drag/glide/slide/zoom и обновление общего изображения карты. | `ClientHost`: `mod_image`, `millis`, `local_player`; `render`. | Прямой SDK без адаптера. | Один общий `1024×1024` image slot на все моды; во время pan полный upload не выполняется. |
| `minimap.rs` | Minimap, круглое/вращающееся изображение, labels и direction arrow. | `ClientHost`, `Corner`, `DrawContext`, `RenderGuiPostEvent`, `Camera`, `GuiDraw`, `PoseOp`, `Text`; `mod_image`, `camera`. | Прямой SDK без адаптера. | Вращающаяся minimap требует upload при изменении вида; labels не разрешают взаимные перекрытия. |
| `overlays.rs` | Trait для дополнительных marker sets и их настроек. | `ClientHost` в `Overlay::tick`; собственные `Overlay`, `OverlayQuery`, `OverlayMarker`. | Прямой SDK без адаптера. | `registered()` пуст: встроенных generic-overlays нет; Explore подключён отдельно в `explore.rs`. |
| `png.rs` | Самостоятельный PNG RGBA writer с fixed-Huffman deflate. | Игровой API не используется. | Pure Rust. | Только RGBA8, filter 0, без interlace; внешняя библиотека сжатия не используется. |
| `probe.rs` | Диагностические замеры, synthetic input и `probe.log`. | `ClientHost`, `ConfigPath`, `LevelRef`, `LightLayer`; `camera`, `project`, `mod_image`, block/entity reads. | Прямой SDK без адаптера. | В исходнике `TEST = false`; включение добавляет дорогие probes и не является production-путём. |
| `radar.rs` | Сбор и отрисовка ближайших entities как faces/dots/items. | `ClientHost`, `DrawContext`, `EntityTypeKey`, `Identifier`, `ItemKey`, `LevelRef`; `entities_in`, kind/name/position. | Прямой SDK без адаптера. | Только видимые клиенту entities; до 400 blips и 96 icons; id dropped item угадывается по английскому имени. |
| `render.rs` | Преобразование сохранённых колонок в цвета/тени/тint пикселей карты. | Игровой API не используется; работает с `Store`. | Pure Rust. | Зашиты 62 vanilla `MapColor` и три brightness; отсутствующие регионы/северная строка ограничивают штриховку. |
| `scan.rs` | Чтение loaded chunks в surface/cave stores, biome и tint. | `BlockState`, `ClientHost`, `Heightmap`, `HostBlockStates`, `LevelRef`; `client_surface_heights`, `block_tint_color`, `block_state`, `client_biome`. | Прямой SDK без адаптера. | Только client-loaded chunks; surface radius 12, cave 5; лимиты вызовов/времени и приближённый поиск cave opening. |
| `scrollbar.rs` | Геометрия и отрисовка scrollbar списков. | `DrawContext`. | Прямой SDK без адаптера. | Собственный widget без Java focus/narration; корректность зависит от переданных `shown/total`. |
| `store.rs` | Регионы MMR1/MMR2, legend, кэш и файлы карты. | `ConfigFiles`, `ConfigPath`, `ConfigFileError`: `list`, `read`, `write`. | Прямой SDK без адаптера. | `unsafe impl Send/Sync` обоснован однопоточным WASM и требует отдельного аудита для native; до 255 biome/tint entries; broken files не перезаписываются. |
| `waypoints.rs` | Модель waypoint, TSV, команды, sharing, death/temp/portal helpers. | Игровой API не используется. | Pure Rust. | Координаты ограничены, id не сохраняется, portal link только Overworld↔Nether; совместимость со старыми версиями ограничена форматом flags/icon. |

## Инвентаризация `atlas-explore/src` — 7 файлов

| Файл | Назначение | Используемые API | Соответствие Core API | Основное ограничение |
|---|---|---|---|---|
| `grid.rs` | Геометрия границ chunk/region для текущего view. | Только `alloc`; собственные `GridLine`, `LineKind`. | Pure Rust, вне Core API. | При малом масштабе линии пропускаются; это геометрия, не чтение мира. |
| `java_random.rs` | 48-bit Java `Random` и worldgen seeding helpers. | Без зависимостей; собственный `JavaRandom`. | Pure Rust, вне Core API. | Это Rust-реализация алгоритма, не Java-код; biome/worldgen в файл не входят. |
| `lib.rs` | `no_std + alloc` crate root и публичные exports Explore. | `grid`, `java_random`, `slime`, `stronghold`, `structures`, `verify`. | Pure Rust, вне Core API. | Комментарии описывают также старый `find_nearest_structure`-путь; фактический host-вызов находится в `atlas/src/explore.rs`. |
| `slime.rs` | Slime-chunk formula, rectangle и region bitmap. | `JavaRandom`; игровой API отсутствует. | Pure Rust, вне Core API. | Нужен seed; отображение имеет смысл только для Overworld, caller ограничивает измерение. |
| `stronghold.rs` | 128 stronghold ring guesses и собственные trig helpers. | `alloc`, `JavaRandom`. | Pure Rust, вне Core API. | Без biome search позиция приблизительна: `RING_ERROR_CHUNKS = 8`; текущая интеграция strongholds не проверяет. |
| `structures.rs` | 21 structure set 26.3, random spread, reductions, exclusions и candidates. | `alloc`, `JavaRandom`. | Pure Rust, вне Core API. | Кандидат не доказывает генерацию: biome/terrain не проверены; custom dimensions требуют server path; per-chunk sets дороже. |
| `verify.rs` | Очередь, бюджет, verdicts и marker statuses для server checks. | `alloc`; `structures`, `stronghold`; собственные `Verifier`, `Lookup`, `Marker`. | Pure Rust, вне Core API. | Сам не вызывает игру: нужен `ServerHost`; актуальный `explore.rs` использует `structures_at` и исключает strongholds из проверки. |

## Hooks из `atlas/src/lib.rs`

Реализация `#[mod_api::horizon_mod] impl Hooks for Atlas` содержит 24 метода:

| Группа | Hooks |
|---|---|
| Регистрация, tick, команды и чат | `register`, `client_tick_post`, `player_tick_post`, `register_texture_atlases`, `server_tick`, `client_chat_received`, `register_client_commands`, `command` |
| Кадр, HUD, мир и mod-screen | `render_frame_pre`, `render_gui_post`, `customize_boss_event_progress`, `render_level_stage`, `screen_render_post` |
| Ввод mod-screen | `screen_mouse_button_pressed_pre`, `screen_mouse_button_released_pre`, `screen_mouse_dragged_pre`, `screen_mouse_scrolled_pre`, `screen_key_pressed_pre`, `screen_char_typed_pre` |
| Закрытие, смерть и выгрузка | `screen_closing`, `client_player_clone`, `client_level_unload`, `client_player_logging_out`, `client_stopping` |

`register` объявляет семь key mappings (`N`, `M`, `J`, `Shift+J`, `[`, `]`, `Z`) и настройки; регистрации блоков или предметов там нет. `register_client_commands` добавляет `atlas import [entry:word]` и `atlas add <waypoint:text>`.

## Assets, data и отсутствующие Java-интеграции

* Packaged assets: только `atlas/assets/world_atlas/atlases/radar.json` (94 `unstitch`-источника: 92 базовых лица и два слоя глаз; текстуры не поставляются) и `atlas/assets/world_atlas/lang/en_us.json` (93 ключа).
* Каталогов `atlas/data`, `atlas-explore/data` и `atlas-explore/assets` в исходнике нет. `waypoints.txt`, `legend.txt`, `r.*.bin`, `explore.txt`, `seed.txt`, PNG и diagnostic logs создаются во время работы под `horizon-mod-data/world_atlas/`; это не исходный `data/`.
* **Java: 0 файлов.** JEI, REI и ModMenu отсутствуют: соответствующих файлов, зависимостей, entrypoints и интеграционного кода нет. `java_random.rs` — только Rust-реализация PRNG, а не Java-интеграция. `fabric.mod.json`, Java mixins и native `[[inject]]` также отсутствуют.

## Прямые соответствия и адаптации пакета

* Все 20 файлов `atlas/src` и 7 файлов `atlas-explore/src` перенесены. Игровые hooks, настройки, команды, форматы MMR/waypoints, радар и Explore остаются на прямом `mod_api`; Java-shaped адаптеры Core API не нужны. Зависимость `horizon_core_api = "^0.1"` объявлена в manifest, но библиотека в исходниках порта не изменялась.
* `[wasm]` заменён на `[native]` с game `26.3` и пином `83fb8bb8165b996689d031a7b962da7b6cabf180`. Версия и id оригинала сохранены.
* Native-пакет разрешает только корневой `Cargo.toml` и исходники под `src/`: `atlas-explore` подключён как `src/atlas_explore`, а не как отдельный path-crate. Пути внутри модуля изменены на `super`/`crate::atlas_explore`; его integration-test перенесён под `src` за `#[cfg(test)]`. Это упаковочная адаптация, а не пробел Library или Fork.
* `radar.json` и `en_us.json` скопированы без изменений: они уже относятся к 26.3. Каталогов `data/`, loot tables и recipes нет, поэтому преобразования 26.3 не требуются.

## Проверка native-пакета

| Проверка | Статус |
|---|---|
| Обновление зависимостей/манифеста и сборка native-пакета на Horizon `83fb8bb8165b996689d031a7b962da7b6cabf180` | **PASS:** CI run 49423695054, все шесть модов собраны и включены |
| Seed-math tests `atlas-explore`, включая записанные игровые oracle-позиции seed 42 | **PASS:** отдельный CI step; полный native build также успешен |
| Игровой сценарий `tools/world_atlas-test.sh` | **PASS:** два прогона по 7 проверок на `10d9a8e8`, nightly-2026-12-13-83fb8bb |
| Визуальная проверка world map и minimap | **PASS:** снимки `/root/hca/runs/run.i7gqplbE/{world-map,minimap,minimap-off,minimap-on}.png` просмотрены; карта, radar, waypoints и переключение N видимы |

Успешная компиляция и seed-math tests не доказывают игровую совместимость всех 24 hooks. Сценарий дополнительно проверяет ванильные chat и inventory controls, `/atlas add`, запись waypoint и map region, открытие и закрытие карты клавишами M/Escape, chat share + `/atlas import`, death waypoint и снимки minimap. Explore, PNG, remote server, cave/Nether layers и визуальная точность всех radar faces требуют отдельной ручной проверки.

## Ручная проверка в игре

Установить `horizon_core_api` и `world_atlas`, открыть мир и проверить N, `[`, `]`, удержание Z и четыре угла minimap. Через M сравнить surface/cave/Nether, drag/zoom, radar и маркеры; через J и Shift+J создать обычную и temporary waypoints, проверить beam, редактирование, portal link и share/import. Проверить Spawn/Bed/Death после перезапуска, PNG export и Explore с известным seed. На внешнем сервере отдельно проверить ручной seed и отсутствие server-only Spawn/structure confirmations.

## Учёт файлов

Java-классов в оригинале нет (**0 полностью, 0 частично, 0 не перенесено**). По Rust-файлам перенесены **27 из 27** (20 основных и 7 Explore); изменения ограничены native-манифестом, упаковкой модуля и путями тестов. Полнота переноса исходников не означает проверку каждого игрового сценария.

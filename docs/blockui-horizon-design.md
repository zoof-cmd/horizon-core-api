# BlockUI → Horizon: каркас XML-окон

## Соответствие слоёв

| BlockUI (Java) | Horizon / этот порт | Статус |
| --- | --- | --- |
| `Loader`, `PaneParams`, `Parsers` | Вендорные `blockui::{PaneParams,load_guis,parsers}` | Перенесено ранее; `ClientHost::resource(PackType::ClientResources, Identifier)` читает победивший pack. |
| `BOWindow`, `View` | `blockui::layout::{layout_window,Layout}` + `runtime::{open_xml,open_xml_with_handler,close_xml}` | Дерево, include/inherit, размеры и позиции используются без второго layout-движка. |
| `BOScreen` | `ClientHost::mod_screen_open/close`, `screen_render_post`, `client_tick_pre` | Открытие только клиентом; Escape закрывает. `pause` пока не поддержан самим mod screen. |
| `Pane`, `Box` | `runtime::Runtime::{render_node,border,rect}` | Видимость, enabled, позиции и рамка перенесены для базового дерева. |
| `Text` | `DrawContext::gui_paint`, `ClientHost::{text_split,text_width}` | Перевод, styled components, цвет, hover/disabled, shadow, align, multiline, wrap и `textScale`. |
| `Image` | `DrawContext::sprite` | UV, destination rect и `textures/<path>.png` → `<ns>:<path>`. |
| `ButtonVanilla` | `DrawContext::widget_button` + `screen_mouse_button_pressed_pre` | Стандартный vanilla button, enabled/hover и клик. |
| `ButtonImage` | `DrawContext::{sprite,text}` + тот же input hook | Normal/highlight/disabled images, label и `ClickEvent { window, pane, button }`. |
| `Button.handler` | `open_xml_with_handler(Arc<dyn Fn(ClickEvent)>)` | Callback вызывается вне блокировки runtime. |
| Клавиатура, TextField | `mod_api::client::widgets::{Widgets,TextField}` и key/char hooks | Базовый ввод и фокус; TODO(Port): визуальное и поведенческое соответствие Java TextFieldVanilla, включая цвета, масштаб и выделение. |
| Серверный вызов окна | `play_to_client_typed`, ответ `play_to_server_typed` / `queue_payload_to_server` | TODO(Port): packet-driven open и действия кнопок; текущий `open_xml` клиентский. |

Исходники API: `crates/horizon-mod-vocab/src/host/screens.rs::ScreensClientHost::{mod_screen_open,mod_screen_close}`,
`host/draw.rs::DrawContext`, `client/widgets.rs::Widgets`, `host/resources.rs::ResourcesHost::resource`,
`host/config.rs::ConfigClientHost::translate`, `docs/modding/src/how-to/client/networking.md` (typed payloads).

## Ограничения и следующие шаги

- TODO(Port) `BOScreen::render`: полный набор режимов scaling учитывает пользовательский GUI scale; текущий runtime вычисляет базовый scale и центрирует окно. Clipping, tooltips, курсоры, drawLast и controller navigation ещё не перенесены.
- TODO(Port) `AbstractTextElement::{recalcTextRendering,innerDrawSelf}`: проверить точное соответствие переноса и форматирования Java.
- TODO(Port) `View::{scrollInput,onMouseDrag,onKeyTyped}` и `controls/List`: scrolling и drag; `TextFieldVanilla` использует пока стандартный виджет Horizon и не совпадает с Java во всех деталях.
- TODO(Port) `Button::handleClick`: click sound, right-click и наследование handler от родителя.
- TODO(Fork) `BOScreen` + `BOWindow.pause`: у `mod_screen_open` нет pause-флага (`host/screens.rs::ScreensClientHost::mod_screen_open`).
- TODO(Fork) server-driven `BOWindow.open`: нужен payload, создающий окно на конкретном клиенте; локальный `mod_screen_open` серверу недоступен (`host/screens.rs`, `WorldOnly`).

## Development smoke window

`assets/blockui/gui/dev_window.xml` открывается **только для разработки** клавишей F8 (`runtime::dev_input`). Он проверяет View/Box/Text/Image/обе кнопки и close-click; production-код Structurize/MineColonies должен вызывать `open_xml` или `open_xml_with_handler` напрямую.

## Зависимость мода

MineColonies объявляет `blockui` в `horizon-mod.toml`; вручную в `Cargo.toml`
соседнюю зависимость записывать нельзя. Launcher после проверки исходного манифеста
сам добавляет `blockui = { package = "blockui-mod", path = "../blockui" }`.
Код мода обращается к этой библиотеке как к `blockui`. См.
`horizon-mod-package/src/dependencies.rs::rewrite` и
`launcher/src/native_mods/registry_compile.rs`; ручной `../blockui` раньше
отклоняется в `registry_generate.rs::rewrite_dependencies`.

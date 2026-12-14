# Port trial: JEI-Horizon onto Horizon Core API

[JEI-Horizon](https://github.com/Tameem-Zargar/JEI-Horizon) (MIT, revision
`bad982d467342d1454bca39f7d6b1f32ed6a8d2b7b628e7ac8718215fcdd2337`) is a native
Horizon mod by Nexus/TameemZ that reimplements mezz's [Just Enough Items](https://github.com/mezz/JustEnoughItems)
(MIT) for Horizon. It is not Java source: it is Rust already, written directly
against the pinned SDK (`mod_api`, SDK `11cd4438`, built for Horizon 22 Nov 2026)
as a wasm mod.

This trial therefore answers a different question from the Java port trials: it
takes an existing Horizon mod that calls the SDK directly and rewrites it on top
of Horizon Core API (pin `83fb8bb`, Minecraft 26.3), keeping JEI's behaviour and
recording every place where the library has no Java-shaped equivalent yet.

The port is [`examples/ports/jei_horizon`](../examples/ports/jei_horizon); the
upstream MIT notice is in its `LICENSE`, and `NOTICE.md` identifies the revision
and changes.

## Source inventory

No Java classes exist upstream, so the inventory is per source module. Every
module is API-bearing work; line counts are from the inspected revision.

| Upstream module | Lines | What it does | SDK surface | Horizon Core API match |
|---|---:|---|---|---|
| `src/lib.rs` | 2855 | State machine: hook glue, viewer build, panel, recipe screen driver, input, transfer, bookmarks, cheat mode, settings | 14 hooks, 18 host calls (tables below), `DrawContext`, `Text`, `ScreenView` | partial — see the two tables |
| `src/window.rs` | 427 | Pure layout maths for JEI's recipe screen (rects, tabs, pages, slots) | none | full (copy unchanged) |
| `src/variants.rs` | 109 | Variant expansion for potion-bearing stacks (`Compound`/`Tag` patching) | `Compound`, `Tag`, `ItemStack` | full (SDK value types) |
| `src/jei/model.rs` | 176 | JEI ids, ingredients, categories, recipe shapes | `serde_json` only | full |
| `src/jei/parse.rs` | 349 | Recipe JSON to JEI model (vanilla, shaped/shapeless, smelting, stonecutting, brewing, custom machine types) | `serde_json` only | full |
| `src/jei/search.rs` | 181 | JEI search syntax (`@mod`, `#tooltip`, `$tag`, `&id`, `-not`, phrases, alternatives) | none | full |
| `src/jei/index.rs` | 298 | Recipe index, tag expansion, lookup by output/input | none | full |
| `src/game_tests.rs` | 699 | 10 unit tests against a fake `ClientHost`/`ServerHost` | mod_api host traits, `__private::parts_installation` | full (kept as the port's own `cargo test`) |
| `horizon-mod.toml`, `assets/jei_horizon/*` | — | Manifest, 32 GUI sprites + 21 `.mcmeta`, `en_us.json`, credits | wasm block, settings keys | manifest rewritten for a native library consumer; assets copied |

## Hooks: SDK event to library module

| Upstream SDK hook | Port path | Status | Limitation |
|---|---|---|---|
| `register` — 10 `SettingSpec` toggles/choices (`cheat_mode`, `centred_search`, `show_bookmarks`, `show_mod_name`, `show_recipe_by`, five key choices) | SDK direct in the port's `Hooks::register` | missing | The library wraps config files (`forge::ModConfig`, `fabric::AutoConfig`), not the SDK's settings registry that the game shows in its own options UI. `SettingSpec`, `setting_bool`, `set_setting` and `setting_changed` have no Java-shaped wrapper. `TODO(Library)`: a settings module (read/write, change event, choice/toggle/float kinds). |
| `datapack_sync` — ask the server for every recipe type | `forge::OnDatapackSyncEvent` listener (`SyncArgs.recipe_types`) | full | `fabric::ServerLifecycleEvents::SYNC_DATA_PACK_CONTENTS` is the one-recipient partial form; the NeoForge-shaped event carries `recipe_types` as upstream needs. |
| `screen_render_inventory_mob_effects` — hide the effect panel over inventory/creative | SDK direct | missing | NeoForge's `ScreenEvent.RenderInventoryMobEffects` is not in the library. `TODO(Library)`. |
| `client_player_logging_in` | `fabric::ClientPlayConnectionEvents::JOIN` | full | — |
| `client_player_logging_out` | `fabric::ClientPlayConnectionEvents::DISCONNECT` | full | — |
| `recipes_received` — server recipes arrived | SDK direct | missing | NeoForge's `RecipesReceivedEvent` is not wrapped (`fabric::ServerLifecycleEvents::SYNC_DATA_PACK_CONTENTS` is the server side only). `TODO(Library)`. |
| `client_tick_post` | `fabric::ClientTickEvents::END_CLIENT_TICK` | full | — |
| `setting_changed` | SDK direct | missing | Same settings gap as `register`. `TODO(Library)`. |
| `panel_event` — clicks, search text and keys of the mod's item panel | SDK direct | Horizon-specific | There is no Java API to mirror: the Java JEI draws its own list. The SDK's item panel (`panel_items`, `panel_style`, `panel_event`) stays in the port with a comment; not a Java gap. |
| `screen_mouse_button_pressed_pre` | `screen_input::MOUSE_PRESSED` | partial | The library's pre-input callbacks get the SDK `ScreenView` and return `Flow`; cancellation is honoured. Fabric's post mouse events have fewer flags, which the port does not need. |
| `screen_key_pressed_pre` | `screen_input::KEY_PRESSED` | partial | `Flow` replaces the SDK's `cancelled` flag; the library forwards it to the SDK. |
| `screen_mouse_scrolled_pre` | `screen_input::MOUSE_SCROLLED` | partial | Same `Flow` mapping. |
| `screen_closing` | `fabric::ScreenEvents::REMOVE` | partial | Global observation filtered by screen id, not a per-screen instance event; the port only clears state, so this is enough. |
| `screen_render_post` | `fabric::ScreenEvents::AFTER_RENDER` | partial | Runs while the world view is extracted, before the hand; drawing over a container screen is the same point in practice. |
| `item_tooltip` | `fabric::ItemTooltipCallback::EVENT` | full | The library forwards the SDK event unchanged. |

## Host calls: SDK method to library module

| Upstream `ClientHost`/`Host` call | Port path | Status | Limitation |
|---|---|---|---|
| `recipes_of_type(kind)` | `recipes::recipes_of_type` | full | — |
| `play_local_sound(&SoundPlay, delay)` | `client_fx::SoundManager::play` | full | — |
| `registry_entries(kind)` | SDK direct | missing | The library's `Registries` are typed keys and references, with no iteration over a registry's current entries. `TODO(Library)`. |
| `item_keys()` | SDK direct | missing | Same registry-iteration gap. `TODO(Library)`. |
| `recipe_ingredient(json)` | SDK direct | missing | The library registers recipe types and reads recipes, but has no ingredient parser for tags. `TODO(Library)`. |
| `hover_name(&ItemStack)` | SDK direct | missing | No Java-shaped `ItemStack` display-name getter; `world::ItemStackExt` only has presence and durability. `TODO(Library)`. |
| `setting_bool(key)` / `set_setting(mod, key, value)` | SDK direct | missing | Same settings gap. `TODO(Library)`. |
| `panel_items(mod, items)` / `panel_style(mod, style)` | SDK direct | Horizon-specific | No Java counterpart (see `panel_event`). |
| `item_from_snbt(snbt)` | SDK direct | missing | No component/SNBT stack parser in the library. `TODO(Library)`. |
| `data_files()` — read/write `bookmarks.txt` | SDK direct | missing | `resources` covers server data packs and reload listeners, not the client's own writable mod data files. `TODO(Library)`. |
| `local_player()` | SDK direct | missing | No client local-player getter. `TODO(Library)`. |
| `send_chat("/give …")` | SDK direct | missing | The library exposes message hooks, not a client command/message sender. `TODO(Library)`. |
| `give(key, count)` — creative cheat give | SDK direct | missing | `world::Player::add_item` is a server inventory operation; the client-side creative give has no wrapper. `TODO(Library)`. |
| `screen_menu()` + `slot_kinds`/`slot` | SDK direct | missing | `menu` models server-side menus and their handlers; there is no Java-shaped client menu query. `TODO(Library)`. |
| `transfer_recipe_id(recipe, max)` | SDK direct | missing | `transfer` works on storages and handlers; NeoForge's recipe transfer handler is not wrapped. `TODO(Library)`. |
| `enchantments()` — list enchantment ids for book variants | SDK direct | missing | The library registers enchantment effects and level lookups, not an enumeration of registered enchantments. `TODO(Library)`. |

## Non-API behaviour that must not change

* JEI's classic look: item list on the right, bookmarks left, search bar at the
  bottom, recipe screen over the container with tabs, pages and `+` transfer.
* Search syntax and result order, `R`/`U`/`A`/Backspace/Esc/Ctrl+O keys, the
  wheel for pages, Shift-click bookmark removal, cheat-mode clicks.
* `assets/jei_horizon` sprites and animation metadata, `en_us.json` keys,
  credits for mezz's MIT textures.
* The port keeps the upstream item-panel and recipe-page behaviour; it does not
  add or remove recipes, tabs or search features.

## Adaptations and API ownership

| Upstream code | Port change | Owner |
|---|---|---|
| `#[mod_api::horizon_mod] impl Hooks` with 15 hooks, all dispatched by the SDK | `Hooks` keeps the five moments the library does not shape (settings, recipes received, screen effects, setting change, panel event). The other ten are registered once from `register` by `listen()` through `fabric`/`screen_input`/`forge` events; their bodies moved unchanged into plain functions. No hook is both registered and kept, so nothing is dispatched twice. | Library — existing events |
| `Hooks::client_tick_post`, `client_player_logging_in/out`, `datapack_sync` | `fabric::ClientTickEvents::END_CLIENT_TICK`, `ClientPlayConnectionEvents::{JOIN,DISCONNECT}`, `forge::OnDatapackSyncEvent` | Library — existing events |
| `Hooks::screen_closing`, `screen_render_post`, `item_tooltip`, three screen-input pre hooks | `fabric::ScreenEvents::{REMOVE,AFTER_RENDER}`, `ItemTooltipCallback::EVENT`, `screen_input::{KEY_PRESSED,MOUSE_PRESSED,MOUSE_SCROLLED}` | Library — existing events; `Flow` replaces the SDK's `cancelled` flag |
| `Host::recipes_of_type(kind)` | `horizon_core_api::recipes::recipes_of_type(host, kind)` | Library — existing function |
| `Host::play_local_sound(&SoundPlay, 0)` | `horizon_core_api::client_fx::SoundManager::play(host, &SoundPlay::ui(..), 0)` | Library — existing function |
| `horizon-mod.toml`: `api = "0.2"`, wasm `[wasm]` block, `capabilities = ["registries"]` | Native consumer manifest: wasm block removed, `[native] game = "26.3"`, `horizon = "83fb8bb…"`, `mixins = "e59da90…"`, `[dependencies] horizon_core_api = "^0.1"`; capabilities kept | Library consumer |
| `MOD_ID`, settings keys, assets, `en_us.json`, credits | Unchanged; `credits.md` and the 32 GUI sprites live under `assets/jei_horizon/` because the packager rejects files outside the allowed package paths | none |
| `src/game_tests.rs`: 10 tests drive `Jei.client_tick_post`, `Jei.client_player_logging_in/out` | The same tests call `client_tick`, `on_join`, `on_logout`; fake-host setup and assertions unchanged | none (port's own `cargo test`) |

No `TODO(Fork)` remains: every gap is a missing Java-shaped wrapper, not a missing engine
capability. The fork would only be needed if the library chose to model Horizon's own item
panel as a Java API, which has no counterpart.

## Skipped integrations

Upstream is already a Horizon-native reimplementation and has no JEI, REI or ModMenu
compatibility modules to port: the `R`/`U`/`A` keys are JEI's own and the recipe categories
come from the server's recipe types. Nothing from that family was skipped. Third-party
machines appear because `datapack_sync` asks for their recipe types, not through a plugin API.

## Verification

`build.yml` packages `jei_horizon-hmod`, enables it with `horizon_core_api` and the other
five mods, and fails if any of them is left out or does not build. The port retains ten
upstream unit tests, but the native build workflow does not run those tests.

On `laptop-ts`, `tools/jei-horizon-test.sh` passed on commit `9aafb91` against
`nightly-2026-12-13-83fb8bb` in 91 seconds. This is a smoke test: it checks that
the client enters play, the inventory has slots, a populated slot can be hovered,
and the inventory remains open after `/reload`. It does **not** assert that JEI
rendered, its callbacks ran, recipes synchronized or the viewer rebuilt. The
script's more specific PASS messages should not be interpreted as proof of those
behaviours. Its successful-run cleanup removed the screenshots.

Manual scenario for the parts the control socket cannot inject (`R`, `U`, `A`, `+`, wheel):

1. Open a crafting table: the item list appears on the right, the bookmark column on the
   left, the search bar at the bottom.
2. Hover `minecraft:stone` and press `R`: the recipe screen shows the stone recipe with a
   category tab; the wheel and `<`/`>` turn pages; `Esc` closes the recipe screen, a second
   `Esc` closes the container.
3. Press `U` over `minecraft:iron_ingot`: every recipe that uses it appears, including a
   furnace and a blast furnace tab.
4. Press `A` over an item, close and rejoin: the bookmark is still in the left column;
   Shift-click it to remove it; `Ctrl+O` hides and shows the overlay.
5. Enable Cheat Mode in the mod settings and click a list entry: the item is given once
   (right click gives a stack).
6. On a crafting table, press `+` beside a recipe: the ingredients move into the grid;
   Shift gives as many as fit.
7. Run `/reload` with the overlay open: new data-pack recipes appear without reopening the
   screen.

## Totals

| Measure | Count |
|---|---:|
| Upstream source | 5101 lines (`lib.rs` 2855, `window.rs` 427, `variants.rs` 109, `jei/*` 1011, tests 699) |
| Port source | 5155 lines (`lib.rs` 2907, `window.rs` 427, `variants.rs` 111, `jei/*` 1011, tests 699); growth is the `listen()` glue and the `TODO(Library)` comments |
| Hooks | 15: 5 full and 5 partial through library events, 5 SDK-direct |
| Host methods | 20: 2 through library functions, 18 SDK-direct with `TODO(Library)` |
| Fork gaps | 0 |
| Assets | 32 GUI textures with 21 `.mcmeta` files, `en_us.json`, MIT credits |
| Unit tests | 10 upstream tests kept; not run in CI |
| Game checks | Smoke test passed; JEI behaviour and the 7-step manual scenario remain unverified |

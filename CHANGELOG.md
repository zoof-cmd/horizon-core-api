# Changelog

All notable changes to this project are documented here. This file follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versioning follows
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- Pin the test build to Horizon fork `1a20499` and align the prebuilt dependency graph.
- Entity interaction callbacks now expose the SDK clicker where available; `Fail` denies the click.

### Added

- `sleep_visual::start_sleeping` and `stop_sleeping` use the engine's authoritative mob sleep.

## [0.1.0] - 2026-12-13

### Added

- Fabric- and NeoForge-shaped lifecycle, interaction, entity, combat,
  command, configuration and messaging adapters.
- Blocks, items, components, attachments, accessories, inventories, fluids,
  transfers, content registration, recipes, brewing and loot helpers.
- World and player facades, saved state, networking, resource reloads,
  data-pack synchronization, boss bars and server UI.
- Menus, screens, HUD, input, client effects, rendering and GeckoLib-style
  model and animation support.
- A consumer example, game-test scripts and port trials.

### Known limitations

- Compatibility is partial for many calls. See the [API index](docs/api-index.md),
  [API gaps](docs/api-gaps.md), [fork plan](docs/fork-plan.md), and
  [registry phases](docs/registry-phases.md).
- `ModelLoadingPlugin` model discovery and rewriting are not available without
  new Horizon hooks.
- Data from older Java mods needs conversion to the Minecraft 26.3 format;
  for example, a loot-condition object uses `type`, as in
  `"condition": {"type": "minecraft:survives_explosion"}`.

### Tested

- 22/22 game tests on Horizon `nightly-2026-12-13-83fb8bb`
  (commit `83fb8bb8165b996689d031a7b962da7b6cabf180`), 2026-12-13.
- 205 pure tests; builds include the consumer and the Kapibaramod,
  NeoTeleport and Vertigoes port trials. Port trials are partial ports, not
  claims of complete Java behavior parity.

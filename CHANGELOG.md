# Changelog

All notable changes to this project are documented here. This file follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versioning follows
[Semantic Versioning](https://semver.org/).

## [Unreleased]

- Migration preview: official Horizon 26.4.1, verified SDK cache, updated registry lock and isolated runner.
- Click callbacks use client/server player context. Excluded level events, persistent maximum air and unfinalized spawns remain unsupported; see `docs/official-compatibility.md`.

### Changed

- Pin the test build to Horizon fork `dc1086d7` and align the prebuilt dependency graph.
- Entity interaction callbacks now expose the SDK clicker where available; `Fail` denies the click.

### Added

- `resources::ResourceIndex` and `ResourceIndexHandle` expose a directory and extension index
  from the last successful resource reload (LIB-15).
- `nbt_hash::{java_hash_code, compound_hash_code}` and `CompoundTag::hash_code` compute
  Java-compatible NBT hashes, subject to the limitations in the API index.
- `sleep_visual::start_sleeping` and `stop_sleeping` use the engine's authoritative mob sleep.
- `world::Level` reads the environment: `biome_at`, `is_raining`, `can_see_sky` and
  `has_water_ticket`, plus `add_water_ticket` and `remove_water_ticket` for watered areas.
- `world::Level::play_level_event` and `play_level_event_except` play level events, optionally
  leaving one player out.
- `world::Level::spawn_mob_unfinalized` adds a mob without `finalize_spawn`.
- `world::LivingEntity::set_max_air_supply` overrides a mob's maximum air on the server.
- `world::Level::spawn_item_with_motion` and `drop_item_stack` spill a stack the way Java's
  containers do: a random spot inside the block, pieces of 10 to 30 items and triangular motion.
- `mob_ai::Navigation` confirms arrival by the mob's coordinates, and `mob_ai::MoveTask` repeats
  the path request until the mob reaches the target.
- `items::ItemStackExt::food_properties` reads a stack's effective food component, and
  `items::FoodInfo` exposes its nutrition, absolute saturation, derived Java modifier and
  portion counts.

### Fixed

- The drop-stack game test parses item counts and positions and allows item entities to merge.
- The level-reads game test uses the latest report and avoids a SIGPIPE while reading it.
- The resource-index game test selects the latest reload revision.
- The navigation game test uses a 1.5-block arrival tolerance and parses positions in JSON chat.
- The sleep-visual demo repeats sleep reports for late listeners, and the test aims the guest at
  the bed so it can observe the sleeping pose.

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

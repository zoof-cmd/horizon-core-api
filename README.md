# Horizon Core API

Horizon Core API is a native mod library for
[Horizon](https://github.com/horizon-rust/horizon). It offers familiar Fabric API
and NeoForge-shaped interfaces over Horizon's SDK so Java mods can be ported
to Horizon's Rust native-mod environment.

It is **not** a Java compatibility layer: Java mods and their mixins do not run
unchanged. Adapters may differ from their namesakes; check the
[API index](docs/api-index.md) and [known gaps](docs/api-gaps.md).

## Compatibility

- Migration preview, not the published 0.1.0. Native mod API 0.2.
- Official Horizon **26.4.1**, SDK `fe2aeab55844548807f4d4569ef6d4eae54906b1`.
- Source checks passed; native linking and game tests pending. Read the
  [limitations and SDK update steps](docs/official-compatibility.md) before testing.
  Use disposable worlds. Fork-specific maximum air data may be lost on save.
- Install the library on the sides required by your dependent mod.
- A matching SDK and Horizon build are required to compile native mods.

## Installation

1. For this migration use a package from this branch, not the earlier release.
2. Add the library to Horizon's native mods alongside the mods that need it.
3. Enable it and the dependent mods in Horizon.
4. Use the tested Horizon nightly above; a different build can require
   rebuilding and is not covered by the release's game-test results.

For developers, add a dependency to the consuming mod's `horizon-mod.toml`:

```toml
[dependencies]
horizon_core_api = "^0.1"
```

The consuming mod needs the matching Horizon SDK and a Rust dependency on
`horizon-core-api`. See [`examples/consumer`](examples/consumer) for a
complete native-mod manifest and [`docs/java-porting.md`](docs/java-porting.md)
for porting guidance. Native mods run code: install only mods you trust.

## Quick start

Register listeners once from your mod's registration phase:

```rust
// Fabric names
use horizon_core_api::fabric::ServerTickEvents;

ServerTickEvents::END_SERVER_TICK.register(|server| {
    // server is a Horizon ServerHost, not a Java MinecraftServer
});
```

```rust
// NeoForge names
use horizon_core_api::forge::{NeoForge, event::tick::ServerTickEvent};

NeoForge::EVENT_BUS.add_listener::<ServerTickEvent::Post>(|event| {
    // event.host and event.world_running are SDK values
});
```

Both interfaces dispatch through the same library. They use Rust callbacks,
Horizon hosts and hook-scoped values, not Java objects. See the
[full guide](docs/guide/complete.md) and
[consumer example](examples/consumer/src/lib.rs) for registration and
additional examples.

## What is available

- Lifecycle, server/client ticks, commands, messages and configuration.
- World, player, entity, interaction, combat and inventory adapters.
- Blocks, items, components, attachments, fluids and transfer helpers.
- Content declarations, deferred registries, recipes and loot callbacks.
- Menus, screens, HUD, input, rendering and GeckoLib-style animation.
- Networking, resource reloads, data packs and saved state.
- Curios- and Trinkets-shaped accessories, boss bars and server UI.

Coverage is deliberately explicit. An API listed as `partial` can have a
different phase, host, return value or coverage from Java. A `stub` is callable
but does not provide the original behavior. See the
[support matrix](mod/src/pure/support.rs) and
[API index](docs/api-index.md), rather than assuming parity from a name.

In particular, some Java APIs need new engine hooks. The
`ModelLoadingPlugin` discovery and rewrite callbacks are not available.
Older Java data formats may need conversion to Minecraft 26.3; for example,
loot-condition objects use a `type` field in the 26.3 format. Consult the
[porting guide](docs/java-porting.md), [API gaps](docs/api-gaps.md) and
[fork plan](docs/fork-plan.md) before relying on a feature.

## Documentation

### Start here

- [API index and compatibility status](docs/api-index.md)
- [Java porting guide](docs/java-porting.md)
- [Known API gaps](docs/api-gaps.md)
- [Engine fork plan](docs/fork-plan.md)
- [Registry phases](docs/registry-phases.md)
- [Changelog](CHANGELOG.md)

### Full guide contents

The detailed sections formerly in this README are preserved in the
[complete guide](docs/guide/complete.md):

- [Existing APIs and examples](docs/guide/complete.md#what-exists-010)
- [Game tests](docs/guide/complete.md#game-tests)
- [Project rules](docs/guide/complete.md#rules)
- [Server, worlds and combat](docs/guide/complete.md#server-worlds-and-combat)
- [World facade](docs/guide/complete.md#world-facade)
- [Sound events](docs/guide/complete.md#sound-events)
- [Simple particles](docs/guide/complete.md#simple-particles)
- [Custom mob effects](docs/guide/complete.md#custom-mob-effects)
- [Potions, brewing, enchantments and food](docs/guide/complete.md#potions-brewing-enchantments-and-food)
- [Mob AI](docs/guide/complete.md#mob-ai)
- [Render primitives](docs/guide/complete.md#render-primitives)
- [Cancellable interactions](docs/guide/complete.md#cancellable-interactions)
- [Blockbench and GeckoLib models](docs/guide/complete.md#blockbench-and-geckolib-models)
- [GeckoLib controllers](docs/guide/complete.md#geckolib-controllers)
- [Opening content menus](docs/guide/complete.md#opening-content-menus)
- [Menus bound to an entity](docs/guide/complete.md#menus-bound-to-an-entity)
- [Scheduled ticks](docs/guide/complete.md#scheduled-ticks)
- [Data-driven damage](docs/guide/complete.md#data-driven-damage)
- [Advancements and statistics](docs/guide/complete.md#advancements-and-statistics)
- [Game rules](docs/guide/complete.md#game-rules)
- [Persistent attachments](docs/guide/complete.md#persistent-attachments)
- [SavedData and PersistentState](docs/guide/complete.md#saveddata-and-persistentstate)
- [Mod configuration](docs/guide/complete.md#mod-configuration)
- [Typed networking](docs/guide/complete.md#typed-networking)
- [Server tasks and data-pack events](docs/guide/complete.md#server-tasks-and-data-pack-events)
- [Server and client resource reload](docs/guide/complete.md#server-and-client-resource-reload)
- [Local containers and world storage](docs/guide/complete.md#local-containers-and-world-storage)
- [World fluids](docs/guide/complete.md#world-fluids)
- [Transactional transfers](docs/guide/complete.md#transactional-transfers)
- [Module verification coverage](docs/guide/complete.md#module-verification-coverage)
- [Interaction phase limitations](docs/guide/complete.md#interaction-phase-limitations)
- [Item data components](docs/guide/complete.md#item-data-components)

### Port trials

- [Kapibaramod](docs/port-trial-kapibaramod.md)
- [NeoTeleport](docs/port-trial-neoteleport.md)
- [Vertigoes](docs/port-trial-vertigoes.md)

These examples document adaptations and remaining gaps; they do not claim that
every feature of the original Java mods has been ported.

## Verification

On 2026-12-13 the full game-test run passed **22/22** tests on
`nightly-2026-12-13-83fb8bb`. The release baseline also passed **205 pure
tests**. These results cover the tested scenarios, not every adapter or every
combination of mods. The port-trial documents list their individual coverage.

To run the game-free tests:

```sh
cargo test --manifest-path pure-tests/Cargo.toml
```

CI also builds the library, consumer and three port trials against the chosen
Horizon SDK. Game-test scripts in [`tools/`](tools/) require a configured
Horizon environment; see the [game-test guide](docs/guide/complete.md#game-tests).

### Scope of verification

- Pure tests exercise the game-independent Rust core.
- Game tests exercise specific scenarios against the named Horizon build.
- CI checks native compilation and packaging of the library and examples.
- A successful build does not prove an adapter has full Java semantics.
- Other engine versions, data packs and mod combinations need their own tests.

### Repository layout

| Path | Purpose |
|---|---|
| [`mod/`](mod/) | Native library and Fabric/NeoForge-shaped adapters |
| [`mod/src/pure/`](mod/src/pure/) | Game-independent logic and support matrix |
| [`pure-tests/`](pure-tests/) | Tests that do not require a running game |
| [`examples/consumer/`](examples/consumer/) | Native consumer and game-test fixtures |
| [`examples/ports/`](examples/ports/) | Partial Java-mod port trials |
| [`tools/`](tools/) | Verification and game-test scripts |
| [`docs/`](docs/) | Guides, compatibility limits and porting notes |

### Building and packaging

The native SDK is tied to its Horizon build; use the SDK for the tested commit
when compiling a release-compatible library or consumer. CI packages source
and content into `.hmod` files and uses `horizon-native-build` to compile the
library alongside the consumer and port trials. The build workflow can also
check upstream nightly drift; that result is separate from the tested release
baseline. See the [full guide](docs/guide/complete.md) for setup and examples.

## Licence

Horizon Core API is licensed under
[LGPL-3.0-or-later](LICENSE). The example ports retain their own licences and
notices in their respective directories.

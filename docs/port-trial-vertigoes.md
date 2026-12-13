# NeoForge port trial: Vertigoes

[Vertigoes 1.21.1](https://github.com/damoc1es/vertigoes-mod/tree/e67d11bc2f41ed5e1a5c3024d19b9f031533d23d)
has 23 Java files and no mixins. Its [Apache-2.0 license](https://github.com/damoc1es/vertigoes-mod/blob/e67d11bc2f41ed5e1a5c3024d19b9f031533d23d/LICENSE)
is included in the [port](../examples/ports/vertigoes), together with a notice.
The selection exercises registration, configuration, a block entity and events.

## Direct mappings

* `Vertigoes` uses `DeferredRegister` for four blocks and eight non-block items;
  the three block items are attached to their blocks. These are declarations,
  not a claim that all original behaviors were ported.
* `Config` uses `ModConfigSpec` for the ten upstream options. Glass Heart reads
  `glassHeartRadius` (default four, range 0–30).
* `FragilityEffect` uses a content declaration with the original harmful
  category and colour; its damage handler is not implemented.
* Glass Heart uses `BlockEntityType::Builder`, saved compound data and a
  server ticker. Every 40 world ticks it applies the chosen effect or
  regeneration II to nearby players. A lingering potion with a standalone
  custom effect can select the effect.
* `AquaticPearlItem.inventoryTick` grants water breathing while selected.
  Plant Pearl has a 16× mining rule for Plant Essence.
* `MyosotisBlock.playerDestroy` and `PottedMyosotisBlock.playerDestroy`
  use SDK `block_drops` to put position and dimension on the flower drop
  when a player broke either block.
* `LivingDeathEvent` uses the integration event bus for drowned/villager kill
  progress, villager kill disabling animal pearls, and drowning in a swamp.
  SDK `baby_entity_spawn` advances animal progress and `living_knockback`
  gives the force item minimum strength 2. The port still uses direct SDK hooks;
  the integration now also provides NeoForge-shaped event wrappers.

## Adaptations and API ownership

| Java behavior | Status and owner |
|---|---|
| `RegisterBrewingRecipesEvent`, Fragility/Velocity potions | **Library:** fixed brewing recipes are available; potion registry remains a fork gap according to `fork-plan.md`. Not ported here. |
| PotionContents base effects at `GlassHeartBlock.useItemOn` | **Fork:** expose registry resolution of the base potion effects at `PotionContents.getAllEffects`. Only standalone custom effects are accepted. |
| `tickRateManager.tickrate` | **Fork:** expose the server rate for effect duration; Glass Heart uses 200 ticks. |
| `BabyEntitySpawnEvent` | **Library:** wrapper is available, but the unconstructed child cannot be replaced. **Fork:** `Animal.spawnChildFromBreeding` coverage does not include turtles, frogs, sniffers or armadillos in the SDK. |
| `LivingConversionEvent.Post` | **Fork:** expose zombie villager `conversionStarter` at `ZombieVillager.finishConversion` so the responsible player's death pearl can be disabled; not ported. |
| `LivingDeathEvent` category checks | **Fork:** expose the killed entity's `MobCategory` at `LivingEntity.die`; animal/water-category disable rules are not ported except villager. Ender dragon's separate death path is not hooked. |
| `LivingKnockBackEvent` | **Library:** event-bus adapter is available. SDK direct hook uses the current push source and held-item snapshot, not necessarily the victim's `getLastDamageSource`; runtime parity is unverified. |
| Player damage handlers | **Fork:** at `LivingDamageEvent.Pre`, expose victim effects, inventory and causing player through the level-scoped host. Not ported. |
| Plant Pearl `BlockItem.useOn` | **Fork:** accept a supplied stack with the real player's `UseOnContext`; the SDK substitute uses a fake actor with different permissions and attribution. Not ported. |
| Other pearl uses and behavior | **Library:** not ported. |
| Myosotis insertion in a flower pot | **Fork:** a mod-owned plant-to-potted mapping is needed; see `api-gaps.md`. Break drops are implemented as above. |
| Compromise Ring, Unstoppable Force and Ender Myosotis item use | **Library:** not ported; only the force knockback event is partially implemented. |
| Flower/Plant Essence properties and Glass Heart waterlogging/shape/light | **Library/Fork:** template registrations approximate the original; exact property support needs separate verification. |
| `IConfigScreenFactory`, JEI plugin | **Fork:** config screen needs a per-mod factory at the Mods Configure button. JEI integration is intentionally omitted. |

Only upstream `assets/vertigoes` and `data/vertigoes` were copied; the extra
Fragility declaration is new. Vanilla namespace resources are excluded.

## Verification

`build.yml` packages and builds the port with the library and consumer; this
does not prove game behavior. Install both mods, set `glassHeartRadius=2`,
place a heart, select a standalone custom lingering-potion effect, and compare
players inside/outside the area before and after a world reload. Break a placed
and a potted myosotis and inspect the flower's custom data. Breed animals and
kill drowned/villagers with a primal pearl; inspect progress and replacement.
Check force knockback, water breathing, and Plant Essence mining. These checks
have not been run; unported behaviors cannot pass parity tests.

## Class accounting

Of the 23 upstream Java files, **1 fully mapped**, **13 partially mapped**,
and **9 not ported**, counting class behavior rather than names:

* Fully: `FragilityEffect`.
* Partially: `Config`, `Vertigoes`, `GlassHeartBlock`, `GlassHeartBlockEntity`,
  `MyosotisBlock`, `PottedMyosotisBlock`, `PlantEssenceBlock`, `AnimalPearlItem`,
  `AquaticPearlItem`, `PrimalPearlItem`, `PlantPearlItem`, `DeathPearlItem`,
  `VertigoesEventHandler`.
* Not ported: `Const`, `VertigoesClient`, `FragilityPotion`, `VelocityPotion`,
  `CompromiseRingItem`, `EnderMyosotisItem`, `UnstoppableForceItem`,
  `PearlItem`, `VertigoesPluginJEI`. Some literal constants are inlined; they
  do not count as a port of `Const`. The event handler's force check alone
  does not implement `UnstoppableForceItem`.

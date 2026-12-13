# Vertigoes port trial — work in progress

`FragilityEffect` maps to `data/vertigoes/horizon/mob_effect/fragility.json`,
with the original harmful classification and colour. Its damage behavior
belongs to `VertigoesEventHandler`, not to the effect class.

* **Library:** fixed brewing recipes — after `api-deepen` merges; potion
  registry — according to `fork-plan.md`. `FragilityPotion`, the three
  `VelocityPotion` variants and four brewing mixes are not registered here.

Glass Heart limitations:

* **Fork:** resolve a potion's base registry effects, in order before custom
  effects, for `PotionContents.getAllEffects`. This port currently accepts
  only explicitly supplied `custom_effects` with no base potion.
* **Fork:** expose the current server tick rate to calculate the original
  effect duration; the port uses 200 ticks, matching the default 20 TPS.
* **Library/Fork:** waterlogging, non-colliding shape and glass light level
  are not yet reproduced by the registration-only block declaration.

Item behavior:

* `AquaticPearlItem.inventoryTick` maps to `items::Item::inventory_tick` and
  gives water breathing for 260 ticks while the pearl is selected.
* **Fork:** Plant Pearl's `BlockItem.useOn` needs a supplied stack and the real
  player's `UseOnContext`; the SDK operation substitutes a fake actor and hit
  position. The fake-actor workaround is not used because its protection checks
  and attribution differ from the real player.
* Plant Pearl's 16× Plant Essence mining speed uses a `minecraft:tool` rule.
  **Library:** verify effective component defaults and mining behavior in game.
* **Library:** implement aquatic water placement, the
  Compromise Ring timer, Unstoppable Force and Ender
  Myosotis use and the pearl tooltips. They are not yet ported.
* Player-break drops from `MyosotisBlock` and `PottedMyosotisBlock` receive
  coordinate and dimension custom data via the SDK `block_drops` hook.
  **Library:** flower-pot insertion remains to be implemented.
  `PlantEssenceBlock` needs matching properties; registration is an approximation.

Event handler:

* **Fork:** `LivingDamageEvent.Pre` in the integration exposes `LevelRandomHost`,
  not a `ServerHost` that can read the victim's active effects and inventory or
  resolve the causing player. Fragility damage and pearl damage rules are
  therefore not wired; the existing hook's phase must be retained.
* **Library:** breeding, conversion, death and knockback handlers still need
  their corresponding pearl transitions and force logic. JEI is intentionally
  omitted; the NeoForge configuration screen has no per-mod screen factory in
  the pinned SDK.

## Manual verification plan

Install the port and Horizon Core API together. Set `glassHeartRadius` to two,
place a heart, apply an explicitly configured lingering potion, and compare
players inside and outside its area before and after a world reload. Hold the
aquatic pearl selected and check water breathing; switch slots and let it
expire. Verify the fragility effect with `/effect`. These checks have not been
run, and unported behavior above cannot yet pass parity checks.

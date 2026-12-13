# Vertigoes port trial — work in progress

`FragilityEffect` maps to `data/vertigoes/horizon/mob_effect/fragility.json`,
with the original harmful classification and colour. Its damage behavior
belongs to `VertigoesEventHandler`, not to the effect class.

* **Fork:** potion registry and brewing recipe registration are not exposed
  by the pinned SDK. `FragilityPotion`, the three `VelocityPotion` variants,
  and the four upstream brewing mixes are not registered.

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
* **Library:** implement Plant Pearl block placement, its mining speed, aquatic
  water placement, the Compromise Ring timer, Unstoppable Force and Ender
  Myosotis use and the pearl tooltips. They are not yet ported.
* **Library:** `MyosotisBlock` and `PottedMyosotisBlock` need player-break
  drops with custom coordinate data. `PlantEssenceBlock` needs matching
  block properties; current registrations are template approximations.

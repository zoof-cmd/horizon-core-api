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

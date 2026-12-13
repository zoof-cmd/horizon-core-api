# Vertigoes port trial — work in progress

Glass Heart limitations:

* **Fork:** resolve a potion's base registry effects, in order before custom
  effects, for `PotionContents.getAllEffects`. This port currently accepts
  only explicitly supplied `custom_effects` with no base potion.
* **Fork:** expose the current server tick rate to calculate the original
  effect duration; the port uses 200 ticks, matching the default 20 TPS.
* **Library:** wire `glassHeartRadius` from the upstream configuration;
  the port currently uses its default of four blocks.
* **Library/Fork:** waterlogging, non-colliding shape and glass light level
  are not yet reproduced by the registration-only block declaration.

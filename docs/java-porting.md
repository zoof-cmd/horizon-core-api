# Choosing the Rust equivalent of a Java modification

| Java mechanism | What to preserve when porting | Rust route |
| --- | --- | --- |
| Fabric API callback | Callback result contract and logical side; PASS, FAIL and success are not a single boolean. | `interaction::RIGHT_CLICK_BLOCK`/`RIGHT_CLICK_ITEM`: set the cancellation result and return `Flow::Cancel` for handled input. |
| Forge or NeoForge event bus | Event phase, mutability, priority and whether cancellation is allowed. | `NeoForge::EVENT_BUS.add_listener_with_priority`; `LivingDamageEvent::Pre` changes the current hit, `Post` observes the final outcome. |
| Mixin `@Inject` at HEAD/RETURN or after a particular field write | Identify the decision being changed and when side effects occur. A generic end-of-tick callback is not equivalent. | Use a scoped Part or named hook for the same phase. Add a hook in the fork if the engine does not expose that phase. |
| Access Widener / Class Tweaker (Fabric), Access Transformer (Forge/NeoForge) | Access declarations change visibility or extendability; they do not run gameplay logic. | Use a typed handle or host method for the needed operation. Do not publish an arbitrary memory offset or raw engine field as a mod API. |

Example: Artifacts' `attribute/invincibilityticks/LivingEntityMixin.java` adjusts the cooldown immediately after `damageCooldownTime` is set, on two Java paths. Horizon exposes the server hit's damage container before absorption, including the post-attack cooldown. A Rust listener can modify this value. Client feedback and repeat-hit timing require separate tests before claiming parity with that Artifacts feature.

The example consumer and `tools/game-test.sh` exercise a narrower contract: cap damage only to pigs; ordinary damage to cows is unchanged.

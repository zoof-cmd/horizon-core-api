# Choosing the Rust equivalent of a Java modification

| Java mechanism | What to preserve when porting | Rust route |
| --- | --- | --- |
| Fabric API callback | Callback result contract and logical side; PASS, FAIL and success are not a single boolean. | `interaction::RIGHT_CLICK_BLOCK`/`RIGHT_CLICK_ITEM`: set the cancellation result and return `Flow::Cancel` for handled input. |
| Forge or NeoForge event bus | Event phase, mutability, priority and whether cancellation is allowed. | `NeoForge::EVENT_BUS.add_listener_with_priority`; `LivingDamageEvent::Pre` changes the current hit, `Post` observes the final outcome. |
| Mixin `@Inject` at HEAD/RETURN or after a particular field write | Identify the decision being changed and when side effects occur. A generic end-of-tick callback is not equivalent. | Use a scoped Part or named hook for the same phase. Add a hook in the fork if the engine does not expose that phase. |
| Access Widener / Class Tweaker (Fabric), Access Transformer (Forge/NeoForge) | Access declarations change visibility or extendability; they do not run gameplay logic. | Use a typed handle or host method for the needed operation. Do not publish an arbitrary memory offset or raw engine field as a mod API. |

Example: Artifacts' `attribute/invincibilityticks/LivingEntityMixin.java` adjusts the cooldown immediately after `damageCooldownTime` is set, on two Java paths. Horizon exposes the server hit's damage container before absorption, including the post-attack cooldown. A Rust listener can modify this value. Client feedback and repeat-hit timing require separate tests before claiming parity with that Artifacts feature.

The example consumer and `tools/game-test.sh` exercise a narrower contract: cap damage only to pigs; ordinary damage to cows is unchanged.

For NeoForge-style attack listeners use `forge::event::entity::player::AttackEntityEvent`.
Ordinary listeners skip a cancelled attack. `add_listener_receiving_cancelled` opts in at a
specified priority; clearing `args.cancelled` lets subsequent ordinary listeners run. This
applies within the library, after its interaction callbacks. By contrast, Mixin `cancel()`
at a cancellable injection returns from the target method at that point: earlier side effects
are not undone. A RETURN injection can replace an already computed value.

Further reading: [Fabric callbacks](https://docs.fabricmc.net/develop/events),
[Forge events](https://docs.minecraftforge.net/en/latest/concepts/events/),
[NeoForge events](https://docs.neoforged.net/docs/concepts/events/), and
[Mixin callback injectors](https://github.com/SpongePowered/Mixin/wiki/Advanced-Mixin-Usage---Callback-Injectors).

## GeckoLib entities

A GeckoLib entity's `GeoModel` names three files: geometry, texture and animations. Keep the files and port the
Java around them:

| GeckoLib (Java) | Horizon Core API |
| --- | --- |
| `GeoModel.getModelResource` / `getAnimationResource` | `bedrock::geo::parse_geo`, `bedrock::animation::parse` (from `include_str!` or a client reload listener) |
| `GeoEntityRenderer` | an `EntityRenderer` registered in `register_entity_renderers` that calls `bedrock::bake_model` once and `draw.model_part` per frame |
| `AnimationController` + `RawAnimation.thenLoop` | `geckolib::AnimationController` to pick the clip, `bedrock::animation::play_time` and `bedrock::apply_animation` to pose it |
| Molang queries (`query.anim_time`, `query.ground_speed`) | your `MolangContext`; the entity render state carries age, walk position and speed |

The renderer is drawn from the entity's feet without rotation: turn by `180 - body_rot` about Y, scale by
`(-1, -1, 1)` and move down 1.501 blocks, as `LivingEntityRenderer` does. Horizon draws registered renderers for
vanilla mobs and content mods' types; a native mod's own entity types are not drawn yet (horizon-rust/horizon#21564).

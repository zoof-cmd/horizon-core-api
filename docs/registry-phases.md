# Registry phases (Horizon 83fb8bb)

The owner must forward the SDK hook: Horizon validates a separate batch per mod.
`Hooks::register` is not a substitute for `blocks`, `items`, or `component_types`.

| Kind | Phase and binding |
|---|---|
| Blocks / items | `blocks` / `items`: `Block` and `Item` declarations; the block's `item` flag requests its same-id block item. |
| Block entity / general entity | `register`: `block_entity_type` builder / `declare_general_entity` (Misc). |
| Fluid | `register`: `declare_world_fluid` or `declare_fluid` (tank only). |
| Recipe type / serializer | `register`: `register_recipe_type`, read-only, raw or crafting serializer. |
| Feature / attribute | `register`: `register_feature_type` with configuration schema / `declare_attribute`. |
| Data component | `component_types`: namespaced NBT type id. |
| Attachment | A typed `AttachmentType` descriptor with codec and policy, not a mutable registry. |
| Menu | Content JSON; `menu_part` attaches behavior to the declared type. |
| Sound | Resource `sounds.json`; `play_sound` edits playback only. |
| Particle / mob effect | `particle_key` / `effect_key` request existing content; providers and effect hooks supply behavior. |
| Potion | No code registration in this SDK. |
| Creative tab | Data-defined tab; `build_creative_mode_tab_contents` appends stacks to an existing tab. |

Binding a declaration does not prove the game admitted it; resolve live keys after
content loading. A key-only reference never claims the target exists.

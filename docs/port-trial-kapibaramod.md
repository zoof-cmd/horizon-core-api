# Fabric port trial: Kapibara Mod

Both candidates have an MIT `LICENSE` at the inspected revision and declare MIT in `fabric.mod.json`.

| Fabric mod | Java files | Scope |
|---|---:|---|
| [Cotton, 1.21.1](https://github.com/daemon-tech/Cotton/blob/d6cd17764e92e2a4a456bac526a8e6325b7ee32d/LICENSE) | 5 main + 1 game test | Crop, seeds, grass loot, creative group; no mixins. |
| [Kapibara Mod, 1.21](https://github.com/Mechalinaa/Kapibara-Mod-1.21/blob/9dc602f5774fe4a2dc9f6d38377bacd4659f320f/LICENSE) | 9 | Wood family, food with effects, tags, item groups; one empty `ExampleMixin`. |

Chosen: Kapibara Mod. It exercises item and block registration, interaction with axes,
food components and creative inventory callbacks without relying on a crop simulation.

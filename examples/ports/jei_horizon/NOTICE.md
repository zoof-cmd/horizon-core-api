# JEI-Horizon — Move onto Horizon Core API

Original Horizon mod ("Just Enough Items — Horizon port") by Nexus and TameemZ,
reimplementing [Just Enough Items](https://github.com/mezz/JustEnoughItems) by mezz
(MIT) for [Horizon](https://github.com/zoof-cmd/horizon).
[Upstream source at bad982d467342d1454bca39f7d6b1f32ed6a8d2b7b628e7ac8718215fcdd2337](https://github.com/Tameem-Zargar/JEI-Horizon/tree/bad982d467342d1454bca39f7d6b1f32ed6a8d2b7b628e7ac8718215fcdd2337).

Distributed under the [MIT license](LICENSE). Horizon Core API contributors moved the
upstream SDK calls onto the library's Fabric- and NeoForge-shaped interfaces where they
exist, kept the remaining SDK calls with a comment where the library has no equivalent
yet, and pinned the manifest to the tested Horizon nightly. The GUI sprites under
`assets/jei_horizon/textures/gui` are MIT-licensed textures from mezz/JustEnoughItems,
as upstream credits them. Horizon Core API is a separate LGPL dependency.

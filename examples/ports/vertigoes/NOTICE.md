# Vertigoes Horizon port

- Upstream: https://github.com/damoc1es/vertigoes-mod
- Revision: e67d11bc2f41ed5e1a5c3024d19b9f031533d23d
Copyright 2026 damoc1es (damocles.dev). Licensed under Apache-2.0; see `LICENSE`.

Ported to Rust: the registration in `src/lib.rs` replaces the Java
`Vertigoes.java` entry point with Horizon declarations; `src/glass_heart.rs`
adapts `GlassHeartBlock.java` and `GlassHeartBlockEntity.java` with the
limitations noted in `docs/port-trial-vertigoes.md`. Custom item behavior
is not implemented yet.
Files in `assets/vertigoes` and `data/vertigoes` are copied unmodified.

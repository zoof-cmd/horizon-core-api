# Official migration progress

## 2026-12-24 checkpoint (supersedes initial notes)

`da146b06`: baseline had four SDK errors. Source checks now pass for HCA and all four examples, 206 pure tests, offline harness, mixin budget and shell syntax. The registry lock was resolved by Cargo from SDK pins without the SDK path dependency. Official native-lock and linking remain unverified. See [limitations](official-compatibility.md).

Linux ARM64 host cannot run the downloaded Linux x86_64 launcher. Laptop SSH awaits authorization. On the laptop, prepare an isolated checkout and official installation with its own instance and normal native consent. Set `HORIZON_LAUNCHER_HOME`, `HCA_INSTANCE`, `HCA_SDK_DIR` (prebuilt folder) and explicit `HCA_RELEASE` matching the installed version, then `bash tools/run-game-tests.sh` (34 tests plus six repeats). No game passes claimed.

## Initial notes

- Branch `migration/official-horizon`, baseline `86fa19451ae9124356b90685eaae18276ca37c5f`.
- Candidate official SDK commit `fe2aeab55844548807f4d4569ef6d4eae54906b1`;
  verified downloads are outside the repository under
  `/root/work/official-horizon-cache/fe2aeab55844548807f4d4569ef6d4eae54906b1`.
- Preliminary priority audit is in `docs/official-compatibility.md`; all
  upstream game tests and the official builder remain outstanding.
- Baseline `cargo test --manifest-path pure-tests/Cargo.toml --offline` passed.
  `--locked` failed because the pure-tests lockfile was initially absent.
- Laptop SSH requires Tailscale authorization. Retry `ssh laptop-ts` after
  authorization; use a separate checkout and instance, an explicit official
  `HCA_RELEASE`, and verify the full SDK commit before running tests.
- `/root/work/hca-official-runner` contains changes of unknown origin; do not
  overwrite or discard them. The migration worktree must independently fix
  release selection, manifest rewriting and cross-release caching.
- Next: audit all fork dependencies and official mixin points, validate exact
  builder/toolchain compatibility, implement independent adaptations with
  their required consumer and vanilla-controlled tests, then run CI and game
  checks. Do not report an artifact or Windows PASS without actual verification.

# Running game tests with the test fork

`tools/lib/harness.sh` uses `HORIZON_LAUNCHER_DATA`, defaulting to
`$HOME/.local/share/ElyHorizon/horizon`. Without an argument each test picks
the lexicographically last `nightly-*` SDK, **not** this prerelease. Pass
`test-test-full-7ec3f5b-dc1086d` as the first argument to every game test.

Before running on the laptop, install the Linux assets from that release,
checking them against its `SHA256SUMS`, in the launcher's layout:

- `builds/test-test-full-7ec3f5b-dc1086d/`: the contents of the Linux build
  archive's `horizon-linux-x86_64/` directory, including
  `horizon-native-build` and `horizon-prepare`.
- `sdk/test-test-full-7ec3f5b-dc1086d/`: the contents of the SDK archive's
  `prebuilt/` directory, including `horizon-prebuilt.json`. Verify its
  `commit` is `dc1086d7506b7e4567284c0d5a11d866866385f5`.
- `source/test-test-full-7ec3f5b-dc1086d.tar.gz`: the release's
  `horizon-source.tar.gz`, unchanged.
- `resources/test-test-full-7ec3f5b-dc1086d/`: resources prepared for this
  build using its `horizon-prepare`, the matching Minecraft files and Java,
  as in `.github/workflows/build.yml`.

For example, run `tools/interact-test.sh test-test-full-7ec3f5b-dc1086d` and
`tools/sleep-visual-test.sh test-test-full-7ec3f5b-dc1086d`. The harness
builds isolated copies of the library and consumer using that SDK, build,
source and resources. It rewrites the copies' Horizon pin to the selected SDK's
commit, so selecting the wrong release can silently test the wrong engine.
The harness also downloads the pinned mixins archive and checks its SHA-256.
The two-client tests require working LAN loopback and two client processes.

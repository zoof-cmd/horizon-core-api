# Official Horizon release evidence

Snapshot taken 2026-12-23 UTC. This selects a candidate, not a claim that HCA
builds or works against it.

## Release identity

* GitHub's latest non-prerelease is [v0.2.97](https://github.com/horizon-rust/horizon/releases/tag/v0.2.97);
  its own release notes mark it outdated and direct users to Nightly.
* [Nightly](https://github.com/horizon-rust/horizon/releases/tag/nightly),
  published 2026-12-23 20:57:21 UTC, identifies game build
  `fe2aeab55844548807f4d4569ef6d4eae54906b1`. Nightly is mutable: resolve it
  again before downloading and reject a changed build.
* Its retained [source tag](https://github.com/horizon-rust/horizon/tree/nightly-source/2026-12-23-fe2aeab)
  resolves via GitHub commit metadata to the same full SHA.
* [Exact-build SDK release](https://github.com/horizon-rust/horizon/releases/tag/sdk-fe2aeab55844548807f4d4569ef6d4eae54906b1)
  has the same target SHA. Its `sdk.json` says game `26.4.1`, Rust `1.99.1`,
  package format `6`, mixins revision `4b21053b491513f3991272cca1898e39889de06c`
  and patch digest `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
  The latter is a patch digest, not an executable checksum.
* Runtime archive's actual `horizon-prebuilt.json` independently reports the
  same commit, `x86_64-unknown-linux-gnu`, client, release, and
  `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, LLVM 23.1.1.
  HCA currently pins game 26.3, fork commit `dc1086d...`, and different
  mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; these are not interchangeable.
  Official mixin semantics are documented in the selected source at
  `docs/modding/src/concepts/native-route/2-mixins.md`.

## Downloads and verification

Fresh cache: `/home/zoofpc/horizon-official-fe2aeab`. Files were downloaded from
GitHub release asset API (not HCA's old setup script). The following local
SHA-256 values match both GitHub asset metadata and the relevant published
`SHA256SUMS`; `sdk.json` also matches between Nightly and the SDK release.

| Asset | SHA-256 |
| --- | --- |
| `sdk.json` | `89d95a1d806ec4790257a606cad0665437af162654316aa41cfe7546b79d1aee` |
| `api-source.tar.xz` | `f41b6b447e0f49815729dcc9fff5aab565b57076001d6975f099e7bd96d92d44` |
| `api-x86_64-unknown-linux-gnu.tar.xz` | `5709c1b46ac43394b983ba54d12878595d09a9cb5145e04ed60341b12cc59fcc` |
| `engine-x86_64-unknown-linux-gnu.tar.xz` | `fa3a47c9e234795336951f838468ea0c3b1280259a95e0d73cc05c206cc5b49c` |
| `runtime-x86_64-unknown-linux-gnu.tar.xz` | `c25046159fc98930809baf3c9fc4ce229008d63483fec917d8587ffc07a6f7bb` |
| `build-data.tar.xz` | `65e6cbc967f6c8a192e9865b839e25d35f32f5096ef68a66420b8a7cdba03b86` |
| Nightly `horizon-source.tar.gz` | `9dcf4ff2570af60e72d547db2daaf64bd426e3a7370f7441f24efdf50deab6d6` |
| Nightly `horizon-linux-x86_64.tar.gz` | `f234f7bfe496b65426987ba960015c0e77b636ff80d9ad21c2a318ebef09e5be` |

SDK `SHA256SUMS` itself matches GitHub asset digest
`ea0bc73372ba40ad96a0de67b4b02e82af8c3fabd4d4dfdba2e86c27b7e95953`;
Nightly's list matches `fa7e529273dd305f4857403822881eaf2555f1d27f811a6c44f24db75681e834`.
The SDK signature was downloaded but **not cryptographically verified**.
Hash agreement with GitHub is not signature verification; the official builder
must still enforce its normal signature and integrity checks.

All 743 files listed by the runtime's `horizon-prebuilt.json` were located
among the extracted API, engine, runtime and build-data slices, matched their
listed SHA-256, and had no conflicting duplicates. This does not verify other
unlisted files or the game executable against those SDK file hashes.

Reproduction, with only the downloaded subset checked (`--ignore-missing`
does not assert all release assets were downloaded):

```bash
source /root/work/env.sh
cd /home/zoofpc/horizon-official-fe2aeab
sha256sum -c --ignore-missing SHA256SUMS
sha256sum -c --ignore-missing game-SHA256SUMS
python3 - <<'PY'
import hashlib, json, pathlib
p = json.load(open("sdk-runtime/horizon-prebuilt.json"))
roots = [pathlib.Path(d) for d in ("sdk-runtime", "sdk-engine", "sdk-api", "build-data")]
for name, expected in p["files"].items():
    files = [r / name for r in roots if (r / name).is_file()]
    assert files, f"missing: {name}"
    hashes = {hashlib.sha256(f.read_bytes()).hexdigest() for f in files}
    assert hashes == {expected}, f"mismatch/conflict: {name}"
print(f"OK: {len(p['files'])} files; commit {p['commit']}")
PY
```

## Handoff and blockers

* Full official source: `/home/zoofpc/horizon-official-fe2aeab/source/horizon-fe2aeab`.
* Extracted SDK slices: `sdk-api`, `sdk-engine`, `sdk-runtime`, `build-data`,
  and `sdk-source` under that cache. `sdk-assembled` combines them using hard
  links; **treat it as read-only**, since modifying linked files also changes
  the individual extracted slices. `sdk-runtime/horizon-prebuilt.json` is the
  original identity file, not generated locally.
* The host is Linux `aarch64`; this release advertises Linux x86-64 SDK slices,
  not Linux aarch64. Local rustc has the same release/commit but host aarch64
  and LLVM 23.1.5, not the SDK's x86-64/LLVM 23.1.1. Thus binary toolchain
  compatibility and a native build here are **not established**. Use an
  appropriate x86-64 environment and official native builder; do not bypass
  checks. No build or game execution was performed in this investigation.
* This is a Nightly candidate; API and runtime compatibility with HCA and
  platform coverage remain untested. Other architectures' SDK archives and
  Windows/macOS were not downloaded or tested.

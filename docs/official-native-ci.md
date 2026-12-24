# Official native build: reproducible prerequisites and blocker

The official native build is **not** the source check in `tools/check-sdk.sh`.
No successful native build, signature verification, game run, or hosted CI run
is claimed here.

## Why a clean hosted runner cannot finish unattended

At upstream `fe2aeab55844548807f4d4569ef6d4eae54906b1`:

* `launcher/src/native_mods.rs:2549-2554` requires an installed, prepared
  client base before native building. The launcher does not compile the game.
* `docs/launcher-commands.md:80-88` offers preparation from the user's own
  Minecraft install, or `prepare --download`. In `launcher/src/backend.rs:2504-2527`,
  the latter requires a fresh positive ownership check for a signed-in account.
  An empty GitHub-hosted runner has neither an owned installation nor a signed-in
  account. No credentials or Mojang assets are supplied by this repository.
* The mutable `nightly` must still resolve to the pinned build. A retained
  `nightly-source/...` tag is a source tag, not proof an installable signed
  game archive for that build remains available. The launcher must install
  and verify the exact base; if unavailable this is a separate blocker.
* SDK slices are verified by the official launcher against signed
  `SHA256SUMS`, `sdk.json`, and slice hashes (`launcher/src/native_mods/sdk_cache.rs:1-11`).
  Locally pinned SDK archive checksums alone do not establish this.

Reproduce the preparation requirement using a freshly isolated, verified
official launcher on Linux x86-64:

```sh
export HORIZON_LAUNCHER_HOME="$(mktemp -d)"
export HORIZON_LAUNCHER_NO_SELF_UPDATE=1
/absolute/path/to/verified/horizon-launcher install nightly
printf '%s  %s\n' \
  1a55c1e3697b2963cb1a546389d92ca2223d249439a05e6307355025861e76d8 \
  "$HORIZON_LAUNCHER_HOME/versions/nightly/horizon-client" | sha256sum -c -
/absolute/path/to/verified/horizon-launcher instance create hca-ci
/absolute/path/to/verified/horizon-launcher prepare --version nightly --download
```

Without a signed-in account owning Minecraft, the last command must refuse;
do not work around it with fabricated preparation. With the owner's install,
`prepare --version nightly --minecraft /path/to/owned/minecraft` is the
documented alternative. Installation itself may refuse if Nightly changed or
is unavailable. Verify the pinned game identity before proceeding.

## Native build after legitimate preparation

Obtain and verify the official launcher through Horizon's authenticated
distribution process; this repository does not yet automate its secure
bootstrap. Use a disposable, dedicated launcher home and an instance created
there, with the exact pinned official build installed and prepared. Read the
mod and dependency sources before consenting to native code:

```sh
export HORIZON_LAUNCHER_HOME=/absolute/disposable/launcher-home
export HCA_LAUNCHER=/absolute/path/to/verified/horizon-launcher
export HCA_RELEASE=nightly HCA_INSTANCE=hca-ci
HCA_TRUST_NATIVE_CODE=1 bash tools/official-native-build.sh
```

The script checks the exact published base binaries before invoking the
launcher with `--trust-native-code`. The official launcher enforces its SDK
signature, integrity and lock rules; the script does not alter them. It checks
the build record's base, commit, architecture, omitted list and all five mod
IDs and digests. A failure or an omitted mod is a failure, never a skip. The
output remains in the isolated launcher home. The script has not been run
against a real launcher here.

For a hosted CI job, supply a genuinely verified launcher and authorized
Minecraft preparation through an approved protected environment or use an
appropriately isolated runner with those prerequisites. Do not expose account
credentials or private game files to untrusted pull-request code or artifacts.
This requires operator configuration; the repository alone cannot supply it.

At `685c47af`, `.github/workflows/build.yml` also has a duplicate `run` key
in the release job and an empty preceding step (lines 122–131). That workflow
must be repaired by the source-check CI owner before any job in it can run.
This task does not modify that existing workflow.

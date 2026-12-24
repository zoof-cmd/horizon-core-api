#!/usr/bin/env bash
# Source compatibility only. Native linking and signature checks belong to the launcher.
set -euo pipefail
cache=${1:?usage: tools/check-sdk.sh CACHE_ROOT}
root=$(cd "$(dirname "$0")/.." && pwd)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
python3 "$root/tools/fetch-sdk.py" "$cache" --extract "$scratch/sdk"
cd "$root"
# Use one SDK path for every crate. Only scratch manifests get launcher dependencies.
python3 - "$scratch" <<'PY'
import json, shutil, sys, tomllib
from pathlib import Path

work = Path(sys.argv[1]).resolve()
sdk = json.loads((work / 'sdk/sdk.json').read_text())
api = work / 'sdk/api/crates/horizon-mod-api'
pins = dict(game=sdk['build']['game'], horizon=sdk['build']['commit'], mixins=sdk['mixins']['rev'])
for manifest in [Path('mod/horizon-mod.toml'), *sorted(Path('examples').rglob('horizon-mod.toml'))]:
    info = tomllib.loads(manifest.read_text())
    for key, value in pins.items():
        if info['native'].get(key) != value:
            sys.exit(f'{manifest}: expected native.{key} = {value}')
    dest = work / 'check' / manifest.parent.name
    shutil.copytree(manifest.parent, dest, ignore=shutil.ignore_patterns('.horizon', 'target'))
    cargo = dest / 'Cargo.toml'
    text = cargo.read_text().replace('.horizon/sdk/api/crates/horizon-mod-api', str(api))
    if dest.name != 'mod':
        version = info['dependencies']['horizon_core_api']
        text += f'\n[dependencies.horizon-core-api]\npath = "../mod"\nversion = {json.dumps(version)}\n'
    cargo.write_text(text)
members = sorted(p.name for p in (work / 'check').iterdir() if p.is_dir())
(work / 'check/Cargo.toml').write_text(f'[workspace]\nresolver = "3"\nmembers = {json.dumps(members)}\n')
shutil.copyfile('mod/Cargo.lock', work / 'check/Cargo.lock')
PY
# The packaged lock omits SDK transitive dependencies. Allow additions in scratch,
# but reject any substitution of a pinned registry package before compiling.
cargo metadata --manifest-path "$scratch/check/Cargo.toml" --format-version 1 >/dev/null
python3 - "$scratch/check/Cargo.lock" <<'PY'
import sys, tomllib
from pathlib import Path

def packages(lock):
    return {(p['name'], p['version'], p['source'], p['checksum'])
            for p in tomllib.loads(Path(lock).read_text())['package'] if 'source' in p}

missing = packages('mod/Cargo.lock') - packages(sys.argv[1])
if missing:
    sys.exit(f'Registry lock drift: {missing}')
PY
cargo check --workspace --locked --manifest-path "$scratch/check/Cargo.toml"

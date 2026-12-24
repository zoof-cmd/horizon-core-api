#!/usr/bin/env python3
"""Fetch the pinned official Linux client SDK into a commit-scoped archive cache."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import tarfile
import tempfile
import urllib.request

COMMIT = 'fe2aeab55844548807f4d4569ef6d4eae54906b1'
SUMS = 'ea0bc73372ba40ad96a0de67b4b02e82af8c3fabd4d4dfdba2e86c27b7e95953'
BASE = f'https://github.com/horizon-rust/horizon/releases/download/sdk-{COMMIT}'
TARGET = 'x86_64-unknown-linux-gnu'


def verify(path, digest):
    with path.open('rb') as f:
        if hashlib.file_digest(f, 'sha256').hexdigest() != digest:
            raise SystemExit(f'SHA-256 mismatch: {path}')


def fetch(cache, name, digest):
    path = cache / name
    if not path.exists():
        with tempfile.TemporaryDirectory(dir=cache) as temp:
            tmp = Path(temp) / name
            with urllib.request.urlopen(f'{BASE}/{name}', timeout=120) as src, tmp.open('wb') as dst:
                shutil.copyfileobj(src, dst)
            verify(tmp, digest)
            tmp.replace(path)
    else:
        verify(path, digest)
    return path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('cache_root', type=Path, help='parent of the commit directory')
    parser.add_argument('--extract', type=Path, help='new directory for API sources and prebuilt SDK')
    args = parser.parse_args()
    cache = args.cache_root / COMMIT
    cache.mkdir(parents=True, exist_ok=True)
    sums = fetch(cache, 'SHA256SUMS', SUMS)
    hashes = {name: sha for sha, name in map(str.split, sums.read_text().splitlines())}
    sdk = json.loads(fetch(cache, 'sdk.json', hashes['sdk.json']).read_bytes())
    if sdk['build']['commit'] != COMMIT:
        raise SystemExit('Unexpected sdk.json build')
    slices = ['api-source', 'build-data', f'api-{TARGET}', f'engine-{TARGET}', f'runtime-{TARGET}']
    for part in slices:
        name = f'{part}.tar.xz'
        fetch(cache, name, hashes[name])
    with tarfile.open(cache / f'runtime-{TARGET}.tar.xz') as archive:
        runtime = json.load(archive.extractfile('./horizon-prebuilt.json'))
    if (runtime['commit'], runtime['target'], runtime['side'], runtime['package_format']) != (
            COMMIT, TARGET, 'client', sdk['package_format']):
        raise SystemExit('Unexpected horizon-prebuilt.json build')
    if args.extract:
        out = args.extract
        out.mkdir()
        shutil.copyfile(cache / 'sdk.json', out / 'sdk.json')
        for part in slices:
            with tarfile.open(cache / f'{part}.tar.xz') as archive:
                archive.extractall(out / ('api' if part == 'api-source' else 'prebuilt'), filter='data')
        for name, digest in runtime['files'].items():
            verify(out / 'prebuilt' / name, digest)
    print(f'Official Horizon SDK {COMMIT}: {cache}')


if __name__ == '__main__':
    main()

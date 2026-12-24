#!/usr/bin/env python3
"""Fail unless an official launcher build kept exactly the requested mods."""
import json
from pathlib import Path
import sys

EXPECTED = {'horizon_core_api', 'hca_consumer', 'kapibaramod', 'neoteleport', 'vertigoes'}
COMMIT = 'fe2aeab55844548807f4d4569ef6d4eae54906b1'


def check(record, base):
    if not isinstance(record, dict):
        raise ValueError('invalid native build record')
    if (record.get('base'), record.get('horizon'), record.get('target'),
            record.get('rust_target')) != (base, COMMIT, 'client', 'x86_64-unknown-linux-gnu'):
        raise ValueError('native build identity does not match requested base and target')
    if record.get('left_out') != []:
        raise ValueError('native build omitted mods or did not record omissions')
    mods = record.get('mods')
    if not isinstance(mods, list) or any(not isinstance(m, dict) for m in mods):
        raise ValueError('missing or invalid mod inventory')
    ids = [m.get('id') for m in mods]
    if len(ids) != len(EXPECTED) or set(ids) != EXPECTED:
        raise ValueError(f'unexpected mod inventory: {ids!r}')
    if any(not isinstance(m.get('sha256'), str) or len(m['sha256']) != 64
           or any(c not in '0123456789abcdef' for c in m['sha256']) for m in mods):
        raise ValueError('missing or invalid mod digest')


if __name__ == '__main__':
    if len(sys.argv) != 3:
        sys.exit('usage: check-native-receipt.py RECEIPT BASE')
    try:
        check(json.loads(Path(sys.argv[1]).read_text()), sys.argv[2])
    except (OSError, ValueError, TypeError) as exc:
        sys.exit(f'FAIL: {exc}')
    print('PASS: native receipt identifies the exact base and all five mods')

#!/usr/bin/env python3
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('receipt', Path(__file__).with_name('check-native-receipt.py'))
receipt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(receipt)


class ReceiptTest(unittest.TestCase):
    def setUp(self):
        self.record = {'base': 'nightly', 'horizon': receipt.COMMIT, 'target': 'client',
                       'rust_target': 'x86_64-unknown-linux-gnu', 'left_out': [],
                       'mods': [{'id': i, 'sha256': 'a' * 64} for i in sorted(receipt.EXPECTED)]}

    def test_complete(self):
        receipt.check(self.record, 'nightly')

    def test_wrong_base_or_commit(self):
        with self.assertRaises(ValueError):
            receipt.check(self.record, 'other')
        self.record['horizon'] = '0' * 40
        with self.assertRaises(ValueError):
            receipt.check(self.record, 'nightly')

    def test_omitted_and_duplicate(self):
        self.record['left_out'] = [{'id': 'hca_consumer'}]
        with self.assertRaises(ValueError):
            receipt.check(self.record, 'nightly')
        self.record['left_out'] = []
        self.record['mods'][0] = self.record['mods'][1]
        with self.assertRaises(ValueError):
            receipt.check(self.record, 'nightly')

    def test_missing_inventory_or_digest(self):
        self.record['mods'][0].pop('sha256')
        with self.assertRaises(ValueError):
            receipt.check(self.record, 'nightly')
        self.record.pop('mods')
        with self.assertRaises(ValueError):
            receipt.check(self.record, 'nightly')


if __name__ == '__main__':
    unittest.main()

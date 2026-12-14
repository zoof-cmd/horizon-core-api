import contextlib
import io
import tempfile
import unittest
from pathlib import Path

import group5_job_nbt as inventory


class InventoryTests(unittest.TestCase):
    def test_method_body_is_bounded_and_handles_nested_blocks(self):
        source = """
        public CompoundTag serializeNBT() {
            if (ready) { compound.putInt(TAG_READY, 1); }
            return compound;
        }
        public void other() { compound.putInt(TAG_NOT_JOB, 1); }
        """
        body = inventory.method_body(source, "serializeNBT")
        self.assertIn("TAG_READY", body)
        self.assertNotIn("TAG_NOT_JOB", body)

    def test_inventory_resolves_inherited_calls_and_does_not_expand_unknown_keys(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            jobs = root / "com/minecolonies/core/colony/jobs"
            jobs.mkdir(parents=True)
            constants = root / "com/minecolonies/api/util/constant/NbtTagConstants.java"
            constants.parent.mkdir(parents=True)
            constants.write_text('String TAG_BASE = "base";', encoding="utf-8")
            (jobs / "AbstractJob.java").write_text(
                "class AbstractJob<T extends Object> { public CompoundTag serializeNBT() "
                "{ compound.putInt(TAG_BASE, 0); return compound; } }", encoding="utf-8")
            (jobs / "JobExample.java").write_text(
                "class JobExample extends AbstractJob<Object> { public void deserializeNBT(CompoundTag compound) "
                "{ compound.getInt(TAG_UNKNOWN); } }", encoding="utf-8")
            registry = root / "registry.rs"
            registry.write_text("\n".join(
                f'JobEntry {{ id: "minecolonies:job{i}", java_class: "JobExample" }}'
                for i in range(51)), encoding="utf-8")
            previous = inventory.REGISTRY
            inventory.REGISTRY = registry
            try:
                output = io.StringIO()
                with contextlib.redirect_stdout(output):
                    inventory.main(root)
            finally:
                inventory.REGISTRY = previous
            self.assertIn('TAG_BASE = "base"', output.getvalue())
            self.assertIn("compound.getInt(TAG_UNKNOWN)", output.getvalue())
            self.assertIn("Регистраций: 51", output.getvalue())


if __name__ == "__main__":
    unittest.main()

import tempfile
import unittest
from pathlib import Path

import group6_methods
from group6_review_research import REVIEWED as RESEARCH_REVIEWED


class Group6MethodsTest(unittest.TestCase):
    def test_research_review_is_preserved_by_renderer(self):
        self.assertEqual(len(RESEARCH_REVIEWED), 104)
        self.assertEqual(group6_methods.STATUS[("GlobalResearchTree", "getPrimaryResearch")][0], "перенесено")

    def test_unknown_method_is_not_claimed_as_ported(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            directory = root / "core/quests"
            directory.mkdir(parents=True)
            (directory / "Unported.java").write_text(
                "public class Unported { public void serializeNBT() {} public void example() {} }",
                encoding="utf-8",
            )
            result = group6_methods.render(root)
            self.assertIn("| `core/quests/Unported.java` | `example` | не проверено |", result)
            self.assertIn("| `core/quests/Unported.java` | `serializeNBT` | не проверено |", result)

    def test_explicitly_reviewed_method_is_partial(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            directory = root / "core/quests"
            directory.mkdir(parents=True)
            (directory / "QuestManager.java").write_text(
                "public class QuestManager { public void onColonyTick() {} }", encoding="utf-8"
            )
            self.assertIn("| `onColonyTick` | частично |", group6_methods.render(root))


if __name__ == "__main__":
    unittest.main()

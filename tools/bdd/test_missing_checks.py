# SPDX-License-Identifier: GPL-2.0-only
"""Tests for the scenarios without a check in the coverage report (#4405)."""

import json
import unittest
from pathlib import Path

from behavior_cli import report_summary
from behavior_ledger import read_missing_checks

SURFACING = {"scenarios": 1609, "scenarios_without_a_check": 700}


class FakeScenarioTool:
    def __init__(self, answer: object) -> None:
        self.answer = answer
        self.commands: list[list[str]] = []

    def __call__(self, root: Path, command: list[str]) -> str:
        self.commands.append(command)
        return json.dumps(self.answer)


class MissingCheckTests(unittest.TestCase):
    def test_report_has_the_scenarios_without_a_check_of_each_area(self) -> None:
        tool = FakeScenarioTool({"areas": {"advanced-surfacing": SURFACING}})
        checks = read_missing_checks(Path("."), Path("/source"), tool)
        ledger = {"source_revision": "source-1", "orphaned_classifications": []}
        report = report_summary(ledger, [], "app", checks)
        self.assertEqual(report["missing_checks"]["areas"]["advanced-surfacing"], SURFACING)
        self.assertEqual(tool.commands[0][-2:], ["scenario-checks", "/source"])

    def test_an_answer_without_areas_is_refused(self) -> None:
        with self.assertRaisesRegex(ValueError, "scenario checks areas"):
            read_missing_checks(Path("."), Path("/source"), FakeScenarioTool({}))


if __name__ == "__main__":
    unittest.main()

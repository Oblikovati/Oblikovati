#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-only
"""Print the cause and the stack of each different crash that macOS recorded.

A process that calls abort() inside a system framework writes no message to its output (#4430).
Example: `python3 -I tools/bootstrap/macos_crash_reports.py` after a failed native test run.
"""

import json
import sys
from pathlib import Path

REPORTS = Path.home() / "Library/Logs/DiagnosticReports"
SHOWN_CRASHES = 6
SHOWN_FRAMES = 40


def read_report(path: Path) -> dict:
    """The body of an .ips file: its first line is a header, and the rest is one JSON object."""
    return json.loads(path.read_text(encoding="utf-8").split("\n", 1)[1])


def stack_of(report: dict) -> list[str]:
    """The frames of the thread that crashed, with the name of the image of each one."""
    images = report.get("usedImages", [])
    thread = report["threads"][report.get("faultingThread", 0)]
    return [
        f"{images[frame['imageIndex']].get('name', '?')}: {frame.get('symbol', '?')}"
        for frame in thread["frames"][:SHOWN_FRAMES]
    ]


def describe(report: dict) -> str:
    """The exception, the messages of the frameworks, and the stack."""
    lines = [json.dumps(report.get(key)) for key in ("exception", "termination", "asi")]
    return "\n".join([*lines, *(f"  {frame}" for frame in stack_of(report))])


def different_crashes(paths: list[Path]) -> dict[str, str]:
    """One file name for each different description, in the order of the names."""
    crashes: dict[str, str] = {}
    for path in sorted(paths):
        try:
            crashes.setdefault(describe(read_report(path)), path.name)
        except (IndexError, KeyError, TypeError, ValueError) as error:
            print(f"{path.name}: expected a macOS crash report: {error!r}", file=sys.stderr)
    return crashes


def main() -> None:
    paths = list(REPORTS.glob("*.ips"))
    crashes = different_crashes(paths)
    print(f"{len(paths)} crash reports, {len(crashes)} different ones, in {REPORTS}")
    for text, name in list(crashes.items())[:SHOWN_CRASHES]:
        print(f"\n== {name}\n{text}")


if __name__ == "__main__":
    main()

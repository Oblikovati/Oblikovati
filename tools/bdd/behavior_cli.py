#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-only
"""Report, generate, or enforce the scenario behavior ledger."""

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Callable, Mapping

from behavior_ledger import (
    CLASSIFICATIONS,
    INVENTORY,
    ROOT,
    application_state,
    incomplete_baseline_backlog,
    read_json,
    read_missing_checks,
    reconcile,
    require_classified,
    require_list,
    require_object,
    summarize,
    verify_current_receipt,
    verify_inputs,
    write_ledger,
)
from behavior_evidence import check_receipt_integrity, verify_receipt
from behavior_backlog import feature_backlog
from behavior_queue import scenario_queue
from provenance_policy import load_trust_policy
from verify_snapshot import restore_snapshot


def _build_receipt_checker(
    trust_policy_path: Path | None,
) -> Callable[[Path, object, Mapping[str, object], str, str], None]:
    if trust_policy_path is None:
        return verify_current_receipt
    policy = load_trust_policy(trust_policy_path)
    return lambda root, art, row, rev, app: verify_receipt(
        root, art, row, rev, app, trust_policy=policy
    )


def _reconcile_current_ledger(
    checkout: Path, trust_policy_path: Path | None
) -> tuple[dict[str, object], str]:
    inventory = require_object(read_json(INVENTORY), "inventory")
    verify_inputs(ROOT, checkout, inventory)
    commit, clean = application_state(ROOT)
    receipt_check = _build_receipt_checker(trust_policy_path)
    ledger = reconcile(
        inventory, read_json(CLASSIFICATIONS), commit, clean, ROOT, receipt_check, check_receipt_integrity
    )
    if application_state(ROOT) != (commit, clean):
        raise ValueError("application inputs: expected unchanged Git state during ledger generation")
    return ledger, commit


def report_summary(
    ledger: Mapping[str, object], rows: list[object], commit: str, checks: Mapping[str, object]
) -> dict[str, object]:
    """Collect the report of all areas; for example, report_summary(ledger, rows, commit, checks)."""
    return {
        "source_revision": ledger["source_revision"],
        "application_commit": commit,
        "areas": summarize(rows, "area"),
        "missing_checks": checks,
        "milestones": summarize(rows, "milestone"),
        "incomplete_baseline_backlog": incomplete_baseline_backlog(rows),
        "orphaned_classifications": ledger["orphaned_classifications"],
    }


def _dispatch_ledger_action(
    action: str, ledger: dict[str, object], output: Path | None, commit: str, checkout: Path
) -> None:
    if action == "check":
        check_generated(ledger, read_json(ROOT / "architecture/rust-port/behavior-ledger.json"))
    if action == "generate":
        if output is None:
            raise ValueError("ledger output None: expected --output for generate")
        write_ledger(output, ledger)
        return
    rows = require_list(ledger["scenarios"], "ledger scenarios")
    if action == "backlog":
        print(json.dumps(feature_backlog(rows), indent=2))
        return
    if action == "queue":
        queue = scenario_queue(rows)
        queue.update(source_revision=ledger["source_revision"], application_commit=commit)
        print(json.dumps(queue, indent=2))
        return
    checks = read_missing_checks(ROOT, checkout)
    print(json.dumps(report_summary(ledger, rows, commit, checks), indent=2))


def execute(
    action: str,
    checkout: Path,
    output: Path | None,
    trust_policy_path: Path | None = None,
) -> None:
    """Run one ledger operation; for example, execute('report', checkout, None)."""
    ledger, commit = _reconcile_current_ledger(checkout, trust_policy_path)
    _dispatch_ledger_action(action, ledger, output, commit, checkout)


def check_generated(ledger: dict[str, object], expected: object) -> None:
    """Check generated rows and classifications; for example, check_generated(ledger, saved)."""
    if expected != ledger:
        raise ValueError("checked-in behavior ledger: expected current generated rows")
    require_classified(ledger)


def main() -> None:
    """Run the CLI; for example, `python3 -B tools/bdd/behavior_cli.py check`."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("report", "check", "generate", "backlog", "queue"))
    parser.add_argument("checkout", type=Path, nargs="?")
    parser.add_argument("--output", type=Path)
    parser.add_argument("--trust-policy", type=Path)
    args = parser.parse_args()
    if args.checkout is not None:
        execute(args.action, args.checkout, args.output, args.trust_policy)
        return
    with tempfile.TemporaryDirectory(prefix="oblikovati-scenarios-") as folder:
        checkout = Path(folder) / "checkout"
        restore_snapshot(checkout)
        execute(args.action, checkout, args.output, args.trust_policy)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"behavior ledger: {error}", file=sys.stderr)
        raise SystemExit(1) from error

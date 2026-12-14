// SPDX-License-Identifier: GPL-2.0-only
//! Typed wrappers over `tools/bdd/{behavior_cli,feature_progress,inventory,verify_snapshot}.py`.

use super::args::parse_sync;
use crate::{
    process::{BuildResult, Runner},
    quality,
};
use std::{
    io::{self, Write},
    path::Path,
};

const PINNED_PROGRESS_SNIPPET: &str = "import json, sys, tempfile; from pathlib import Path; \
sys.path.insert(0, 'tools/bdd'); \
import feature_progress, verify_snapshot; \
tmp = tempfile.TemporaryDirectory(prefix='oblikovati-progress-'); \
checkout = Path(tmp.name) / 'checkout'; \
verify_snapshot.restore_snapshot(checkout); \
records = json.loads(feature_progress.RESULTS.read_text(encoding='utf-8')); \
print(json.dumps(feature_progress.report_progress(checkout, records), indent=2, sort_keys=True)); \
tmp.cleanup()";

/// Run `behavior_cli.py <queue|backlog|report>` using an auto-restored verified pinned snapshot.
pub(crate) fn run_cli(root: &Path, runner: &dyn Runner, action: &str) -> BuildResult<()> {
    let executable = current_tool_path()?;
    let python = python_bin();
    let output = runner.output_env(
        root,
        python,
        &["-B", "tools/bdd/behavior_cli.py", action],
        &[
            ("OBK_SCENARIO_LEDGER_TOOL", &executable),
            ("PYTHONUTF8", "1"),
        ],
    )?;
    write_stdout(&output)
}

/// Run the full behavior ledger check (Python 3.11+, `tools/bdd` unit tests, and `behavior_cli.py check`).
pub(crate) fn run_check(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    quality::gate_behavior_ledger(root, runner)
}

/// Run `feature_progress.py` against `<live-dir>` or an auto-restored temporary pinned checkout.
pub(crate) fn run_progress(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    let py_args: Vec<&str> = match args {
        [] => vec!["-B", "-c", PINNED_PROGRESS_SNIPPET],
        [live_dir] if !live_dir.starts_with('-') => {
            vec!["-B", "tools/bdd/feature_progress.py", live_dir]
        }
        _ => {
            return Err(format!(
                "bdd progress {args:?}: expected optional <live-dir>"
            ));
        }
    };
    write_stdout(&runner.output(root, python_bin(), &py_args)?)
}

/// Run `inventory.py <live-dir> --baseline <path> [--update]` for weekly scenario triage.
pub(crate) fn run_sync(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    let opts = parse_sync(args)?;
    let python = python_bin();
    let mut cmd = vec![
        "-B",
        "tools/bdd/inventory.py",
        &opts.live_dir,
        "--baseline",
        &opts.baseline,
    ];
    if opts.update {
        cmd.push("--update");
    }
    let out = runner.output(root, python, &cmd)?;
    write_stdout(&out)
}

pub(crate) fn write_stdout(text: &str) -> BuildResult<()> {
    let mut out = io::stdout().lock();
    write_stdout_to(&mut out, text)
}

pub(crate) fn write_stdout_to(writer: &mut impl Write, text: &str) -> BuildResult<()> {
    match writer.write_all(text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(err) => Err(format!("stdout write: {err}")),
    }
}

pub(crate) fn python_bin() -> &'static str {
    if cfg!(windows) { "python" } else { "python3" }
}

fn current_tool_path() -> BuildResult<String> {
    let tool = std::env::current_exe()
        .map_err(|err| format!("ledger generator: expected current executable: {err}"))?;
    tool.to_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("ledger generator {tool:?}: expected UTF-8 executable path"))
}

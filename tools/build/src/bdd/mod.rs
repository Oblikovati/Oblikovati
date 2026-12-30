// SPDX-License-Identifier: GPL-2.0-only
//! Unified BDD scenario workflows (`cargo xtask bdd queue|backlog|report|check|progress|sync|steps|run|capture`).

mod application;
mod args;
mod comparison;
mod compositor;
mod job_reports;
mod jobs;
mod ledger;
mod live_results;
mod machine_slots;
mod result_store;
mod runner;
mod summary;
#[cfg(test)]
mod tests;

use crate::process::{BuildResult, Runner};
use std::path::Path;

/// Dispatch `cargo xtask bdd <subcommand> ...`.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    match args {
        [action @ ("queue" | "backlog" | "report")] => ledger::run_cli(root, runner, action),
        ["check"] => ledger::run_check(root, runner),
        ["progress", rest @ ..] => ledger::run_progress(root, runner, rest),
        ["sync", rest @ ..] => ledger::run_sync(root, runner, rest),
        ["steps", rest @ ..] => runner::run_steps(root, runner, &args::parse_steps(rest)?),
        ["run", rest @ ..] => runner::run_native(root, runner, &args::parse_run(rest)?),
        ["capture", rest @ ..] => runner::run_capture(root, runner, &args::parse_capture(rest)?),
        _ => Err(format!(
            "bdd {args:?}: expected queue|backlog|report|check|progress [<live-dir>]|sync <live-dir>|steps|run|capture"
        )),
    }
}

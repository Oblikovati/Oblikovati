// SPDX-License-Identifier: GPL-2.0-only
//! Single-source dependency pin verification, security audit, and atomic bump (`cargo xtask deps`).

pub(crate) mod audit;
pub(crate) mod bump;
pub(crate) mod sync;

use crate::process::{BuildResult, Runner};
use std::path::Path;

/// Options for `cargo xtask deps check`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CheckOptions {
    pub(crate) online: bool,
    pub(crate) skip_advisories: bool,
    pub(crate) strict_advisories: bool,
}

/// Dispatch `cargo xtask deps <check|bump ...>`.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    match args {
        ["check", rest @ ..] => {
            let opts = parse_check_args(rest)?;
            check(root, runner, &opts)
        }
        ["bump", target, version, revision] => bump::bump(root, runner, target, version, revision),
        _ => Err(format!(
            "deps {args:?}: expected `check [--online] [--skip-advisories] [--strict-advisories]` or `bump <api|martensite> <version> <revision>`"
        )),
    }
}

/// Run full pin parity, license boundary, optional online release attestation, and advisory checks.
pub(crate) fn check(root: &Path, runner: &dyn Runner, opts: &CheckOptions) -> BuildResult<()> {
    sync::check_workspace_pins(root)?;
    audit::check_policies(root, runner, opts)?;
    println!("Dependency pin sync and policy check passed.");
    Ok(())
}

pub(crate) fn parse_check_args(args: &[&str]) -> BuildResult<CheckOptions> {
    let mut opts = CheckOptions::default();
    for &flag in args {
        apply_check_flag(flag, &mut opts)?;
    }
    Ok(opts)
}

fn apply_check_flag(flag: &str, opts: &mut CheckOptions) -> BuildResult<()> {
    match flag {
        "--online" => opts.online = true,
        "--skip-advisories" => opts.skip_advisories = true,
        "--strict-advisories" => opts.strict_advisories = true,
        other => {
            return Err(format!(
                "deps check {other:?}: expected [--online] [--skip-advisories] [--strict-advisories]"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

// SPDX-License-Identifier: GPL-2.0-only
//! License policy, upstream release attestation, `cargo deny`, and `cargo audit` checks.

use super::CheckOptions;
use crate::{
    cargo_tree, dependencies,
    process::{BuildResult, Runner, execute},
    release_config,
};
use std::path::Path;

/// Run license boundary checks, optional online upstream attestation, and advisory checks.
pub(crate) fn check_policies(
    root: &Path,
    runner: &dyn Runner,
    opts: &CheckOptions,
) -> BuildResult<()> {
    let _ = cargo_tree::inventory(root, runner)?;
    if opts.online {
        verify_upstream_releases(root, runner)?;
    }
    if !opts.skip_advisories {
        run_advisories(root, runner, opts)?;
    }
    Ok(())
}

fn verify_upstream_releases(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let config = release_config::load(root)?;
    for dependency in [&config.api, &config.kernel] {
        let names = dependencies::locked_crates(&root.join("Cargo.lock"), dependency)?;
        dependencies::verify_release(root, runner, dependency, &names)?;
    }
    Ok(())
}

fn run_advisories(root: &Path, runner: &dyn Runner, opts: &CheckOptions) -> BuildResult<()> {
    run_cargo_deny(root, runner, opts)?;
    run_cargo_audit(root, runner, opts)
}

fn run_cargo_deny(root: &Path, runner: &dyn Runner, opts: &CheckOptions) -> BuildResult<()> {
    let has_config = root.join("deny.toml").is_file();
    if !has_config && !opts.strict_advisories {
        return Ok(());
    }
    if runner
        .output(root, "cargo", &["deny", "--version"])
        .is_err()
    {
        return Err(
            "deps check: `cargo-deny` is required when deny.toml or --strict-advisories is enabled"
                .into(),
        );
    }
    let args: &[&str] = if opts.online {
        &["cargo", "deny", "--all-features", "check"]
    } else {
        &["cargo", "deny", "--offline", "--all-features", "check"]
    };
    execute(runner, root, args)
}

fn run_cargo_audit(root: &Path, runner: &dyn Runner, opts: &CheckOptions) -> BuildResult<()> {
    if runner
        .output(root, "cargo", &["audit", "--version"])
        .is_err()
    {
        if opts.strict_advisories {
            return Err("deps check: `cargo-audit` is required with --strict-advisories".into());
        }
        println!("Note: cargo-audit not installed; skipping advisory check.");
        return Ok(());
    }
    let args: &[&str] = if opts.online {
        &["cargo", "audit"]
    } else {
        &["cargo", "audit", "--no-fetch"]
    };
    execute(runner, root, args)
}

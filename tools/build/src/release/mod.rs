// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end release lifecycle (`cargo xtask release <preflight|request|rehearse|package|mac-bundle|collect|verify|publish|clean>`).

pub(crate) mod clean;
pub(crate) mod lifecycle;
pub(crate) mod preflight;

use crate::{
    driver,
    process::{BuildResult, Runner},
};
use std::path::Path;

/// Dispatch `cargo xtask release <subcommand> ...`.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    match args {
        ["preflight", mode, rest @ ..] => preflight::run_preflight_cli(root, runner, mode, rest),
        ["request", channel, rest @ ..] => preflight::run_request_cli(root, runner, channel, rest),
        ["rehearse", rest @ ..] => lifecycle::run_rehearse_cli(root, runner, rest),
        ["package", target, version, rest @ ..] => {
            lifecycle::run_package_cli(root, runner, target, version, rest)
        }
        ["mac-bundle", version, rest @ ..] => {
            lifecycle::run_mac_bundle_cli(root, runner, version, rest)
        }
        ["collect", version, input, output] => {
            driver::collect(root, runner, version, Path::new(input), Path::new(output))
        }
        ["verify", version, output] => {
            driver::verify_release(root, runner, version, Path::new(output))
        }
        ["publish", channel, rest @ ..] => lifecycle::run_publish_cli(root, runner, channel, rest),
        ["clean", rest @ ..] => clean::run_clean_cli(root, runner, rest),
        _ => Err(format!(
            "release {args:?}: expected preflight|request|rehearse|package|mac-bundle|collect|verify|publish|clean"
        )),
    }
}

#[cfg(test)]
mod tests;

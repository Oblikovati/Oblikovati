// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end release lifecycle (`cargo xtask release <preflight|request|rehearse|package|mac-bundle|collect|verify|publish|clean>`).

pub(crate) mod clean;
pub(crate) mod lifecycle;
pub(crate) mod manifest_cli;
pub(crate) mod merge_feeds;
pub(crate) mod preflight;
pub(crate) mod publish;
mod publish_manifests;
pub(crate) mod verify_upgrade;
mod verify_upgrade_flow;
mod verify_upgrade_platform;

use crate::{
    driver,
    platform::ReleasePlatform,
    process::{BuildResult, Runner},
};
use std::path::Path;

/// Dispatch `cargo xtask release <subcommand> ...`.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    match args {
        ["preflight", mode, rest @ ..] => preflight::run_preflight_cli(root, runner, mode, rest),
        ["request", channel, rest @ ..] => preflight::run_request_cli(root, runner, channel, rest),
        ["rehearse", rest @ ..] => lifecycle::run_rehearse_cli(root, runner, rest),
        ["package", target, ver, rest @ ..] => {
            lifecycle::run_package_cli(root, runner, target, ver, rest)
        }
        ["mac-bundle", ver, rest @ ..] => lifecycle::run_mac_bundle_cli(root, runner, ver, rest),
        ["clean", rest @ ..] => clean::run_clean_cli(root, runner, rest),
        _ => dispatch_distribution(root, runner, args),
    }
}

fn dispatch_distribution(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    match args {
        ["collect", ver, input, output, rest @ ..] => {
            let f = parse_optional_platform("collect", rest)?;
            driver::collect_for_platform(root, runner, ver, f, Path::new(input), Path::new(output))
        }
        ["verify", ver, output, rest @ ..] => {
            let f = parse_optional_platform("verify", rest)?;
            driver::verify_release_for_platform(root, runner, ver, f, Path::new(output))
        }
        ["publish", channel, rest @ ..] => publish::run_publish_cli(root, runner, channel, rest),
        ["merge-feeds", rest @ ..] => merge_feeds::run_merge_feeds_cli(root, rest),
        ["sign-manifest", rest @ ..] => manifest_cli::run_sign_cli(root, rest),
        ["verify-manifest", rest @ ..] => manifest_cli::run_verify_cli(root, rest),
        _ => dispatch_package_repos(root, runner, args),
    }
}

fn dispatch_package_repos(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    match args {
        ["apt-repo", rest @ ..] => crate::linux_repo::run_apt_cli(root, runner, rest),
        ["rpm-repo", rest @ ..] => crate::linux_repo::run_rpm_cli(root, runner, rest),
        ["aur", rest @ ..] => crate::linux_repo::run_aur_cli(root, rest),
        ["winget", rest @ ..] => crate::windows_msi::winget::run_winget_cli(root, rest),
        ["homebrew-cask", rest @ ..] => crate::macos_pkg::cask::run_cask_cli(root, rest),
        ["verify-upgrade", rest @ ..] => verify_upgrade::run_verify_upgrade_cli(root, runner, rest),
        _ => Err(format!(
            "release {args:?}: expected preflight|request|rehearse|package|mac-bundle|collect|verify|publish|merge-feeds|sign-manifest|verify-manifest|apt-repo|rpm-repo|aur|winget|homebrew-cask|verify-upgrade|clean"
        )),
    }
}

fn parse_optional_platform(subcmd: &str, rest: &[&str]) -> BuildResult<ReleasePlatform> {
    match rest {
        [] => Ok(ReleasePlatform::All),
        ["--platform", raw] => ReleasePlatform::parse(raw),
        _ => Err(format!(
            "release {subcmd} {rest:?}: expected optional --platform <all|linux|windows|macos>"
        )),
    }
}

#[cfg(test)]
mod platform_release_tests;
#[cfg(test)]
mod tests;

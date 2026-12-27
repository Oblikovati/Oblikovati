// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    distribution::sha256,
    process::{BuildResult, Runner, execute},
    tree::write_text,
};
use std::path::Path;

const ACTIONLINT_ASSETS: &[(&str, &str, &str, &str)] = &[
    (
        "linux",
        "x86_64",
        "linux_amd64.tar.gz",
        "023070a287cd8cccd71515fedc843f1985bf96c436b7effaecce67290e7e0757",
    ),
    (
        "linux",
        "aarch64",
        "linux_arm64.tar.gz",
        "401942f9c24ed71e4fe71b76c7d638f66d8633575c4016efd2977ce7c28317d0",
    ),
    (
        "macos",
        "x86_64",
        "darwin_amd64.tar.gz",
        "28e5de5a05fc558474f638323d736d822fff183d2d492f0aecb2b73cc44584f5",
    ),
    (
        "macos",
        "aarch64",
        "darwin_arm64.tar.gz",
        "2693315b9093aeacb4ebd91a993fea54fc215057bf0da2659056b4bc033873db",
    ),
    (
        "windows",
        "x86_64",
        "windows_amd64.zip",
        "7f12f1801bca3d480d67aaf7774f4c2a6359a3ca8eebe382c95c10c9704aa731",
    ),
    (
        "windows",
        "aarch64",
        "windows_arm64.zip",
        "76e9514cfac18e5677aa04f3a89873c981f16a2f2353bb97372a86cd09b1f5a8",
    ),
];

fn actionlint_asset(os: &str, arch: &str) -> BuildResult<(&'static str, &'static str)> {
    ACTIONLINT_ASSETS
        .iter()
        .find(|&&(o, a, _, _)| o == os && a == arch)
        .map(|&(_, _, file, sha)| (file, sha))
        .ok_or_else(|| format!("actionlint host {os}/{arch}: expected a supported desktop target"))
}

pub(crate) const ACTIONLINT_VERSION: &str = "1.7.7";
pub(crate) const LLVM_COV_VERSION: &str = "0.9.1";

/// Idempotently verify/install pinned developer tools and configure `.githooks`.
pub(crate) fn install_all(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    ensure_kache(root, runner)?;
    ensure_actionlint(root, runner)?;
    ensure_llvm_cov(root, runner)?;
    ensure_nextest(root, runner)?;
    ensure_npm_tools(root, runner)?;
    configure_git_hooks(root, runner)
}

fn ensure_kache(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    if tool_matches(runner, root, "kache", &["--version"], "kache 2.0.0") {
        return Ok(());
    }
    crate::kache::install(root, runner)
}

fn ensure_actionlint(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    if tool_matches(
        runner,
        root,
        "actionlint",
        &["-version"],
        ACTIONLINT_VERSION,
    ) {
        return Ok(());
    }
    install(root, runner)
}

fn ensure_llvm_cov(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let expected = format!("cargo-llvm-cov {LLVM_COV_VERSION}");
    if tool_matches(runner, root, "cargo", &["llvm-cov", "--version"], &expected) {
        return Ok(());
    }
    execute(
        runner,
        root,
        &[
            "cargo",
            "install",
            "cargo-llvm-cov",
            "--locked",
            "--version",
            LLVM_COV_VERSION,
        ],
    )
}

fn ensure_nextest(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    if tool_matches(
        runner,
        root,
        "cargo",
        &["nextest", "--version"],
        "cargo-nextest ",
    ) {
        return Ok(());
    }
    execute(
        runner,
        root,
        &["cargo", "install", "cargo-nextest", "--locked"],
    )
}

fn ensure_npm_tools(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let has_jscpd = runner
        .output(
            root,
            "npm",
            &["exec", "--offline", "--", "jscpd", "--version"],
        )
        .is_ok();
    let has_md = runner
        .output(
            root,
            "npm",
            &["exec", "--offline", "--", "markdownlint-cli2", "--help"],
        )
        .is_ok();
    if has_jscpd && has_md {
        return Ok(());
    }
    execute(runner, root, &["npm", "ci"])
}

fn configure_git_hooks(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    execute(
        runner,
        root,
        &["git", "config", "core.hooksPath", ".githooks"],
    )
}

fn tool_matches(
    runner: &dyn Runner,
    root: &Path,
    program: &str,
    args: &[&str],
    prefix: &str,
) -> bool {
    runner
        .output(root, program, args)
        .is_ok_and(|out| out.trim_start().starts_with(prefix))
}

pub(crate) fn install(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let (suffix, digest) = actionlint_asset(std::env::consts::OS, std::env::consts::ARCH)?;
    let url = format!(
        "https://github.com/rhysd/actionlint/releases/download/v1.7.7/actionlint_1.7.7_{suffix}"
    );
    let archive = root.join(format!(".tools/actionlint_1.7.7_{suffix}"));
    write_text(&root.join(".tools/.gitignore"), "*\n")?;
    download(root, runner, &url, digest, &archive)?;
    execute(
        runner,
        root,
        &["tar", "-xf", &archive.to_string_lossy(), "-C", ".tools"],
    )
}

pub(crate) fn download(
    root: &Path,
    runner: &dyn Runner,
    url: &str,
    digest: &str,
    output: &Path,
) -> BuildResult<()> {
    check_download_spec(url, digest)?;
    run_curl_download(root, runner, url, output)?;
    let actual = sha256(output)?;
    if actual != digest {
        return Err(format!(
            "download {url}: SHA-256 {actual}, expected {digest}"
        ));
    }
    Ok(())
}

fn check_download_spec(url: &str, digest: &str) -> BuildResult<()> {
    if !url.starts_with("https://") || !crate::release_config::hex_digest(digest, 64) {
        return Err(format!(
            "download {url:?} sha256 {digest:?}: expected HTTPS and a pinned 64-digit SHA-256"
        ));
    }
    Ok(())
}

fn run_curl_download(
    root: &Path,
    runner: &dyn Runner,
    url: &str,
    output: &Path,
) -> BuildResult<()> {
    let out = output.to_string_lossy();
    let args = [
        "curl",
        "--fail",
        "--location",
        "--proto",
        "=https",
        "--tlsv1.2",
        "--output",
        &out,
        url,
    ];
    execute(runner, root, &args)
}

#[cfg(test)]
#[path = "bootstrap_tests.rs"]
mod tests;

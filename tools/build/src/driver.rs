// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    cargo_tree, dependencies, distribution, macos, packaging,
    process::{BuildResult, Runner, execute},
    release_config::{self, ReleaseConfig},
    tree::write_text,
};
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PreflightGate {
    Build,
    Preview,
    Stable,
}

pub(crate) fn preflight(
    root: &Path,
    runner: &dyn Runner,
    publish: bool,
) -> BuildResult<ReleaseConfig> {
    let gate = if publish {
        PreflightGate::Stable
    } else {
        PreflightGate::Build
    };
    preflight_gate(root, runner, gate)
}

pub(crate) fn preflight_gate(
    root: &Path,
    runner: &dyn Runner,
    gate: PreflightGate,
) -> BuildResult<ReleaseConfig> {
    let config = release_config::load(root)?;
    match gate {
        PreflightGate::Build => {}
        PreflightGate::Preview => release_config::preview_ready(&config)?,
        PreflightGate::Stable => release_config::publication_ready(&config)?,
    }
    release_config::require_application(&cargo_tree::inventory(root, runner)?)?;
    for dependency in [&config.api, &config.kernel] {
        let names = dependencies::locked_crates(&root.join("Cargo.lock"), dependency)?;
        dependencies::verify_release(root, runner, dependency, &names)?;
    }
    packaging::resources(root, &config)?;
    Ok(config)
}

fn gate_for_version(version: &str, signed: bool) -> PreflightGate {
    if !signed {
        return PreflightGate::Build;
    }
    if version.contains("-nightly.") {
        PreflightGate::Preview
    } else {
        PreflightGate::Stable
    }
}

pub(crate) fn package(
    root: &Path,
    runner: &dyn Runner,
    target: &str,
    version: &str,
    signed: bool,
) -> BuildResult<()> {
    let config = preflight_gate(root, runner, gate_for_version(version, signed))?;
    let host = runner.output(root, "rustc", &["-vV"])?;
    if !host.lines().any(|line| line == format!("host: {target}")) {
        return Err(format!(
            "package target {target:?}: expected the native rustc host from {host:?}"
        ));
    }
    crate::native_package::package(root, runner, &config, target, version, signed)
}

pub(crate) fn mac_bundle(
    root: &Path,
    runner: &dyn Runner,
    version: &str,
    signed: bool,
) -> BuildResult<()> {
    let app = assemble_universal_app(root, runner, version)?;
    let identity = resolve_signing_identity(signed)?;
    archive_macos_app(root, runner, &app, version, identity.as_ref())?;
    crate::macos_pkg::build_dmg(root, runner, &app, version, identity.as_ref())?;
    crate::macos_pkg::build_pkg(root, runner, &app, version, identity.as_ref())?;
    Ok(())
}

fn assemble_universal_app(
    root: &Path,
    runner: &dyn Runner,
    version: &str,
) -> BuildResult<std::path::PathBuf> {
    let stage = root.join("target/macos-universal");
    macos::merge(
        root,
        runner,
        &root.join("stage/macos-amd64"),
        &root.join("stage/macos-arm64"),
        &stage,
    )?;
    let app = macos::assemble(root, runner, &stage, version)?;
    let target = crate::platform::platform("aarch64-apple-darwin")?;
    packaging::smoke(root, runner, target, &app, version)?;
    Ok(app)
}

fn resolve_signing_identity(signed: bool) -> BuildResult<Option<crate::signing::SigningIdentity>> {
    if signed {
        return crate::signing::credentials().map(Some);
    }
    Ok(None)
}

fn archive_macos_app(
    root: &Path,
    runner: &dyn Runner,
    app: &Path,
    version: &str,
    identity: Option<&crate::signing::SigningIdentity>,
) -> BuildResult<()> {
    let output = root
        .join("dist")
        .join(format!("oblikovati-rust-{version}-macos-universal.zip"));
    if let Some(id) = identity {
        return crate::signing::sign_app(root, runner, app, &output, id);
    }
    let (app_s, out_s) = (app.to_string_lossy(), output.to_string_lossy());
    execute(
        runner,
        root,
        &["ditto", "-c", "-k", "--keepParent", &app_s, &out_s],
    )
}

pub(crate) fn collect(
    root: &Path,
    runner: &dyn Runner,
    version: &str,
    input: &Path,
    output: &Path,
) -> BuildResult<()> {
    collect_for_platform(
        root,
        runner,
        version,
        crate::platform::ReleasePlatform::All,
        input,
        output,
    )
}

pub(crate) fn collect_for_platform(
    root: &Path,
    runner: &dyn Runner,
    version: &str,
    filter: crate::platform::ReleasePlatform,
    input: &Path,
    output: &Path,
) -> BuildResult<()> {
    let config = release_config::load(root)?;
    let manifest = distribution::new_manifest(root, runner, config, version)?;
    distribution::collect_for_platform(input, output, manifest, filter)
}

pub(crate) fn verify_release(
    root: &Path,
    runner: &dyn Runner,
    version: &str,
    output: &Path,
) -> BuildResult<()> {
    verify_release_for_platform(
        root,
        runner,
        version,
        crate::platform::ReleasePlatform::All,
        output,
    )
}

pub(crate) fn verify_release_for_platform(
    root: &Path,
    runner: &dyn Runner,
    version: &str,
    filter: crate::platform::ReleasePlatform,
    output: &Path,
) -> BuildResult<()> {
    let config = preflight_gate(root, runner, gate_for_version(version, true))?;
    let commit = runner.output(root, "git", &["rev-parse", "HEAD"])?;
    let manifest = distribution::verify_for_platform(output, version, commit.trim(), filter)?;
    if serde_json::to_value(&manifest.dependencies).map_err(|error| error.to_string())?
        != serde_json::to_value(config).map_err(|error| error.to_string())?
    {
        return Err("release dependencies: expected the exact reviewed release.toml pins and compatibility identifiers".into());
    }
    Ok(())
}

pub(crate) fn release_request(root: &Path, runner: &dyn Runner, channel: &str) -> BuildResult<()> {
    let gate = match channel {
        "nightly" => PreflightGate::Preview,
        _ => PreflightGate::Stable,
    };
    let cfg = preflight_gate(root, runner, gate)?;
    verify_full_rust_checkout(root, runner)?;
    let now = chrono::Utc::now();
    let version = crate::version::compute(
        root,
        runner,
        cfg.product.major,
        &cfg.api.version,
        channel,
        now,
    )?;
    let commit = runner.output(root, "git", &["rev-parse", "HEAD"])?;
    let body = serde_json::json!({"version": version, "commit": commit.trim()}).to_string();
    write_text(&root.join("target/release-request.json"), &body)
}

fn verify_full_rust_checkout(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let shallow = runner.output(root, "git", &["rev-parse", "--is-shallow-repository"])?;
    if shallow.trim() != "false" {
        return Err("release checkout: expected complete Git history and tags".into());
    }
    runner
        .output(
            root,
            "git",
            &["merge-base", "--is-ancestor", "HEAD", "origin/rust"],
        )
        .map_err(|_| "release commit: expected a commit on origin/rust".to_string())?;
    Ok(())
}

#[cfg(test)]
#[path = "driver_tests.rs"]
mod tests;

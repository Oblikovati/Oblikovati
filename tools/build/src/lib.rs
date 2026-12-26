// SPDX-License-Identifier: GPL-2.0-only
//! Repository-owned commands for building, testing, and distributing Oblikovati.

mod app;
mod archguard;
mod archive;
mod bdd;
mod bootstrap;
mod cargo_tree;
mod channel;
mod coverage;
mod dependencies;
mod deps;
mod digest_text;
mod display_broker;
mod distribution;
mod docs;
mod doctor;
mod driver;
mod env;
mod executable_names;
mod fetched_source;
mod gate_shards;
mod gate_stages;
mod git_check;
pub mod impact;
mod kache;
mod linux;
mod linux_pkg;
mod linux_repo;
mod macos;
mod macos_pkg;
mod macos_plist;
mod native_package;
mod native_validation;
mod nextest;
mod packaging;
mod platform;
mod pr_ready;
mod process;
mod quality;
mod release;
mod release_config;
mod scenarios;
mod scoped;
mod script_docs;
mod signing;
mod slice_audit;
mod tree;
mod update_manifest;
mod version;
mod wasm;
mod windows;
mod windows_msi;
mod worktree;

#[cfg(test)]
#[path = "release_fixture_tests.rs"]
mod release_fixture;

use process::{BuildResult, Runner, SystemRunner};
use std::path::Path;

/// Run an explicit repository task. Invalid commands return an error without side effects.
///
/// ```
/// assert!(oblikovati_build::run(&["unknown".into()], std::path::Path::new(".")).is_err());
/// ```
pub fn run(arguments: &[String], root: &Path) -> Result<(), String> {
    dispatch(
        &arguments.iter().map(String::as_str).collect::<Vec<_>>(),
        root,
        &SystemRunner,
    )
}

fn dispatch(arguments: &[&str], root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    match arguments {
        [task @ ("build" | "test" | "lint")] => quality::run(root, runner, task),
        [task @ ("check" | "cov" | "dup" | "verify"), rest @ ..] => {
            scoped::run(root, runner, task, rest)
        }
        [task @ ("build" | "test" | "lint"), rest @ ..] if !rest.is_empty() => {
            scoped::run(root, runner, task, rest)
        }
        ["gui"] => quality::gui(root, runner),
        ["matrix", rest @ ..] => print_matrix(rest),
        ["ci-matrix", rest @ ..] => print_ci_matrix(rest),
        ["verify-matrix", rest @ ..] => print_verify_matrix(rest),
        ["gate", rest @ ..] => gate_stages::run(root, runner, rest),
        ["pr-ready", rest @ ..] => pr_ready::run(root, runner, rest),
        ["version", channel] => print_version(root, runner, channel),
        ["wasm-package", version] => wasm::package(root, runner, version),
        _ => dev_and_gate_task(arguments, root, runner),
    }
}

fn dev_and_gate_task(arguments: &[&str], root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    match arguments {
        ["app", rest @ ..] => app::run(root, runner, rest),
        ["bdd", rest @ ..] => bdd::run(root, runner, rest),
        ["deps", rest @ ..] => deps::run(root, runner, rest),
        ["release", rest @ ..] => release::run(root, runner, rest),
        ["wasm-tools", rest @ ..] => wasm::install_tools(root, runner, rest),
        ["ci-native", target] => ci_native(root, runner, target),
        ["doctor", rest @ ..] => doctor::run(root, runner, rest),
        ["worktree", rest @ ..] => worktree::run(root, runner, rest),
        ["affected", rest @ ..] => impact::run(root, runner, rest),
        ["git-check", rest @ ..] => git_check::run(root, runner, rest),
        ["docs", rest @ ..] => docs::run(root, runner, rest),
        ["archguard", "--lower-limits"] => archguard::lower_function_limits(root, runner),
        _ => scenario_and_local_task(arguments, root, runner),
    }
}

fn scenario_and_local_task(
    arguments: &[&str],
    root: &Path,
    runner: &dyn Runner,
) -> BuildResult<()> {
    match arguments {
        ["gate-shard", out] => gate_shards::gate_shard(root, runner, Path::new(out)),
        ["gate-merge", dir] => gate_shards::gate_merge(root, runner, Path::new(dir)),
        ["scenarios", path] => scenarios::print_inventory(Path::new(path)),
        ["scenario-ledger", p, r] => scenarios::print_ledger(Path::new(p), r, runner),
        ["scenario-checks", path] => {
            scenarios::print_checks(Path::new(path), &root.join("crates/bdd"))
        }
        ["scenario-local-ledger", path] => scenarios::print_local_ledger(Path::new(path)),
        ["native-validation", d, e] => {
            native_validation::prepare(root, runner, Path::new(d), Path::new(e))
        }
        [task] if is_local_task(task) => local_task(task, root, runner),
        _ => release_task(arguments, root, runner),
    }
}

fn is_local_task(task: &str) -> bool {
    matches!(
        task,
        "archguard"
            | "native"
            | "tools"
            | "cache-tools"
            | "script-docs"
            | "script-docs-check"
            | "slice-audit"
            | "wasm-check"
            | "wasm-build"
    )
}
fn parse_matrix_platform(args: &[&str]) -> BuildResult<platform::ReleasePlatform> {
    match args {
        [] => Ok(platform::ReleasePlatform::All),
        ["--platform", raw] => platform::ReleasePlatform::parse(raw),
        _ => Err(format!(
            "matrix {args:?}: expected optional --platform <all|linux|windows|macos>"
        )),
    }
}

fn print_matrix(args: &[&str]) -> BuildResult<()> {
    let filter = parse_matrix_platform(args)?;
    println!(
        "{}",
        serde_json::json!({"include": platform::platforms_for(filter)})
    );
    Ok(())
}

fn print_ci_matrix(args: &[&str]) -> BuildResult<()> {
    let filter = parse_matrix_platform(args)?;
    println!(
        "{}",
        serde_json::json!({"include": platform::ci_matrix_for(filter)})
    );
    Ok(())
}

fn print_verify_matrix(args: &[&str]) -> BuildResult<()> {
    let filter = parse_matrix_platform(args)?;
    println!(
        "{}",
        serde_json::json!({"include": platform::verify_upgrade_matrix_for(filter)})
    );
    Ok(())
}
fn local_task(task: &str, root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    match task {
        "archguard" => archguard::check(root, runner),
        "native" => native(root, runner),
        "tools" => bootstrap::install_all(root, runner),
        "cache-tools" => kache::install(root, runner),
        "script-docs" => script_docs::write(root, runner),
        "script-docs-check" => script_docs::check(root, runner),
        "slice-audit" => slice_audit::run(root, runner),
        "wasm-check" => wasm::check(root, runner),
        "wasm-build" => wasm::build(root, runner),
        _ => Err(format!(
            "local task {task:?}: expected a repository validation or generation command"
        )),
    }
}
fn release_task(arguments: &[&str], root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    match arguments {
        ["preflight", mode @ ("build" | "publish")] => {
            driver::preflight(root, runner, *mode == "publish").map(|_| ())
        }
        ["release-request", channel] => driver::release_request(root, runner, channel),
        ["package", target, version] => driver::package(root, runner, target, version, false),
        ["package", target, version, "--signed"] => {
            driver::package(root, runner, target, version, true)
        }
        ["mac-bundle", version] => driver::mac_bundle(root, runner, version, false),
        ["mac-bundle", version, "--signed"] => driver::mac_bundle(root, runner, version, true),
        _ => distribution_task(arguments, root, runner),
    }
}
fn distribution_task(arguments: &[&str], root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    match arguments {
        ["collect", version, input, output] => {
            driver::collect(root, runner, version, Path::new(input), Path::new(output))
        }
        ["verify-release", version, output] => {
            driver::verify_release(root, runner, version, Path::new(output))
        }
        _ => Err(format!(
            "arguments {arguments:?}: expected app|bdd|deps|release|archguard|affected|build|check|cov|dup|verify|doctor|worktree|git-check|slice-audit|pr-ready|gui|test|lint|native|ci-native TARGET|gate|docs|script-docs|script-docs-check|tools|cache-tools|matrix|ci-matrix|wasm-tools [--check-only]|wasm-check|wasm-build|wasm-package VERSION|version CHANNEL|preflight build/publish|release-request CHANNEL|package TARGET VERSION [--signed]|mac-bundle VERSION [--signed]|collect VERSION INPUT OUTPUT|verify-release VERSION OUTPUT"
        )),
    }
}

fn print_version(root: &Path, runner: &dyn Runner, channel: &str) -> BuildResult<()> {
    let config = release_config::load(root)?;
    println!(
        "{}",
        version::compute(
            root,
            runner,
            config.product.major,
            &config.api.version,
            channel,
            chrono::Utc::now()
        )?
    );
    Ok(())
}

fn ci_native(root: &Path, runner: &dyn Runner, target: &str) -> BuildResult<()> {
    if matches!(
        target,
        "aarch64-pc-windows-msvc" | "x86_64-apple-darwin" | "aarch64-unknown-linux-gnu"
    ) {
        quality::run(root, runner, "lint")?;
        return quality::run(root, runner, "build");
    }
    run_native_sequence(root, runner, true)
}

fn native(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    run_native_sequence(root, runner, false)
}

fn run_native_sequence(root: &Path, runner: &dyn Runner, ci_mode: bool) -> BuildResult<()> {
    let secondary = nextest::is_secondary_partition(nextest::configured_partition().as_deref());
    if !secondary {
        quality::run(root, runner, "lint")?;
    }
    quality::run(root, runner, "build")?;
    if ci_mode {
        quality::run_ci_tests(root, runner)
    } else {
        quality::run(root, runner, "test")
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

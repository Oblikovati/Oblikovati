// SPDX-License-Identifier: GPL-2.0-only
//! Repository-owned commands for building, testing, and distributing Oblikovati.

mod archguard;
mod archive;
mod bootstrap;
mod cargo_tree;
mod coverage;
mod dependencies;
mod distribution;
mod docs;
mod doctor;
mod driver;
mod env;
mod executable_names;
mod fetched_source;
mod gate_shards;
mod git_check;
pub mod impact;
mod kache;
mod linux;
mod macos;
mod native_package;
mod native_validation;
mod nextest;
mod packaging;
mod platform;
mod process;
mod quality;
mod release_config;
mod scenarios;
mod scoped;
mod script_docs;
mod signing;
mod slice_audit;
mod tree;
mod version;
mod wasm;
mod windows;
mod worktree;

#[cfg(test)]
#[path = "../tests/release_fixture.rs"]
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
        ["matrix"] => print_matrix(),
        ["ci-matrix"] => print_ci_matrix(),
        ["gate-shard", output] => gate_shards::gate_shard(root, runner, Path::new(output)),
        ["gate-merge", shards_dir] => gate_shards::gate_merge(root, runner, Path::new(shards_dir)),
        ["scenarios", path] => scenarios::print_inventory(Path::new(path)),
        ["scenario-ledger", path, revision] => {
            scenarios::print_ledger(Path::new(path), revision, runner)
        }
        ["scenario-local-ledger", path] => scenarios::print_local_ledger(Path::new(path)),
        ["native-validation", directory, environment] => {
            native_validation::prepare(root, runner, Path::new(directory), Path::new(environment))
        }
        ["version", channel] => print_version(root, runner, channel),
        ["doctor", rest @ ..] => doctor::run(root, runner, rest),
        ["worktree", rest @ ..] => worktree::run(root, runner, rest),
        ["affected", rest @ ..] => impact::run(root, runner, rest),
        ["git-check", rest @ ..] => git_check::run(root, runner, rest),
        ["docs", rest @ ..] => docs::run(root, runner, rest),
        [
            task @ ("archguard" | "native" | "gate" | "tools" | "cache-tools" | "script-docs"
            | "script-docs-check" | "slice-audit" | "wasm-check" | "wasm-build"),
        ] => local_task(task, root, runner),
        ["wasm-package", version] => wasm::package(root, runner, version),
        _ => release_task(arguments, root, runner),
    }
}
fn print_matrix() -> BuildResult<()> {
    println!("{}", serde_json::json!({"include": platform::PLATFORMS}));
    Ok(())
}
fn print_ci_matrix() -> BuildResult<()> {
    println!("{}", serde_json::json!({"include": platform::ci_matrix()}));
    Ok(())
}
fn local_task(task: &str, root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    match task {
        "archguard" => archguard::check(root, runner),
        "native" => native(root, runner),
        "gate" => quality::gate(root, runner),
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
            "arguments {arguments:?}: expected archguard|build|gui|test|lint|native|gate|docs|script-docs|script-docs-check|tools|cache-tools|matrix|version CHANNEL|preflight build/publish|release-request CHANNEL|package TARGET VERSION [--signed]|mac-bundle VERSION [--signed]|collect VERSION INPUT OUTPUT|verify-release VERSION OUTPUT"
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

fn native(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let tasks: &[&str] =
        if nextest::is_secondary_partition(nextest::configured_partition().as_deref()) {
            &["build", "test"]
        } else {
            &["lint", "build", "test"]
        };
    for task in tasks {
        quality::run(root, runner, task)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../tests/lib.rs"]
mod tests;

// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    cargo_tree::{Metadata, inventory, requires_display},
    dependencies, docs, nextest,
    process::{BuildResult, Runner, execute},
    tree::{read_text, write_text},
};
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};

#[derive(Deserialize)]
struct CoverageReport {
    data: Vec<CoverageUnit>,
}
#[derive(Deserialize)]
struct CoverageUnit {
    files: Vec<CoverageFile>,
}
#[derive(Deserialize)]
struct CoverageFile {
    filename: String,
    summary: CoverageSummary,
}
#[derive(Deserialize)]
struct CoverageSummary {
    lines: LineCount,
}
#[derive(Deserialize)]
struct LineCount {
    count: u64,
    covered: u64,
}

pub(crate) fn gui(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    execute(
        runner,
        root,
        &[
            "cargo",
            "build",
            "--locked",
            "--package",
            "oblikovati-head",
            "--bin",
            "oblikovati",
        ],
    )
}

pub(crate) fn workspace_command(
    runner: &dyn Runner,
    workspace: &Path,
    task: &str,
) -> BuildResult<()> {
    match task {
        "build" => execute(
            runner,
            workspace,
            &[
                "cargo",
                "build",
                "--locked",
                "--workspace",
                "--all-targets",
                "--all-features",
            ],
        ),
        "test" => {
            execute_tests(
                runner,
                workspace,
                &[
                    "cargo",
                    "test",
                    "--locked",
                    "--workspace",
                    "--all-targets",
                    "--all-features",
                ],
            )?;
            doctests(runner, workspace)
        }
        "lint" => {
            execute(
                runner,
                workspace,
                &["cargo", "fmt", "--all", "--", "--check"],
            )?;
            execute(
                runner,
                workspace,
                &[
                    "cargo",
                    "clippy",
                    "--locked",
                    "--workspace",
                    "--all-targets",
                    "--all-features",
                    "--",
                    "-D",
                    "warnings",
                ],
            )
        }
        _ => Err(format!(
            "workspace task {task:?}: expected build, test, or lint"
        )),
    }
}

// Native capture tests share the foreground display (#3563). A concurrent window
// can obscure another test's pixels. Set the harness flag, not a caller's env var.
fn serial_test_arguments<'a>(command: &[&'a str]) -> Vec<&'a str> {
    let mut args = command.to_vec();
    args.extend(["--", "--test-threads=1"]);
    args
}
fn execute_tests(runner: &dyn Runner, workspace: &Path, command: &[&str]) -> BuildResult<()> {
    stream_tests(runner, workspace, command, &[])
}

// Gate evidence must use the same pinned scenario source as the ledger.
#[cfg(test)]
fn execute_gate_tests(runner: &dyn Runner, workspace: &Path, command: &[&str]) -> BuildResult<()> {
    stream_tests(
        runner,
        workspace,
        command,
        &[("OBK_BDD_REQUIRE_PINNED", "1")],
    )
}

// Keep native test progress and coverage diagnostics available during long runs (#3860).
fn stream_tests(
    runner: &dyn Runner,
    workspace: &Path,
    command: &[&str],
    environment: &[(&str, &str)],
) -> BuildResult<()> {
    let args = serial_test_arguments(command);
    println!("+ {}", args.join(" "));
    runner.stream_env(workspace, args[0], &args[1..], environment)
}

pub(crate) fn doctests(runner: &dyn Runner, workspace: &Path) -> BuildResult<()> {
    execute_tests(
        runner,
        workspace,
        &[
            "cargo",
            "test",
            "--locked",
            "--workspace",
            "--all-features",
            "--doc",
        ],
    )
}

fn stream_command(
    runner: &dyn Runner,
    workspace: &Path,
    command: &[&str],
    environment: &[(&str, &str)],
) -> BuildResult<()> {
    println!("+ {}", command.join(" "));
    runner.stream_env(workspace, command[0], &command[1..], environment)
}

fn serial_packages(workspace: &Metadata) -> BuildResult<Vec<String>> {
    let mut names = Vec::new();
    for package in &workspace.packages {
        if requires_display(package)? || package.name == "oblikovati-gui" {
            names.push(package.name.clone());
        }
    }
    Ok(names)
}

fn workspace_tests(runner: &dyn Runner, workspace: &Metadata) -> BuildResult<()> {
    let root = &workspace.workspace_root;
    if nextest::available(runner, root) {
        nextest::run_workspace(runner, root)?;
        if nextest::is_secondary_partition(nextest::configured_partition().as_deref()) {
            return Ok(());
        }
        return doctests(runner, root);
    }
    let serial = serial_packages(workspace)?;
    if serial.is_empty() {
        stream_command(
            runner,
            root,
            &[
                "cargo",
                "test",
                "--locked",
                "--workspace",
                "--all-targets",
                "--all-features",
            ],
            &[],
        )?;
        return doctests(runner, root);
    }
    if serial.len() < workspace.packages.len() {
        let mut parallel = vec![
            "cargo",
            "test",
            "--locked",
            "--workspace",
            "--all-targets",
            "--all-features",
        ];
        for name in &serial {
            parallel.extend(["--exclude", name.as_str()]);
        }
        stream_command(runner, root, &parallel, &[])?;
        let mut display = vec![
            "cargo",
            "test",
            "--locked",
            "--all-targets",
            "--all-features",
        ];
        for name in &serial {
            display.extend(["--package", name.as_str()]);
        }
        execute_tests(runner, root, &display)?;
        return doctests(runner, root);
    }
    workspace_command(runner, root, "test")
}

pub(crate) fn run(root: &Path, runner: &dyn Runner, task: &str) -> BuildResult<()> {
    if task == "lint" {
        docs::check_rust_sources(root)?;
    }
    let workspaces = inventory(root, runner)?;
    if task == "test" {
        check_display_env(&workspaces)?;
    }
    for workspace in &workspaces {
        if task == "test" {
            workspace_tests(runner, workspace)?;
        } else {
            workspace_command(runner, &workspace.workspace_root, task)?;
        }
    }
    Ok(())
}

pub(crate) fn check_display_env(workspaces: &[Metadata]) -> BuildResult<()> {
    check_display(
        workspaces,
        cfg!(target_os = "linux"),
        std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some(),
    )
}

fn check_display(workspaces: &[Metadata], linux: bool, present: bool) -> BuildResult<()> {
    for package in workspaces.iter().flat_map(|workspace| &workspace.packages) {
        if requires_display(package)? && linux && !present {
            return Err(format!(
                "{}: required DISPLAY or WAYLAND_DISPLAY is missing; run the gate under a real display or Xvfb",
                package.name
            ));
        }
    }
    Ok(())
}

pub(crate) fn gate(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    dependencies::check_pins(root)?;
    let workspaces = inventory(root, runner)?;
    check_display_env(&workspaces)?;
    gate_tool_versions(root, runner)?;
    run_gate_checks(root, runner, &workspaces)?;
    println!(
        "Gate passed for {} discovered Cargo workspace(s). Runtime evidence covers only the crates present in this tree.",
        workspaces.len()
    );
    Ok(())
}

fn run_gate_checks(root: &Path, runner: &dyn Runner, workspaces: &[Metadata]) -> BuildResult<()> {
    let mut failures = Vec::new();
    // An incomplete baseline must not hide failures in independent checks (#3860).
    record_gate_failure(
        &mut failures,
        "BDD ledger",
        gate_behavior_ledger(root, runner),
    );
    for (index, workspace) in workspaces.iter().enumerate() {
        run_workspace_checks(root, runner, workspace, index, &mut failures);
    }
    record_gate_failure(
        &mut failures,
        "Repository checks",
        gate_repository_checks(root, runner),
    );
    if failures.is_empty() {
        return Ok(());
    }
    Err(format!("Gate failed in: {}", failures.join(", ")))
}

fn run_workspace_checks(
    root: &Path,
    runner: &dyn Runner,
    workspace: &Metadata,
    index: usize,
    failures: &mut Vec<String>,
) {
    let directory = &workspace.workspace_root;
    record_gate_failure(
        failures,
        &format!("Cargo workspace {}", directory.display()),
        gate_workspace(root, runner, workspace, index),
    );
    record_gate_failure(
        failures,
        &format!("Doctests {}", directory.display()),
        doctests(runner, directory),
    );
}

pub(crate) fn record_gate_failure(
    failures: &mut Vec<String>,
    stage: &str,
    result: BuildResult<()>,
) {
    if let Err(error) = result {
        eprintln!("Gate stage {stage} failed:\n{error}");
        failures.push(stage.to_owned());
    }
}

pub(crate) fn gate_behavior_ledger(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let tool = std::env::current_exe()
        .map_err(|error| format!("ledger generator: expected current executable: {error}"))?;
    let executable = tool
        .to_str()
        .ok_or_else(|| format!("ledger generator {tool:?}: expected UTF-8 executable path"))?;
    let python = if cfg!(windows) { "python" } else { "python3" };
    execute(
        runner,
        root,
        &[
            python,
            "-c",
            "import sys; assert sys.version_info >= (3, 11), f'Python {sys.version} does not meet the required Python 3.11'",
        ],
    )?;
    execute(
        runner,
        root,
        &[
            python,
            "-B",
            "-m",
            "unittest",
            "discover",
            "-s",
            "tools/bdd",
        ],
    )?;
    let output = runner.output_env(
        root,
        python,
        &["-B", "tools/bdd/behavior_cli.py", "check"],
        &[("OBK_SCENARIO_LEDGER_TOOL", executable)],
    )?;
    print!("{output}");
    Ok(())
}

pub(crate) fn gate_tool_versions(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    require_tool(runner, root, "rustc", &["--version"], "rustc 1.99.0 ")?;
    require_tool(runner, root, "kache", &["--version"], "kache 2.0.0")?;
    require_tool(
        runner,
        root,
        "cargo",
        &["llvm-cov", "--version"],
        "cargo-llvm-cov 0.9.1",
    )?;
    Ok(())
}

pub(crate) fn gate_repository_checks(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    execute(
        runner,
        root,
        &["npm", "exec", "--offline", "--", "markdownlint-cli2"],
    )?;
    docs::check(root)?;
    crate::script_docs::check(root, runner)?;
    execute(runner, root, &["actionlint", "-shellcheck=", "-pyflakes="])?;
    gate_duplication_check(root, runner)?;
    execute(runner, root, &["git", "diff", "--check"])?;
    Ok(())
}

fn gate_duplication_check(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    execute(
        runner,
        root,
        &[
            "npm",
            "exec",
            "--offline",
            "--",
            "jscpd",
            "--config",
            ".jscpd.json",
            ".",
        ],
    )
}

fn require_tool(
    runner: &dyn Runner,
    root: &Path,
    program: &str,
    arguments: &[&str],
    version: &str,
) -> BuildResult<()> {
    let actual = runner.output(root, program, arguments)?;
    if !actual.trim().starts_with(version) {
        return Err(format!("tool version {actual:?}: expected {version}"));
    }
    Ok(())
}

fn gate_workspace(
    root: &Path,
    runner: &dyn Runner,
    workspace: &Metadata,
    index: usize,
) -> BuildResult<()> {
    let directory = &workspace.workspace_root;
    workspace_command(runner, directory, "lint")?;
    workspace_command(runner, directory, "build")?;
    let report = root.join(format!("target/quality/coverage-{index}.json"));
    write_text(&report, "")?;
    nextest::run_gate_coverage(runner, directory, &report)?;
    check_coverage(&read_text(&report)?, workspace)
}

pub(crate) fn check_coverage(json: &str, workspace: &Metadata) -> BuildResult<()> {
    let report: CoverageReport =
        serde_json::from_str(json).map_err(|error| format!("coverage JSON: {error}"))?;
    let mut totals = BTreeMap::<String, (u64, u64)>::new();
    for file in report.data.iter().flat_map(|unit| &unit.files) {
        add_coverage(file, workspace, &mut totals);
    }
    for package in &workspace.packages {
        let (covered, count) = totals.get(&package.name).copied().unwrap_or_default();
        if count == 0 || (covered as f64 / count as f64) <= 0.80 {
            return Err(format!(
                "{} line coverage {covered}/{count}: expected strictly greater than 80%",
                package.name
            ));
        }
        println!(
            "{} line coverage: {:.2}% ({covered}/{count})",
            package.name,
            100.0 * covered as f64 / count as f64
        );
    }
    Ok(())
}

fn add_coverage(
    file: &CoverageFile,
    workspace: &Metadata,
    totals: &mut BTreeMap<String, (u64, u64)>,
) {
    for package in &workspace.packages {
        let directory = package.manifest_path.parent().unwrap_or(Path::new("."));
        let path = Path::new(&file.filename);
        if !path.starts_with(directory) || path.starts_with(directory.join("tests")) {
            continue;
        }
        let total = totals.entry(package.name.clone()).or_default();
        total.0 += file.summary.lines.covered;
        total.1 += file.summary.lines.count;
    }
}

#[cfg(test)]
#[path = "../tests/quality.rs"]
mod tests;

// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    cargo_tree::{Metadata, inventory, requires_display},
    docs, nextest,
    process::{BuildResult, Runner, execute},
};
use std::path::Path;

pub(crate) use crate::coverage::check_coverage;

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
    stream_command(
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
        &[],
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
        if requires_display(package)? {
            names.push(package.name.clone());
        }
    }
    Ok(names)
}

fn workspace_tests(runner: &dyn Runner, workspace: &Metadata) -> BuildResult<()> {
    workspace_tests_with_options(runner, workspace, false)
}

fn workspace_tests_with_options(
    runner: &dyn Runner,
    workspace: &Metadata,
    ci_mode: bool,
) -> BuildResult<()> {
    let root = &workspace.workspace_root;
    if nextest::available(runner, root) {
        if ci_mode {
            nextest::run_workspace_ci(runner, root)?;
        } else {
            nextest::run_workspace(runner, root)?;
        }
        if nextest::is_secondary_partition(nextest::configured_partition().as_deref()) {
            return Ok(());
        }
        return doctests(runner, root);
    }
    run_cargo_workspace_tests(runner, workspace, ci_mode)
}

fn run_cargo_workspace_tests(
    runner: &dyn Runner,
    workspace: &Metadata,
    ci_mode: bool,
) -> BuildResult<()> {
    let root = &workspace.workspace_root;
    let env: &[(&str, &str)] = if ci_mode {
        &[("OBK_BDD_REQUIRE_PINNED", "1")]
    } else {
        &[]
    };
    let exclude_legacy = ci_mode && root.join("crates/bdd-legacy/Cargo.toml").is_file();
    let serial: Vec<String> = serial_packages(workspace)?
        .into_iter()
        .filter(|name| !(exclude_legacy && name == "oblikovati-bdd-legacy"))
        .collect();
    if serial.is_empty() {
        stream_command(
            runner,
            root,
            &cargo_workspace_test_base(exclude_legacy),
            env,
        )?;
        return doctests(runner, root);
    }
    if serial.len() < workspace.packages.len() {
        run_split_cargo_tests(runner, root, &serial, exclude_legacy, env)?;
        return doctests(runner, root);
    }
    stream_tests(
        runner,
        root,
        &cargo_workspace_test_base(exclude_legacy),
        env,
    )?;
    doctests(runner, root)
}

fn run_split_cargo_tests(
    runner: &dyn Runner,
    root: &Path,
    serial: &[String],
    exclude_legacy: bool,
    env: &[(&str, &str)],
) -> BuildResult<()> {
    let mut parallel = cargo_workspace_test_base(exclude_legacy);
    for name in serial {
        parallel.extend(["--exclude", name.as_str()]);
    }
    stream_command(runner, root, &parallel, env)?;
    let mut display = vec![
        "cargo",
        "test",
        "--locked",
        "--all-targets",
        "--all-features",
    ];
    for name in serial {
        display.extend(["--package", name.as_str()]);
    }
    stream_tests(runner, root, &display, env)
}

fn cargo_workspace_test_base(exclude_legacy: bool) -> Vec<&'static str> {
    let mut cmd = vec![
        "cargo",
        "test",
        "--locked",
        "--workspace",
        "--all-targets",
        "--all-features",
    ];
    if exclude_legacy {
        cmd.extend(["--exclude", "oblikovati-bdd-legacy"]);
    }
    cmd
}

pub(crate) fn run_ci_tests(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let workspaces = inventory(root, runner)?;
    check_display_env(&workspaces)?;
    for workspace in &workspaces {
        workspace_tests_with_options(runner, workspace, true)?;
    }
    Ok(())
}

pub(crate) fn run(root: &Path, runner: &dyn Runner, task: &str) -> BuildResult<()> {
    if task == "lint" {
        docs::check_rust_sources(root)?;
        gate_archguard(root, runner)?;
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
    let present = non_empty_env("DISPLAY") || non_empty_env("WAYLAND_DISPLAY");
    check_display(workspaces, cfg!(target_os = "linux"), present)
}

fn non_empty_env(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| !value.is_empty())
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

pub(crate) fn gate_archguard(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let tool = std::env::current_exe()
        .map_err(|error| format!("archguard tool: expected current executable: {error}"))?;
    let executable = tool
        .to_str()
        .ok_or_else(|| format!("archguard tool {tool:?}: expected UTF-8 executable path"))?;
    execute(runner, root, &[executable, "archguard"])
}

pub(crate) fn gate_behavior_ledger(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
    let tool = std::env::current_exe()
        .map_err(|error| format!("ledger generator: expected current executable: {error}"))?;
    let executable = tool
        .to_str()
        .ok_or_else(|| format!("ledger generator {tool:?}: expected UTF-8 executable path"))?;
    let python = if cfg!(windows) { "python" } else { "python3" };
    verify_python_for_ledger(root, runner, python)?;
    let output = runner.output_env(
        root,
        python,
        &["-B", "tools/bdd/behavior_cli.py", "check"],
        &[
            ("OBK_SCENARIO_LEDGER_TOOL", executable),
            ("PYTHONUTF8", "1"),
        ],
    )?;
    print!("{output}");
    Ok(())
}

fn verify_python_for_ledger(root: &Path, runner: &dyn Runner, python: &str) -> BuildResult<()> {
    const CHECK_PY311: &str = "import sys; assert sys.version_info >= (3, 11), f'Python {sys.version} does not meet the required Python 3.11'";
    execute(runner, root, &[python, "-c", CHECK_PY311])?;
    // `tools/bdd` unit tests exercise Linux-only `O_NOATIME` and sealed-Linux capture runs;
    // skip them on Windows and macOS while still running `behavior_cli.py check` (#4320, #4343).
    if cfg!(target_os = "linux") {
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
    }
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

pub(crate) fn gate_duplication_check(root: &Path, runner: &dyn Runner) -> BuildResult<()> {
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

#[cfg(test)]
#[path = "quality_tests.rs"]
mod tests;

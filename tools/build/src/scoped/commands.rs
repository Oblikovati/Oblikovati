// SPDX-License-Identifier: GPL-2.0-only
//! Execution helpers for crate-scoped inner-loop developer commands.

use super::{
    ResolvedCrate,
    args::{ScopeTarget, ScopedOptions, TestMode},
};
use crate::{
    archguard,
    cargo_tree::Metadata,
    coverage,
    display_broker::{self, BrokerPlan, DisplayCommand, HostCapabilities},
    docs, nextest,
    process::{BuildResult, Runner, execute},
    tree::{read_text, write_text},
};
use std::path::Path;

pub(super) fn run_for_crates(
    root: &Path,
    runner: &dyn Runner,
    command: &str,
    options: &ScopedOptions,
    metadata: &Metadata,
    crates: &[ResolvedCrate],
) -> BuildResult<()> {
    match command {
        "check" => run_cargo_op(root, runner, "check", crates),
        "build" => run_cargo_op(root, runner, "build", crates),
        "test" => run_tests(root, runner, crates, options),
        "lint" => run_lint(root, runner, crates, options),
        "cov" => run_cov(root, runner, metadata, crates, options),
        "dup" => run_dup(root, runner, crates),
        "verify" => run_verify(root, runner, metadata, crates, options),
        other => Err(format!("scoped command {other:?}: unsupported command")),
    }
}

fn run_cargo_op(
    root: &Path,
    runner: &dyn Runner,
    op: &str,
    crates: &[ResolvedCrate],
) -> BuildResult<()> {
    for pkg in crates {
        let cmd = [
            "cargo",
            op,
            "--locked",
            "-p",
            &pkg.name,
            "--all-targets",
            "--all-features",
        ];
        execute(runner, root, &cmd)?;
    }
    Ok(())
}

fn run_tests(
    root: &Path,
    runner: &dyn Runner,
    crates: &[ResolvedCrate],
    options: &ScopedOptions,
) -> BuildResult<()> {
    let use_nextest = options.test_mode != TestMode::Doc && nextest::available(runner, root);
    for pkg in crates {
        let display = display_plan(root, pkg, options)?;
        run_crate_test(root, runner, pkg, options, use_nextest, display.as_ref())?;
    }
    Ok(())
}

fn run_crate_test(
    root: &Path,
    runner: &dyn Runner,
    pkg: &ResolvedCrate,
    opts: &ScopedOptions,
    nextest: bool,
    display: Option<&BrokerPlan>,
) -> BuildResult<()> {
    if opts.test_mode == TestMode::Doc {
        return run_doctest(root, runner, &pkg.name, opts.filter.as_deref(), display);
    }
    let args = build_test_args(pkg, opts, nextest);
    stream_cargo(root, runner, display, &args)?;
    if opts.test_mode == TestMode::All && opts.filter.is_none() && opts.test_program.is_none() {
        run_doctest(root, runner, &pkg.name, None, display)?;
    }
    Ok(())
}

pub(super) fn build_test_args(
    pkg: &ResolvedCrate,
    options: &ScopedOptions,
    use_nextest: bool,
) -> Vec<String> {
    let mut args = if use_nextest {
        vec!["nextest".into(), "run".into()]
    } else {
        vec!["test".into()]
    };
    args.extend([
        "--locked".into(),
        "-p".into(),
        pkg.name.clone(),
        "--all-features".into(),
    ]);
    args.extend(target_selection(options));
    append_test_threading_and_filter(&mut args, pkg, options, use_nextest);
    args
}

fn target_selection(options: &ScopedOptions) -> Vec<String> {
    if let Some(program) = &options.test_program {
        return vec!["--test".into(), program.clone()];
    }
    let flag = match options.test_mode {
        TestMode::Unit => "--lib",
        TestMode::Integration => "--tests",
        TestMode::All | TestMode::Doc => "--all-targets",
    };
    vec![flag.into()]
}

fn append_test_threading_and_filter(
    args: &mut Vec<String>,
    pkg: &ResolvedCrate,
    opts: &ScopedOptions,
    nextest: bool,
) {
    if nextest {
        // The test groups in .config/nextest.toml limit the tests that open a window (#4405).
        args.extend(["--test-threads".into(), "num-cpus".into()]);
    }
    args.extend(opts.filter.iter().cloned());
    if !nextest && pkg.requires_display {
        args.extend(["--".into(), "--test-threads=1".into()]);
    }
}

fn run_doctest(
    root: &Path,
    runner: &dyn Runner,
    pkg_name: &str,
    filter: Option<&str>,
    display: Option<&BrokerPlan>,
) -> BuildResult<()> {
    let mut owned = vec![
        "test".into(),
        "--locked".into(),
        "-p".into(),
        pkg_name.to_owned(),
        "--all-features".into(),
        "--doc".into(),
    ];
    if let Some(pattern) = filter {
        owned.push(pattern.to_owned());
    }
    stream_cargo(root, runner, display, &owned)
}

fn run_lint(
    root: &Path,
    runner: &dyn Runner,
    crates: &[ResolvedCrate],
    options: &ScopedOptions,
) -> BuildResult<()> {
    for pkg in crates {
        run_fmt_and_clippy(root, runner, &pkg.name, options.fix)?;
        docs::check_dir(root, &root.join(&pkg.rel_dir))?;
    }
    if let ScopeTarget::Affected { base } = &options.target {
        docs::check_changed(root, runner, base.as_deref())?;
    }
    archguard::check(root, runner)
}

const CLIPPY_TAIL: &[&str] = &["--all-targets", "--all-features", "--", "-D", "warnings"];

fn run_fmt_and_clippy(root: &Path, runner: &dyn Runner, pkg: &str, fix: bool) -> BuildResult<()> {
    let mut fmt = vec!["cargo", "fmt", "-p", pkg];
    if !fix {
        fmt.extend(["--", "--check"]);
    }
    execute(runner, root, &fmt)?;
    let mut clippy = vec!["cargo", "clippy"];
    if fix {
        clippy.extend(["--fix", "--allow-dirty", "--allow-staged"]);
    }
    clippy.extend(["--locked", "-p", pkg]);
    clippy.extend_from_slice(CLIPPY_TAIL);
    execute(runner, root, &clippy)
}

fn run_cov(
    root: &Path,
    runner: &dyn Runner,
    metadata: &Metadata,
    crates: &[ResolvedCrate],
    options: &ScopedOptions,
) -> BuildResult<()> {
    for pkg in crates {
        let display = display_plan(root, pkg, options)?;
        run_pkg_cov(root, runner, metadata, pkg, display.as_ref())?;
    }
    Ok(())
}

fn run_pkg_cov(
    root: &Path,
    runner: &dyn Runner,
    metadata: &Metadata,
    pkg: &ResolvedCrate,
    display: Option<&BrokerPlan>,
) -> BuildResult<()> {
    let use_nextest = nextest::available(runner, root);
    let report = root.join(format!("target/quality/coverage-{}.json", pkg.name));
    write_text(&report, "")?;
    let args = build_cov_args(pkg, &report, use_nextest);
    stream_cargo(root, runner, display, &args)?;
    coverage::check_packages_coverage(
        &read_text(&report)?,
        metadata,
        std::slice::from_ref(&pkg.name),
    )
}

const COV_TAIL: &[&str] = &[
    "--all-targets",
    "--all-features",
    "--no-fail-fast",
    "--json",
    "--output-path",
];

fn build_cov_args(pkg: &ResolvedCrate, report: &Path, use_nextest: bool) -> Vec<String> {
    let mut args = vec!["llvm-cov".into()];
    if use_nextest {
        args.push("nextest".into());
    }
    args.extend(["--locked".into(), "-p".into(), pkg.name.clone()]);
    args.extend(COV_TAIL.iter().map(|flag| (*flag).to_owned()));
    args.push(report.to_string_lossy().into_owned());
    if !use_nextest && pkg.requires_display {
        args.extend(["--".into(), "--test-threads=1".into()]);
    }
    args
}

fn run_dup(root: &Path, runner: &dyn Runner, crates: &[ResolvedCrate]) -> BuildResult<()> {
    for pkg in crates {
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
                &pkg.rel_dir,
            ],
        )?;
    }
    Ok(())
}

fn run_verify(
    root: &Path,
    runner: &dyn Runner,
    metadata: &Metadata,
    crates: &[ResolvedCrate],
    options: &ScopedOptions,
) -> BuildResult<()> {
    run_lint(root, runner, crates, options)?;
    run_cov(root, runner, metadata, crates, options)?;
    run_dup(root, runner, crates)?;
    for pkg in crates {
        let display = display_plan(root, pkg, options)?;
        run_doctest(root, runner, &pkg.name, None, display.as_ref())?;
    }
    Ok(())
}

/// Display tests open windows and send input, thus they get a private display and not the desktop
/// of the user (#4406).
fn display_plan(
    root: &Path,
    pkg: &ResolvedCrate,
    options: &ScopedOptions,
) -> BuildResult<Option<BrokerPlan>> {
    if !pkg.requires_display {
        return Ok(None);
    }
    display_plan_on(&display_broker::detect_host(root), options)
        .map(Some)
        .map_err(|cause| format!("{}: {cause}", pkg.name))
}

/// The plan for a machine with the given displays, thus a test does not depend on its machine.
pub(super) fn display_plan_on(
    host: &HostCapabilities,
    options: &ScopedOptions,
) -> BuildResult<BrokerPlan> {
    let private = !options.desktop;
    let mut plan = display_broker::plan_single_for_host(host, private, options.software_vulkan)?;
    if options.desktop {
        plan.env.push(("OBK_BDD_USE_DESKTOP".into(), "1".into()));
    }
    Ok(plan)
}

fn stream_cargo(
    root: &Path,
    runner: &dyn Runner,
    display: Option<&BrokerPlan>,
    args: &[String],
) -> BuildResult<()> {
    let Some(plan) = display else {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        println!("+ cargo {}", args.join(" "));
        return runner.stream_env(root, "cargo", &args, &[]);
    };
    let command = DisplayCommand {
        root,
        workspace: root,
        program: "cargo",
        args,
        extra_env: &[],
    };
    display_broker::stream_with_display(runner, plan, &command)
}

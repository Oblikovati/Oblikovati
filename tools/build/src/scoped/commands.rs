// SPDX-License-Identifier: GPL-2.0-only
//! Execution helpers for crate-scoped inner-loop developer commands.

use super::{
    ResolvedCrate,
    args::{ScopeTarget, ScopedOptions, TestMode},
};
use crate::{
    archguard,
    cargo_tree::Metadata,
    coverage, docs,
    env::find_on_path,
    nextest,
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
        "cov" => run_cov(root, runner, metadata, crates),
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
        let wrap_xvfb = need_xvfb_wrapper(root, pkg)?;
        run_crate_test(root, runner, pkg, options, use_nextest, wrap_xvfb)?;
    }
    Ok(())
}

fn run_crate_test(
    root: &Path,
    runner: &dyn Runner,
    pkg: &ResolvedCrate,
    opts: &ScopedOptions,
    nextest: bool,
    xvfb: bool,
) -> BuildResult<()> {
    if opts.test_mode == TestMode::Doc {
        return run_doctest(root, runner, &pkg.name, opts.filter.as_deref(), xvfb);
    }
    let args = build_test_args(pkg, opts, nextest);
    stream_maybe_xvfb(root, runner, xvfb, "cargo", &args)?;
    if opts.test_mode == TestMode::All && opts.filter.is_none() {
        run_doctest(root, runner, &pkg.name, None, xvfb)?;
    }
    Ok(())
}

fn build_test_args(pkg: &ResolvedCrate, options: &ScopedOptions, use_nextest: bool) -> Vec<String> {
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
    match options.test_mode {
        TestMode::Unit => args.push("--lib".into()),
        TestMode::Integration => args.push("--tests".into()),
        TestMode::All | TestMode::Doc => args.push("--all-targets".into()),
    }
    append_test_threading_and_filter(&mut args, pkg, options, use_nextest);
    args
}

fn append_test_threading_and_filter(
    args: &mut Vec<String>,
    pkg: &ResolvedCrate,
    opts: &ScopedOptions,
    nextest: bool,
) {
    if nextest {
        let threads = if pkg.requires_display {
            "1"
        } else {
            "num-cpus"
        };
        args.extend(["--test-threads".into(), threads.into()]);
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
    wrap_xvfb: bool,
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
    stream_maybe_xvfb(root, runner, wrap_xvfb, "cargo", &owned)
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
) -> BuildResult<()> {
    let use_nextest = nextest::available(runner, root);
    for pkg in crates {
        run_pkg_cov(root, runner, metadata, pkg, use_nextest)?;
    }
    Ok(())
}

fn run_pkg_cov(
    root: &Path,
    runner: &dyn Runner,
    metadata: &Metadata,
    pkg: &ResolvedCrate,
    use_nextest: bool,
) -> BuildResult<()> {
    let wrap_xvfb = need_xvfb_wrapper(root, pkg)?;
    let report = root.join(format!("target/quality/coverage-{}.json", pkg.name));
    write_text(&report, "")?;
    let args = build_cov_args(pkg, &report, use_nextest);
    stream_maybe_xvfb(root, runner, wrap_xvfb, "cargo", &args)?;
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
    run_cov(root, runner, metadata, crates)?;
    run_dup(root, runner, crates)?;
    for pkg in crates {
        let wrap_xvfb = need_xvfb_wrapper(root, pkg)?;
        run_doctest(root, runner, &pkg.name, None, wrap_xvfb)?;
    }
    Ok(())
}

fn need_xvfb_wrapper(root: &Path, pkg: &ResolvedCrate) -> BuildResult<bool> {
    let has_display = non_empty_env("DISPLAY") || non_empty_env("WAYLAND_DISPLAY");
    let path_env = std::env::var("PATH").unwrap_or_default();
    let has_xvfb =
        root.join("tools/with-xvfb.sh").is_file() && find_on_path("xvfb-run", &path_env).is_some();
    decide_xvfb(pkg, cfg!(target_os = "linux"), has_display, has_xvfb)
}

fn non_empty_env(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| !value.is_empty())
}

pub(super) fn decide_xvfb(
    pkg: &ResolvedCrate,
    linux: bool,
    has_display: bool,
    has_xvfb: bool,
) -> BuildResult<bool> {
    if !pkg.requires_display || !linux || has_display {
        return Ok(false);
    }
    if has_xvfb {
        return Ok(true);
    }
    Err(format!(
        "{}: required DISPLAY or WAYLAND_DISPLAY is missing (and xvfb-run is unavailable)",
        pkg.name
    ))
}

fn stream_maybe_xvfb(
    root: &Path,
    runner: &dyn Runner,
    wrap_xvfb: bool,
    program: &str,
    owned_args: &[String],
) -> BuildResult<()> {
    if wrap_xvfb {
        let wrapper = root.join("tools/with-xvfb.sh");
        let wrapper_str = wrapper.to_string_lossy().into_owned();
        let mut args = vec!["--window-manager", program];
        args.extend(owned_args.iter().map(String::as_str));
        println!("+ {wrapper_str} {}", args.join(" "));
        return runner.stream_env(root, &wrapper_str, &args, &[]);
    }
    let args: Vec<&str> = owned_args.iter().map(String::as_str).collect();
    println!("+ {program} {}", args.join(" "));
    runner.stream_env(root, program, &args, &[])
}

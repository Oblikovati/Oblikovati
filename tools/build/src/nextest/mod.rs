// SPDX-License-Identifier: GPL-2.0-only
//! Nextest discovery, sharded CI coverage, and tier-aware headless/display/BDD execution.

use crate::{
    bdd_crates::bdd_packages,
    display_broker::{self, BrokerPlan, DisplayCommand},
    process::{BuildResult, Runner},
};
use std::path::Path;

pub(crate) const PARTITION_ENV: &str = "OBK_NEXTEST_PARTITION";

pub(crate) fn available(runner: &dyn Runner, workspace: &Path) -> bool {
    runner
        .output(workspace, "cargo", &["nextest", "--version"])
        .is_ok_and(|out| out.trim_start().starts_with("cargo-nextest "))
}

pub(crate) fn configured_partition() -> Option<String> {
    std::env::var(PARTITION_ENV)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

pub(crate) fn is_secondary_partition(partition: Option<&str>) -> bool {
    let Some(spec) = partition else {
        return false;
    };
    let Some((_, fraction)) = spec.split_once(':') else {
        return false;
    };
    let Some((index, _)) = fraction.split_once('/') else {
        return false;
    };
    index != "1"
}

pub(crate) fn run_workspace(runner: &dyn Runner, workspace: &Path) -> BuildResult<()> {
    let partition = configured_partition();
    run_workspace_with_partition(runner, workspace, partition.as_deref())
}

pub(crate) fn run_workspace_ci(runner: &dyn Runner, workspace: &Path) -> BuildResult<()> {
    let partition = configured_partition();
    run_workspace_ci_with_partition(runner, workspace, partition.as_deref())
}

const WORKSPACE_NEXTEST_ARGS: &[&str] = &[
    "nextest",
    "run",
    "--locked",
    "--workspace",
    "--all-targets",
    "--all-features",
    "--no-fail-fast",
];

fn workspace_args(partition: Option<&str>) -> Vec<String> {
    let mut args: Vec<String> = WORKSPACE_NEXTEST_ARGS.iter().map(|s| (*s).into()).collect();
    args.extend(partition.map(|spec| format!("--partition={spec}")));
    args
}

pub(crate) fn run_workspace_with_partition(
    runner: &dyn Runner,
    workspace: &Path,
    partition: Option<&str>,
) -> BuildResult<()> {
    let owned = workspace_args(partition);
    let args: Vec<&str> = owned.iter().map(String::as_str).collect();
    println!("+ cargo {}", args.join(" "));
    runner.stream_env(workspace, "cargo", &args, &[])
}

pub(crate) fn run_workspace_ci_with_partition(
    runner: &dyn Runner,
    workspace: &Path,
    partition: Option<&str>,
) -> BuildResult<()> {
    let owned = workspace_args(partition);
    let args: Vec<&str> = owned.iter().map(String::as_str).collect();
    println!("+ cargo {}", args.join(" "));
    runner.stream_env(
        workspace,
        "cargo",
        &args,
        &[("OBK_BDD_REQUIRE_PINNED", "1")],
    )
}

pub(crate) fn run_gate_coverage_lcov(
    runner: &dyn Runner,
    workspace: &Path,
    report: &Path,
    exclude_bdd: bool,
) -> BuildResult<()> {
    let partition = configured_partition();
    run_gate_coverage_with_options(
        runner,
        workspace,
        report,
        partition.as_deref(),
        true,
        exclude_bdd,
    )
}

pub(crate) fn run_gate_coverage_with_options(
    runner: &dyn Runner,
    workspace: &Path,
    report: &Path,
    partition: Option<&str>,
    lcov: bool,
    exclude_bdd: bool,
) -> BuildResult<()> {
    let use_nextest = available(runner, workspace);
    let owned = build_coverage_args(report, partition, lcov, exclude_bdd, use_nextest);
    let args: Vec<&str> = owned.iter().map(String::as_str).collect();
    println!("+ cargo {}", args.join(" "));
    runner.stream_env(
        workspace,
        "cargo",
        &args,
        &[("OBK_BDD_REQUIRE_PINNED", "1")],
    )
}

/// Stage 1: run headless workspace crates in parallel across 100% of CPU cores.
pub(crate) fn run_headless_coverage(
    runner: &dyn Runner,
    workspace: &Path,
    report: &Path,
    exclude_crates: &[String],
) -> BuildResult<()> {
    let use_nextest = available(runner, workspace);
    let owned = build_headless_cov_args(report, exclude_crates, use_nextest);
    let args: Vec<&str> = owned.iter().map(String::as_str).collect();
    println!("+ cargo {}", args.join(" "));
    runner.stream_env(workspace, "cargo", &args, &[])
}

/// Stage 1: run headless workspace doctests in parallel (excluding display and BDD crates).
pub(crate) fn run_headless_doctests(
    runner: &dyn Runner,
    workspace: &Path,
    exclude_crates: &[String],
) -> BuildResult<()> {
    let mut owned = vec!["test".into(), "--locked".into(), "--workspace".into()];
    for name in exclude_crates {
        owned.extend(["--exclude".into(), name.clone()]);
    }
    owned.extend(["--all-features".into(), "--doc".into()]);
    let args: Vec<&str> = owned.iter().map(String::as_str).collect();
    println!("+ cargo {}", args.join(" "));
    runner.stream_env(workspace, "cargo", &args, &[])
}

/// Stage 2: run display-crate doctests serially under the managed display/Vulkan broker.
pub(crate) fn run_display_doctests(
    root: &Path,
    runner: &dyn Runner,
    workspace: &Path,
    packages: &[String],
    broker: &BrokerPlan,
) -> BuildResult<()> {
    let owned = build_display_doctest_args(packages);
    let cmd = DisplayCommand {
        root,
        workspace,
        program: "cargo",
        args: &owned,
        extra_env: &[],
    };
    display_broker::stream_with_display(runner, broker, &cmd)
}

fn build_display_doctest_args(packages: &[String]) -> Vec<String> {
    let mut owned = vec!["test".into(), "--locked".into()];
    for name in packages {
        owned.extend(["-p".into(), name.clone()]);
    }
    owned.extend(
        ["--all-features", "--doc", "--", "--test-threads=1"]
            .into_iter()
            .map(str::to_owned),
    );
    owned
}

/// Stage 2: run display-dependent crates under the broker's hardware-GPU / managed display plan.
pub(crate) fn run_display_coverage(
    root: &Path,
    runner: &dyn Runner,
    workspace: &Path,
    report: &Path,
    packages: &[String],
    broker: &BrokerPlan,
) -> BuildResult<()> {
    let owned = build_display_cov_args(report, packages, available(runner, workspace));
    let cmd = DisplayCommand {
        root,
        workspace,
        program: "cargo",
        args: &owned,
        extra_env: &[("OBK_BDD_REQUIRE_PINNED", "1")],
    };
    display_broker::stream_with_display(runner, broker, &cmd)
}

/// Stage 3: run the pinned scenarios and the unit tests of the BDD crates under managed window-manager display.
pub(crate) fn run_bdd_suite(
    root: &Path,
    runner: &dyn Runner,
    workspace: &Path,
    broker: &BrokerPlan,
) -> BuildResult<()> {
    let owned = build_bdd_args(broker.slots, available(runner, workspace));
    let cmd = DisplayCommand {
        root,
        workspace,
        program: "cargo",
        args: &owned,
        extra_env: &[("OBK_BDD_REQUIRE_PINNED", "1")],
    };
    display_broker::stream_with_display(runner, broker, &cmd)
}

/// Run a sharded Stage-3 `oblikovati-bdd` suite under CI with pinned scenarios enforced.
pub(crate) fn run_bdd_shard(runner: &dyn Runner, workspace: &Path) -> BuildResult<()> {
    let partition = configured_partition();
    run_bdd_shard_with_partition(runner, workspace, partition.as_deref())
}

/// Run `oblikovati-bdd` with an optional nextest partition and `OBK_BDD_REQUIRE_PINNED=1`.
pub(crate) fn run_bdd_shard_with_partition(
    runner: &dyn Runner,
    workspace: &Path,
    partition: Option<&str>,
) -> BuildResult<()> {
    let use_nextest = available(runner, workspace);
    let owned = build_bdd_shard_args(partition, use_nextest);
    let args: Vec<&str> = owned.iter().map(String::as_str).collect();
    println!("+ cargo {}", args.join(" "));
    runner.stream_env(
        workspace,
        "cargo",
        &args,
        &[("OBK_BDD_REQUIRE_PINNED", "1")],
    )
}

fn build_headless_cov_args(
    report: &Path,
    exclude_crates: &[String],
    use_nextest: bool,
) -> Vec<String> {
    let mut args = llvm_cov_prefix(use_nextest);
    args.extend(["--locked".into(), "--workspace".into()]);
    for name in exclude_crates {
        args.extend(["--exclude".into(), name.clone()]);
    }
    append_json_cov_tail(&mut args, report);
    if use_nextest {
        args.extend(["--test-threads".into(), "num-cpus".into()]);
    }
    args
}

fn build_display_cov_args(report: &Path, packages: &[String], use_nextest: bool) -> Vec<String> {
    let mut args = llvm_cov_prefix(use_nextest);
    args.push("--locked".into());
    for name in packages {
        args.extend(["-p".into(), name.clone()]);
    }
    append_json_cov_tail(&mut args, report);
    append_display_threads(&mut args, use_nextest);
    args
}

fn bdd_package_args(use_nextest: bool) -> Vec<String> {
    let mut args = if use_nextest {
        vec!["nextest".into(), "run".into()]
    } else {
        vec!["test".into()]
    };
    args.push("--locked".into());
    args.extend(bdd_packages().flat_map(|name| ["-p".to_owned(), name.to_owned()]));
    args.extend(["--all-targets".into(), "--all-features".into()]);
    args
}

fn build_bdd_args(slots: usize, use_nextest: bool) -> Vec<String> {
    let mut args = bdd_package_args(use_nextest);
    append_threads(&mut args, &slots.max(1).to_string(), use_nextest);
    args
}

fn build_bdd_shard_args(partition: Option<&str>, use_nextest: bool) -> Vec<String> {
    let mut args = bdd_package_args(use_nextest);
    if use_nextest {
        args.push("--no-fail-fast".into());
        args.extend(partition.map(|spec| format!("--partition={spec}")));
    } else {
        args.extend(["--".into(), "--test-threads=1".into()]);
    }
    args
}

/// The test group of nextest limits the tests that open a window, and the wrapper gives each its own
/// display. The other tests of these crates can use all cores.
fn append_display_threads(args: &mut Vec<String>, use_nextest: bool) {
    append_threads(args, "num-cpus", use_nextest);
}

fn append_threads(args: &mut Vec<String>, threads: &str, use_nextest: bool) {
    if use_nextest {
        args.extend(["--test-threads".into(), threads.into()]);
    } else {
        args.extend(["--".into(), "--test-threads=1".into()]);
    }
}

fn llvm_cov_prefix(use_nextest: bool) -> Vec<String> {
    let mut args = vec!["llvm-cov".into()];
    if use_nextest {
        args.push("nextest".into());
    }
    args
}

fn append_json_cov_tail(args: &mut Vec<String>, report: &Path) {
    append_cov_format_tail(args, report, "--json");
}

fn append_cov_format_tail(args: &mut Vec<String>, report: &Path, format_flag: &str) {
    let tail = [
        "--all-targets",
        "--all-features",
        "--no-fail-fast",
        format_flag,
        "--output-path",
    ];
    args.extend(tail.into_iter().map(str::to_owned));
    args.push(report.to_string_lossy().into_owned());
}

fn build_coverage_args(
    report: &Path,
    partition: Option<&str>,
    lcov: bool,
    exclude_bdd: bool,
    use_nextest: bool,
) -> Vec<String> {
    let mut args = llvm_cov_prefix(use_nextest);
    args.extend(["--locked".to_owned(), "--workspace".to_owned()]);
    if exclude_bdd {
        args.extend(bdd_packages().flat_map(|name| ["--exclude".to_owned(), name.to_owned()]));
    }
    append_coverage_tail(&mut args, report, partition, lcov, use_nextest);
    args
}

fn append_coverage_tail(
    args: &mut Vec<String>,
    report: &Path,
    partition: Option<&str>,
    lcov: bool,
    use_nextest: bool,
) {
    append_cov_format_tail(args, report, if lcov { "--lcov" } else { "--json" });
    if use_nextest && let Some(spec) = partition {
        args.push(format!("--partition={spec}"));
    }
    if !use_nextest {
        args.extend(["--".to_owned(), "--test-threads=1".to_owned()]);
    }
}

#[cfg(test)]
mod display_tests;
#[cfg(test)]
mod tests;

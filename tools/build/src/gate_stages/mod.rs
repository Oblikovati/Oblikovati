// SPDX-License-Identifier: GPL-2.0-only
//! Four-stage fail-fast local gate orchestrator (`cargo xtask gate [--software-vulkan]`).

use crate::{
    archguard,
    cargo_tree::{Metadata, inventory, requires_display},
    coverage::{self, has_bdd_package},
    dependencies,
    display_broker::{self, BrokerPlan},
    docs, git_check, nextest,
    process::{BuildResult, Runner, execute},
    quality, slice_audit,
    tree::{read_text, write_text},
    wasm,
};
use std::{collections::BTreeMap, path::Path, time::Instant};

/// Execution options for `cargo xtask gate`.
#[derive(Debug, Clone, Default)]
pub(crate) struct GateOptions {
    pub(crate) software_vulkan: bool,
    pub(crate) git_base: Option<String>,
    pub(crate) enforce_global_ratchets: bool,
}

impl GateOptions {
    pub(crate) fn standard(software_vulkan: bool, git_base: Option<String>) -> Self {
        Self {
            software_vulkan,
            git_base,
            enforce_global_ratchets: true,
        }
    }
}

/// Telemetry collected by a passing 4-stage gate run for `gate-receipt.json`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GateOutcome {
    pub(crate) renderer_mode: String,
    pub(crate) display_mode: String,
    pub(crate) display_slots: usize,
    pub(crate) stage_durations_ms: BTreeMap<String, u64>,
    pub(crate) crate_coverage_pct: BTreeMap<String, f64>,
    pub(crate) jscpd_duplication_pct: Option<f64>,
}

struct WorkspaceSplit<'a> {
    workspace: &'a Metadata,
    headless: Vec<String>,
    display: Vec<String>,
}

struct GateCtx<'a> {
    root: &'a Path,
    runner: &'a dyn Runner,
    opts: &'a GateOptions,
}

/// Dispatch `cargo xtask gate [--software-vulkan]`.
pub(crate) fn run(root: &Path, runner: &dyn Runner, args: &[&str]) -> BuildResult<()> {
    let opts = parse_args(args)?;
    run_gate(root, runner, &opts).map(|_| ())
}

/// Execute the 4-stage fail-fast gate and return structured telemetry on success.
pub(crate) fn run_gate(
    root: &Path,
    runner: &dyn Runner,
    opts: &GateOptions,
) -> BuildResult<GateOutcome> {
    let ctx = GateCtx { root, runner, opts };
    let mut durations = BTreeMap::new();
    let (workspaces, jscpd_pct) = run_stage_0(&ctx, &mut durations)?;
    let splits = split_workspaces(&workspaces)?;
    let mut cov = run_stage_1(&ctx, &splits, &mut durations)?;
    let broker = run_stage_2(&ctx, &splits, &mut cov, &mut durations)?;
    run_stage_3(&ctx, &workspaces, broker.as_ref(), &mut durations)?;
    println!(
        "Gate passed all 4 stages for {} Cargo workspace(s).",
        workspaces.len()
    );
    Ok(build_outcome(broker.as_ref(), durations, cov, jscpd_pct))
}

fn parse_args(args: &[&str]) -> BuildResult<GateOptions> {
    match args {
        [] => Ok(GateOptions::standard(false, None)),
        ["--software-vulkan"] => Ok(GateOptions::standard(true, None)),
        _ => Err(format!(
            "gate {args:?}: expected optional --software-vulkan"
        )),
    }
}

fn run_stage_0(
    ctx: &GateCtx<'_>,
    durations: &mut BTreeMap<String, u64>,
) -> BuildResult<(Vec<Metadata>, Option<f64>)> {
    let start = Instant::now();
    println!("== Gate Stage 0: Instant Static & Contract Guards ==");
    let workspaces = run_instant_guards(ctx.root, ctx.runner, ctx.opts)?;
    let jscpd_pct = parse_jscpd_percentage(ctx.root);
    run_workspace_static_checks(ctx.root, ctx.runner, &workspaces)?;
    durations.insert("stage_0_static".into(), elapsed_ms(start));
    Ok((workspaces, jscpd_pct))
}

fn run_instant_guards(
    root: &Path,
    runner: &dyn Runner,
    opts: &GateOptions,
) -> BuildResult<Vec<Metadata>> {
    dependencies::check_pins(root)?;
    quality::gate_tool_versions(root, runner)?;
    run_git_check(root, runner, opts.git_base.as_deref())?;
    let workspaces = inventory(root, runner)?;
    check_archguard(root, &workspaces, opts.enforce_global_ratchets)?;
    slice_audit::run(root, runner)?;
    docs::run(root, runner, &[])?;
    execute(runner, root, &["actionlint", "-shellcheck=", "-pyflakes="])?;
    quality::gate_duplication_check(root, runner)?;
    Ok(workspaces)
}

fn check_archguard(
    root: &Path,
    workspaces: &[Metadata],
    enforce_global_ratchets: bool,
) -> BuildResult<()> {
    let ws = workspaces
        .iter()
        .find(|w| w.workspace_root == root)
        .or_else(|| workspaces.first())
        .ok_or_else(|| format!("{}: expected at least one Cargo workspace", root.display()))?;
    archguard::check_workspace(root, ws, enforce_global_ratchets)
}

fn run_git_check(root: &Path, runner: &dyn Runner, git_base: Option<&str>) -> BuildResult<()> {
    match git_base {
        Some(base) => git_check::run(root, runner, &["--base", base]),
        None => git_check::run(root, runner, &[]),
    }
}

fn run_workspace_static_checks(
    root: &Path,
    runner: &dyn Runner,
    workspaces: &[Metadata],
) -> BuildResult<()> {
    for ws in workspaces {
        execute(
            runner,
            &ws.workspace_root,
            &["cargo", "fmt", "--all", "--", "--check"],
        )?;
    }
    for ws in workspaces {
        run_workspace_clippy(runner, &ws.workspace_root)?;
    }
    if root.join(wasm::WASM_TOOLCHAIN_PATH).is_file() {
        wasm::check(root, runner)?;
    }
    Ok(())
}

fn run_workspace_clippy(runner: &dyn Runner, workspace: &Path) -> BuildResult<()> {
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

fn run_stage_1(
    ctx: &GateCtx<'_>,
    splits: &[WorkspaceSplit<'_>],
    durations: &mut BTreeMap<String, u64>,
) -> BuildResult<BTreeMap<String, f64>> {
    let start = Instant::now();
    println!("== Gate Stage 1: Parallel Headless Coverage (100% CPU Cores) ==");
    let mut metrics = BTreeMap::new();
    for (index, split) in splits.iter().enumerate() {
        run_headless_workspace(ctx, split, index, &mut metrics)?;
    }
    durations.insert("stage_1_headless".into(), elapsed_ms(start));
    Ok(metrics)
}

fn run_headless_workspace(
    ctx: &GateCtx<'_>,
    split: &WorkspaceSplit<'_>,
    index: usize,
    metrics: &mut BTreeMap<String, f64>,
) -> BuildResult<()> {
    if split.headless.is_empty() {
        return Ok(());
    }
    let ws = split.workspace;
    let excludes = headless_excludes(ws, &split.display);
    let report = prepare_cov_report(ctx.root, "headless", index)?;
    nextest::run_headless_coverage(ctx.runner, &ws.workspace_root, &report, &excludes)?;
    record_workspace_cov(&report, ws, &split.headless, metrics)?;
    nextest::run_headless_doctests(ctx.runner, &ws.workspace_root, &excludes)
}

fn prepare_cov_report(root: &Path, tier: &str, index: usize) -> BuildResult<std::path::PathBuf> {
    let report = root.join(format!("target/quality/coverage-{tier}-{index}.json"));
    write_text(&report, "")?;
    Ok(report)
}

fn headless_excludes(workspace: &Metadata, display_crates: &[String]) -> Vec<String> {
    let mut excludes = display_crates.to_vec();
    for bdd in ["oblikovati-bdd", "oblikovati-bdd-legacy"] {
        let present = workspace.packages.iter().any(|p| p.name == bdd);
        if present && !excludes.iter().any(|c| c == bdd) {
            excludes.push(bdd.into());
        }
    }
    excludes
}

fn run_stage_2(
    ctx: &GateCtx<'_>,
    splits: &[WorkspaceSplit<'_>],
    metrics: &mut BTreeMap<String, f64>,
    durations: &mut BTreeMap<String, u64>,
) -> BuildResult<Option<BrokerPlan>> {
    let start = Instant::now();
    println!("== Gate Stage 2: Hardware-GPU / Managed Display Crates Coverage ==");
    if !splits.iter().any(|s| !s.display.is_empty()) {
        durations.insert("stage_2_display".into(), elapsed_ms(start));
        return Ok(None);
    }
    let broker = display_broker::plan(ctx.root, ctx.opts.software_vulkan)?;
    for (index, split) in splits.iter().enumerate() {
        run_display_workspace(ctx, split, index, &broker, metrics)?;
    }
    durations.insert("stage_2_display".into(), elapsed_ms(start));
    Ok(Some(broker))
}

fn run_display_workspace(
    ctx: &GateCtx<'_>,
    split: &WorkspaceSplit<'_>,
    index: usize,
    broker: &BrokerPlan,
    metrics: &mut BTreeMap<String, f64>,
) -> BuildResult<()> {
    if split.display.is_empty() {
        return Ok(());
    }
    let report = prepare_cov_report(ctx.root, "display", index)?;
    let ws = split.workspace;
    run_display_cov(ctx, ws, &report, &split.display, broker)?;
    record_workspace_cov(&report, ws, &split.display, metrics)?;
    run_display_docs(ctx, ws, &split.display, broker)
}

fn run_display_docs(
    ctx: &GateCtx<'_>,
    ws: &Metadata,
    crates: &[String],
    broker: &BrokerPlan,
) -> BuildResult<()> {
    nextest::run_display_doctests(ctx.root, ctx.runner, &ws.workspace_root, crates, broker)
}

fn run_display_cov(
    ctx: &GateCtx<'_>,
    ws: &Metadata,
    report: &Path,
    crates: &[String],
    broker: &BrokerPlan,
) -> BuildResult<()> {
    nextest::run_display_coverage(
        ctx.root,
        ctx.runner,
        &ws.workspace_root,
        report,
        crates,
        broker,
    )
}

fn record_workspace_cov(
    report: &Path,
    ws: &Metadata,
    crates: &[String],
    metrics: &mut BTreeMap<String, f64>,
) -> BuildResult<()> {
    let text = read_text(report)?;
    metrics.extend(coverage::check_packages_coverage_metrics(
        &text, ws, crates,
    )?);
    Ok(())
}

fn run_stage_3(
    ctx: &GateCtx<'_>,
    workspaces: &[Metadata],
    stage2_broker: Option<&BrokerPlan>,
    durations: &mut BTreeMap<String, u64>,
) -> BuildResult<()> {
    let start = Instant::now();
    println!("== Gate Stage 3: Pinned Native UI BDD & Ledger Gate ==");
    quality::gate_behavior_ledger(ctx.root, ctx.runner)?;
    for ws in workspaces {
        run_workspace_bdd(ctx, ws, stage2_broker)?;
    }
    durations.insert("stage_3_bdd".into(), elapsed_ms(start));
    Ok(())
}

fn run_workspace_bdd(
    ctx: &GateCtx<'_>,
    ws: &Metadata,
    stage2_broker: Option<&BrokerPlan>,
) -> BuildResult<()> {
    if !has_bdd_package(ws) {
        return Ok(());
    }
    let owned_broker;
    let broker = match stage2_broker {
        Some(existing) => existing,
        None => {
            owned_broker = display_broker::plan(ctx.root, ctx.opts.software_vulkan)?;
            &owned_broker
        }
    };
    nextest::run_bdd_suite(ctx.root, ctx.runner, &ws.workspace_root, broker)
}

fn split_workspaces<'a>(workspaces: &'a [Metadata]) -> BuildResult<Vec<WorkspaceSplit<'a>>> {
    let mut splits = Vec::with_capacity(workspaces.len());
    for ws in workspaces {
        let (headless, display) = partition_workspace_crates(ws)?;
        splits.push(WorkspaceSplit {
            workspace: ws,
            headless,
            display,
        });
    }
    Ok(splits)
}

fn partition_workspace_crates(ws: &Metadata) -> BuildResult<(Vec<String>, Vec<String>)> {
    let mut headless = Vec::new();
    let mut display = Vec::new();
    for pkg in ws
        .packages
        .iter()
        .filter(|p| !crate::coverage::is_bdd_package(&p.name))
    {
        if requires_display(pkg)? {
            display.push(pkg.name.clone());
        } else {
            headless.push(pkg.name.clone());
        }
    }
    Ok((headless, display))
}

pub(crate) fn parse_jscpd_percentage(root: &Path) -> Option<f64> {
    let path = root.join("target/quality/duplication/jscpd-report.json");
    let text = read_text(&path).ok()?;
    parse_jscpd_json(&text)
}

pub(crate) fn parse_jscpd_json(text: &str) -> Option<f64> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let pct = value
        .get("statistics")?
        .get("total")?
        .get("percentage")?
        .as_f64()?;
    Some((pct * 100.0).round() / 100.0)
}

fn build_outcome(
    broker: Option<&BrokerPlan>,
    stage_durations_ms: BTreeMap<String, u64>,
    crate_coverage_pct: BTreeMap<String, f64>,
    jscpd_duplication_pct: Option<f64>,
) -> GateOutcome {
    let (renderer_mode, display_mode, display_slots) = broker.map_or_else(
        || ("none".into(), "none".into(), 0),
        |p| (p.renderer_mode.clone(), p.display_mode.clone(), p.slots),
    );
    GateOutcome {
        renderer_mode,
        display_mode,
        display_slots,
        stage_durations_ms,
        crate_coverage_pct,
        jscpd_duplication_pct,
    }
}

fn elapsed_ms(start: Instant) -> u64 {
    start.elapsed().as_millis().min(u64::MAX as u128) as u64
}

#[cfg(test)]
mod tests;

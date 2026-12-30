// SPDX-License-Identifier: GPL-2.0-only
//! Step diagnostics, focused native BDD execution, and sealed receipt capture runners.

use super::{
    application::build_application,
    args::{BddArea, CaptureOptions, Compositor, RunOptions, StepsOptions},
    compositor::{CompositorRun, run_under_compositor},
    jobs::{QueueContext, SystemJobs, TEST_BINARY, run_queue},
    ledger::python_bin,
    live_results::LiveResults,
    machine_slots::slot_variables,
};
use crate::{
    display_broker::{self, BrokerPlan, DisplayCommand},
    process::{BuildResult, Runner},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Run fast step-binding diagnostics without opening an OS window, writing `step-bindings.json`.
pub(crate) fn run_steps(root: &Path, runner: &dyn Runner, opts: &StepsOptions) -> BuildResult<()> {
    let reports = allocate_fresh_report_dir(root, opts.area.as_str(), opts.feature.as_deref())?;
    let pkg = resolve_bdd_package(root);
    let test_name = diagnostic_test_name(opts.area);
    let env_owned = build_steps_env(&reports, opts);
    let env_refs: Vec<(&str, &str)> = env_owned
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let args = cargo_test_args(pkg, test_name);
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    println!(
        "BDD step diagnostic report: {}",
        reports.join("step-bindings.json").display()
    );
    println!("+ cargo {}", arg_refs.join(" "));
    runner.stream_env(root, "cargo", &arg_refs, &env_refs)?;
    print!("{}", step_report(&reports.join("step-bindings.json"))?);
    Ok(())
}

/// The steps without a binding and with too many bindings, one on each line (#4429).
///
/// `{"unbound": ["When I press OK"], "ambiguous": []}` gives "1 unbound step(s)" and the step.
pub(super) fn step_report(path: &Path) -> BuildResult<String> {
    let text =
        fs::read_to_string(path).map_err(|cause| format!("read {}: {cause}", path.display()))?;
    let report: serde_json::Value = serde_json::from_str(&text)
        .map_err(|cause| format!("parse {}: {cause}", path.display()))?;
    ["unbound", "ambiguous"]
        .into_iter()
        .map(|kind| step_list(&report, kind))
        .collect()
}

fn step_list(report: &serde_json::Value, kind: &str) -> BuildResult<String> {
    let steps = report[kind].as_array();
    let steps = steps.ok_or_else(|| format!("report field {kind:?}: expected a list of steps"))?;
    let lines = steps.iter().filter_map(serde_json::Value::as_str);
    let lines: String = lines.map(|step| format!("  {step}\n")).collect();
    Ok(format!("{} {kind} step(s)\n{lines}", steps.len()))
}

/// Run focused native UI BDD scenarios under the selected compositor with fresh report allocation.
pub(crate) fn run_native(root: &Path, runner: &dyn Runner, opts: &RunOptions) -> BuildResult<()> {
    let nested = matches!(opts.compositor, Compositor::X11 | Compositor::WaylandWeston);
    let force_headless = nested && !opts.desktop;
    let broker = display_broker::plan_single_display(root, force_headless, opts.software_vulkan)?;
    let environment = |name: &str| std::env::var(name).ok();
    if opts.uses_queue() {
        let context = QueueContext {
            root,
            runner,
            launcher: &SystemJobs,
            broker: &broker,
            environment: &environment,
        };
        return run_queue(&context, opts);
    }
    run_native_with_plan((root, runner), opts, &broker, &environment)
}

/// Execute `bdd run` with an explicit broker plan (used by both production and hermetic unit tests).
pub(crate) fn run_native_with_plan(
    (root, runner): (&Path, &dyn Runner),
    opts: &RunOptions,
    broker: &BrokerPlan,
    environment: &dyn Fn(&str) -> Option<String>,
) -> BuildResult<()> {
    let live = LiveResults::open((root, runner), opts, environment)?;
    let cargo_args = native_test_args(root, runner, resolve_bdd_package(root), opts)?;
    let mut env_owned = Vec::from_iter(build_application(root, runner, environment)?);
    let reports = allocate_native_reports(root, opts)?;
    env_owned.extend(serial_variables(root, &reports, opts, environment));
    let ctx = CompositorRun {
        root,
        broker,
        cargo_args: &cargo_args,
        env_pairs: &env_owned,
    };
    let end = run_under_compositor(runner, opts.compositor, &ctx);
    end_native_run(end, (root, runner), (&reports, opts), &live)
}

/// Print the summary also after a failure, because it tells which scenarios failed.
fn end_native_run(
    end: BuildResult<()>,
    (root, runner): (&Path, &dyn Runner),
    (reports, opts): (&Path, &RunOptions),
    live: &LiveResults,
) -> BuildResult<()> {
    if reports.join("cucumber.json").is_file() {
        live.close((root, runner), reports, &[])?;
    }
    end?;
    require_a_run(reports, opts)
}

fn serial_variables(
    root: &Path,
    reports: &Path,
    opts: &RunOptions,
    environment: &dyn Fn(&str) -> Option<String>,
) -> Vec<(String, String)> {
    let mut variables = run_variables(reports, opts);
    // The time limit of one selected test does not permit a wait for a slot.
    if opts.test.is_none() {
        variables.extend(slot_variables(root, environment));
    }
    variables
}

pub(super) fn allocate_native_reports(root: &Path, opts: &RunOptions) -> BuildResult<PathBuf> {
    let folder = opts.area().map_or("selected-tests", BddArea::as_str);
    let tag = opts.test.as_deref().or(opts.feature());
    let reports = allocate_fresh_report_dir(root, folder, tag)?;
    println!("BDD reports directory: {}", reports.display());
    Ok(reports)
}

/// A test function passes without work when the filter selects a different feature. Thus a filter
/// that selects nothing must not look like a pass.
fn require_a_run(reports: &Path, opts: &RunOptions) -> BuildResult<()> {
    if opts.test.is_some() || reports.join("cucumber.json").is_file() {
        return Ok(());
    }
    Err(format!(
        "bdd run: --feature {:?} --scenario {:?} started no scenario: expected the folder or the \
         path of a feature in the area",
        opts.feature(),
        opts.scenario
    ))
}

/// Run sealed receipt capture + validation (`tools/bdd/live_capture_check.py`) under managed display.
pub(crate) fn run_capture(
    root: &Path,
    runner: &dyn Runner,
    opts: &CaptureOptions,
) -> BuildResult<()> {
    let broker = display_broker::plan_single_display(root, true, opts.software_vulkan)?;
    run_capture_with_plan(root, runner, opts, &broker)
}

/// Execute `bdd capture` with an explicit broker plan.
pub(crate) fn run_capture_with_plan(
    root: &Path,
    runner: &dyn Runner,
    opts: &CaptureOptions,
    broker: &BrokerPlan,
) -> BuildResult<()> {
    let args = build_capture_args(opts, &broker.renderer_mode);
    let cmd = DisplayCommand {
        root,
        workspace: root,
        program: python_bin(),
        args: &args,
        extra_env: &[],
    };
    display_broker::stream_with_display(runner, broker, &cmd)
}

fn build_capture_args(opts: &CaptureOptions, renderer_mode: &str) -> Vec<String> {
    let renderer = opts
        .renderer
        .clone()
        .unwrap_or_else(|| default_renderer_label(renderer_mode));
    vec![
        "-B".into(),
        "tools/bdd/live_capture_check.py".into(),
        "--scenario-id".into(),
        opts.scenario_id.clone(),
        "--output".into(),
        opts.output.clone(),
        "--renderer".into(),
        renderer,
    ]
}

/// Allocate a guaranteed-fresh, empty report directory under `target/benchmarks/<folder>/`.
pub(crate) fn allocate_fresh_report_dir(
    root: &Path,
    folder: &str,
    tag: Option<&str>,
) -> BuildResult<PathBuf> {
    let parent = root.join("target/benchmarks").join(folder);
    fs::create_dir_all(&parent).map_err(|err| format!("create {}: {err}", parent.display()))?;
    let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%S");
    let pid = std::process::id();
    let tag = tag.map_or_else(|| folder.to_owned(), sanitize_slug);
    create_unique_dir(&parent, &format!("{tag}-{stamp}-p{pid}"))
}

fn create_unique_dir(parent: &Path, prefix: &str) -> BuildResult<PathBuf> {
    for seq in 0u32..1000 {
        let candidate = parent.join(format!("{prefix}-{seq:03}"));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(format!("create {}: {err}", candidate.display())),
        }
    }
    Err(format!(
        "allocate report directory in {}: exhausted unique suffixes",
        parent.display()
    ))
}

/// Target `oblikovati-bdd` once #4274 extracts `crates/bdd`, otherwise drive `oblikovati-head`.
pub(crate) fn resolve_bdd_package(root: &Path) -> &'static str {
    if root.join("crates/bdd/Cargo.toml").is_file() {
        "oblikovati-bdd"
    } else {
        "oblikovati-head"
    }
}

fn diagnostic_test_name(area: BddArea) -> &'static str {
    match area {
        BddArea::Sketch => "sketch_step_binding_diagnostic",
        BddArea::AdvancedSurfacing
        | BddArea::Application
        | BddArea::Assembly
        | BddArea::Drawing
        | BddArea::Sketch3d
        | BddArea::SolidModel => "application_step_bindings_cover_selected_source",
    }
}

fn native_test_name(pkg: &str, area: BddArea) -> &'static str {
    if pkg == "oblikovati-bdd" {
        return bdd_package_test_name(area);
    }
    if area == BddArea::Sketch {
        "sketch_scenarios_use_the_native_window"
    } else {
        "application_scenarios_use_the_native_window"
    }
}

fn bdd_package_test_name(area: BddArea) -> &'static str {
    match area {
        BddArea::Application => "application_scenarios_use_the_native_window",
        BddArea::Sketch => "sketch_scenarios_use_the_native_window",
        BddArea::SolidModel => "solid_model_scenarios_",
        BddArea::Assembly => "assembly_scenarios_",
        BddArea::Drawing => "drawing_scenarios_",
        BddArea::Sketch3d => "sketch3d_scenarios_",
        BddArea::AdvancedSurfacing => "advanced_surfacing_scenarios_",
    }
}

/// Nextest refuses a name that selects no test; `cargo test` passes with zero tests.
fn native_test_args(
    root: &Path,
    runner: &dyn Runner,
    pkg: &str,
    opts: &RunOptions,
) -> BuildResult<Vec<String>> {
    let test = match (&opts.test, opts.area()) {
        (Some(test), _) => test,
        (None, Some(area)) => return Ok(cargo_test_args(pkg, native_test_name(pkg, area))),
        (None, None) => return Err("bdd run: expected --test <name> or --area <area>".into()),
    };
    if !crate::nextest::available(runner, root) {
        return Err(format!(
            "bdd run --test {test:?}: expected cargo-nextest; install it with `cargo xtask tools`"
        ));
    }
    Ok(nextest_single_args(pkg, test))
}

fn nextest_single_args(pkg: &str, test: &str) -> Vec<String> {
    [
        "nextest",
        "run",
        "--locked",
        "-p",
        pkg,
        "--tests",
        "--no-capture",
        test,
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn cargo_test_args(pkg: &str, test_name: &str) -> Vec<String> {
    // `--tests` compiled the step crate two times and linked 20 programs to run one test (#4429).
    let target: &[&str] = if pkg == "oblikovati-bdd" {
        &["--test", TEST_BINARY]
    } else {
        &["--lib"]
    };
    let start = ["test", "--locked", "-p", pkg];
    let end = [test_name, "--", "--nocapture", "--test-threads=1"];
    let parts = start.iter().chain(target).chain(&end);
    parts.map(|part| (*part).to_owned()).collect()
}

fn build_steps_env(reports: &Path, opts: &StepsOptions) -> Vec<(String, String)> {
    let mut env = base_bdd_env(reports, Some(opts.area));
    push_opt(&mut env, "OBK_BDD_FEATURE", opts.feature.as_deref());
    push_opt(&mut env, "OBK_BDD_ROOT", opts.root_override.as_deref());
    env
}

/// The variables of a serial run, or of one job. A job reads its features from the queue.
pub(super) fn run_variables(reports: &Path, opts: &RunOptions) -> Vec<(String, String)> {
    let single = !opts.uses_queue();
    let mut env = base_bdd_env(reports, opts.area().filter(|_| single));
    env.push(("XMODIFIERS".into(), "@im=none".into()));
    let feature = opts.feature().filter(|_| single);
    push_opt(&mut env, "OBK_BDD_FEATURE", feature);
    push_opt(&mut env, "OBK_BDD_SCENARIO", opts.scenario.as_deref());
    push_opt(&mut env, "OBK_BDD_ROOT", opts.root_override.as_deref());
    if opts.diagnostic {
        env.push(("OBK_BDD_DIAGNOSTIC".into(), "1".into()));
    }
    if opts.desktop {
        env.push(("OBK_BDD_USE_DESKTOP".into(), "1".into()));
    }
    if opts.taskbar {
        env.push(("OBK_BDD_LABWC_TASKBAR".into(), "1".into()));
    }
    env
}

fn base_bdd_env(reports: &Path, area: Option<BddArea>) -> Vec<(String, String)> {
    let mut env = vec![(
        "OBK_BDD_REPORTS".into(),
        reports.to_string_lossy().into_owned(),
    )];
    if let Some(area) = area.filter(|area| *area != BddArea::Sketch) {
        env.push(("OBK_BDD_AREA".into(), area.as_str().to_owned()));
    }
    env
}

fn push_opt(env: &mut Vec<(String, String)>, key: &str, val: Option<&str>) {
    if let Some(value) = val {
        env.push((key.to_owned(), value.to_owned()));
    }
}

fn default_renderer_label(mode: &str) -> String {
    match mode {
        "hardware" => "Vulkan Hardware GPU under Xvfb".into(),
        "lavapipe" => "Vulkan Lavapipe under Xvfb".into(),
        _ => "Vulkan under Xvfb".into(),
    }
}

fn sanitize_slug(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-');
    if trimmed.is_empty() {
        "run".into()
    } else {
        trimmed.to_owned()
    }
}

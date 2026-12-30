// SPDX-License-Identifier: GPL-2.0-only
//! Typed CLI option parsers for `cargo xtask bdd steps|run|capture|sync`.

use crate::process::BuildResult;

/// Supported MCAD-Scenarios benchmark areas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BddArea {
    AdvancedSurfacing,
    Application,
    Assembly,
    Drawing,
    Sketch,
    Sketch3d,
    SolidModel,
}

impl BddArea {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::AdvancedSurfacing => "advanced-surfacing",
            Self::Application => "application",
            Self::Assembly => "assembly",
            Self::Drawing => "drawing",
            Self::Sketch => "sketch",
            Self::Sketch3d => "sketch3d",
            Self::SolidModel => "solid-model",
        }
    }

    pub(crate) fn parse(raw: &str) -> BuildResult<Self> {
        match raw {
            "advanced-surfacing" => Ok(Self::AdvancedSurfacing),
            "application" => Ok(Self::Application),
            "assembly" => Ok(Self::Assembly),
            "drawing" => Ok(Self::Drawing),
            "sketch" => Ok(Self::Sketch),
            "sketch3d" => Ok(Self::Sketch3d),
            "solid-model" => Ok(Self::SolidModel),
            other => Err(format!(
                "bdd --area {other:?}: expected advanced-surfacing, application, assembly, drawing, sketch, sketch3d, or solid-model"
            )),
        }
    }
}

/// Supported display/compositor harnesses for `cargo xtask bdd run`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Compositor {
    #[default]
    X11,
    WaylandWeston,
    WaylandLabwc,
    AtSpi,
}

impl Compositor {
    pub(crate) fn parse(raw: &str) -> BuildResult<Self> {
        match raw {
            "x11" => Ok(Self::X11),
            "wayland-weston" => Ok(Self::WaylandWeston),
            "wayland-labwc" => Ok(Self::WaylandLabwc),
            "atspi" => Ok(Self::AtSpi),
            other => Err(format!(
                "bdd --compositor {other:?}: expected x11, wayland-weston, wayland-labwc, or atspi"
            )),
        }
    }
}

/// Options for `cargo xtask bdd steps`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StepsOptions {
    pub(crate) area: BddArea,
    pub(crate) feature: Option<String>,
    pub(crate) root_override: Option<String>,
}

/// A feature of an area; without a name it is the complete area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FeatureChoice {
    pub(crate) area: BddArea,
    pub(crate) feature: Option<String>,
}

/// Options for `cargo xtask bdd run`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RunOptions {
    /// Without a choice, `test` selects the tests of the package.
    pub(crate) choices: Vec<FeatureChoice>,
    pub(crate) test: Option<String>,
    /// The number of scenarios that run at the same time, each on its own display.
    pub(crate) jobs: Option<usize>,
    pub(crate) scenario: Option<String>,
    /// Take the stored results of this commit, and run only the scenarios without a result.
    pub(crate) baseline: Option<String>,
    /// Compare the results with the stored results of this commit.
    pub(crate) compare: Option<String>,
    pub(crate) diagnostic: bool,
    pub(crate) compositor: Compositor,
    pub(crate) taskbar: bool,
    pub(crate) software_vulkan: bool,
    pub(crate) desktop: bool,
    pub(crate) root_override: Option<String>,
}

impl RunOptions {
    pub(crate) fn area(&self) -> Option<BddArea> {
        self.choices.first().map(|choice| choice.area)
    }

    pub(crate) fn feature(&self) -> Option<&str> {
        self.choices.first()?.feature.as_deref()
    }

    /// Several features use the queue also without `--jobs`, because one test takes one feature.
    /// A baseline uses it, because only the queue can leave out one scenario.
    pub(crate) fn uses_queue(&self) -> bool {
        self.jobs.is_some() || self.choices.len() > 1 || self.baseline.is_some()
    }
}

/// Options for `cargo xtask bdd capture`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CaptureOptions {
    pub(crate) scenario_id: String,
    pub(crate) output: String,
    pub(crate) renderer: Option<String>,
    pub(crate) software_vulkan: bool,
}

/// Options for `cargo xtask bdd sync`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SyncOptions {
    pub(crate) live_dir: String,
    pub(crate) baseline: String,
    pub(crate) update: bool,
}

pub(crate) fn parse_steps(args: &[&str]) -> BuildResult<StepsOptions> {
    let (mut area, mut feature, mut root_override, mut idx) = (None, None, None, 0);
    while idx < args.len() {
        idx = consume_steps_arg(args, idx, &mut area, &mut feature, &mut root_override)?;
    }
    let area = area.ok_or(
        "bdd steps: expected --area <advanced-surfacing|application|assembly|drawing|sketch|sketch3d|solid-model>",
    )?;
    Ok(StepsOptions {
        area,
        feature,
        root_override,
    })
}

fn consume_steps_arg(
    args: &[&str],
    idx: usize,
    area: &mut Option<BddArea>,
    feature: &mut Option<String>,
    root_override: &mut Option<String>,
) -> BuildResult<usize> {
    match args[idx] {
        "--area" => {
            let val = take_value(args, idx, "--area")?;
            *area = Some(BddArea::parse(val)?);
            Ok(idx + 2)
        }
        "--feature" => assign_opt(args, idx, "--feature", feature),
        "--root" => assign_opt(args, idx, "--root", root_override),
        other => Err(format!(
            "bdd steps {other:?}: expected --area <area> [--feature <slug>] [--root <dir>]"
        )),
    }
}

#[derive(Default)]
struct RunParseState {
    /// Each `--area` with the `--feature` values after it.
    areas: Vec<(Option<BddArea>, Vec<String>)>,
    test: Option<String>,
    jobs: Option<usize>,
    scenario: Option<String>,
    baseline: Option<String>,
    compare: Option<String>,
    diagnostic: bool,
    compositor: Compositor,
    taskbar: bool,
    software_vulkan: bool,
    desktop: bool,
    root_override: Option<String>,
}

impl RunParseState {
    /// `--feature x --area a` was always correct, thus the first area takes the features before it.
    fn open_area(&mut self, area: BddArea) {
        match self.areas.last_mut() {
            Some((slot @ None, _)) => *slot = Some(area),
            _ => self.areas.push((Some(area), Vec::new())),
        }
    }

    fn add_feature(&mut self, feature: &str) {
        if self.areas.is_empty() {
            self.areas.push((None, Vec::new()));
        }
        if let Some((_, features)) = self.areas.last_mut() {
            features.push(feature.to_owned());
        }
    }
}

fn parse_jobs(raw: &str) -> BuildResult<usize> {
    let jobs = raw.parse().ok().filter(|jobs| *jobs > 0);
    jobs.ok_or_else(|| format!("bdd run --jobs {raw:?}: expected a number above 0"))
}

pub(crate) fn parse_run(args: &[&str]) -> BuildResult<RunOptions> {
    let mut state = RunParseState::default();
    let mut idx = 0;
    while idx < args.len() {
        idx = consume_run_arg(args, idx, &mut state)?;
    }
    require_area_or_test(&state)?;
    let options = run_options(state)?;
    require_private_jobs(&options)?;
    Ok(options)
}

fn run_options(state: RunParseState) -> BuildResult<RunOptions> {
    let choices = feature_choices(&state)?;
    Ok(RunOptions {
        choices,
        test: state.test,
        jobs: state.jobs,
        scenario: state.scenario,
        baseline: state.baseline,
        compare: state.compare,
        diagnostic: state.diagnostic,
        compositor: state.compositor,
        taskbar: state.taskbar,
        software_vulkan: state.software_vulkan,
        desktop: state.desktop,
        root_override: state.root_override,
    })
}

/// `--area a --feature x --feature y --area b` gives a/x, a/y, and all of b.
fn feature_choices(state: &RunParseState) -> BuildResult<Vec<FeatureChoice>> {
    let mut choices = Vec::new();
    for (area, features) in &state.areas {
        let area =
            area.ok_or_else(|| format!("bdd run --feature {features:?}: expected --area"))?;
        let named = features.iter().cloned().map(Some);
        let all = features.is_empty().then_some(None);
        let features = named.chain(all);
        choices.extend(features.map(|feature| FeatureChoice { area, feature }));
    }
    Ok(choices)
}

/// The windows of several jobs would take the input of each other on one desktop.
fn require_private_jobs(options: &RunOptions) -> BuildResult<()> {
    let private = options.compositor == Compositor::X11 && !options.desktop;
    if !options.uses_queue() || (private && options.test.is_none()) {
        return Ok(());
    }
    Err(format!(
        "bdd run with --jobs {:?} and {} feature(s): expected the compositor x11, no --desktop, \
         and no --test",
        options.jobs,
        options.choices.len()
    ))
}

/// A test name selects its own scenarios, thus a second selection has no meaning.
fn require_area_or_test(state: &RunParseState) -> BuildResult<()> {
    let scoped = !state.areas.is_empty() || state.scenario.is_some();
    match (&state.test, state.areas.is_empty()) {
        (Some(test), _) if scoped => Err(format!(
            "bdd run --test {test:?}: expected no --area, --feature, or --scenario with it"
        )),
        (None, true) => Err(
            "bdd run: expected --test <name> or --area <advanced-surfacing|application|assembly|drawing|sketch|sketch3d|solid-model>"
                .into(),
        ),
        _ => Ok(()),
    }
}

fn consume_run_arg(args: &[&str], idx: usize, state: &mut RunParseState) -> BuildResult<usize> {
    if consume_run_bool(args[idx], state) {
        return Ok(idx + 1);
    }
    match args[idx] {
        "--area" => parse_enum_flag(args, idx, "--area", BddArea::parse, |v| state.open_area(v)),
        "--jobs" => parse_enum_flag(args, idx, "--jobs", parse_jobs, |v| state.jobs = Some(v)),
        "--compositor" => parse_enum_flag(args, idx, "--compositor", Compositor::parse, |v| {
            state.compositor = v
        }),
        "--feature" => {
            state.add_feature(take_value(args, idx, "--feature")?);
            Ok(idx + 2)
        }
        other => match text_slot(other, state) {
            Some(slot) => assign_opt(args, idx, other, slot),
            None => Err(format!("bdd run {other:?}: unexpected flag")),
        },
    }
}

/// The place for the value of an option that is only a text.
fn text_slot<'a>(flag: &str, state: &'a mut RunParseState) -> Option<&'a mut Option<String>> {
    match flag {
        "--scenario" => Some(&mut state.scenario),
        "--baseline" => Some(&mut state.baseline),
        "--compare" => Some(&mut state.compare),
        "--test" => Some(&mut state.test),
        "--root" => Some(&mut state.root_override),
        _ => None,
    }
}

fn parse_enum_flag<T>(
    args: &[&str],
    idx: usize,
    flag: &str,
    parser: fn(&str) -> BuildResult<T>,
    assign: impl FnOnce(T),
) -> BuildResult<usize> {
    assign(parser(take_value(args, idx, flag)?)?);
    Ok(idx + 2)
}

fn consume_run_bool(flag: &str, state: &mut RunParseState) -> bool {
    match flag {
        "--diagnostic" => state.diagnostic = true,
        "--taskbar" => state.taskbar = true,
        "--software-vulkan" => state.software_vulkan = true,
        "--desktop" => state.desktop = true,
        _ => return false,
    }
    true
}

#[derive(Default)]
struct CaptureParseState {
    id: Option<String>,
    out: Option<String>,
    renderer: Option<String>,
    sw: bool,
}

pub(crate) fn parse_capture(args: &[&str]) -> BuildResult<CaptureOptions> {
    let mut state = CaptureParseState::default();
    let mut idx = 0;
    while idx < args.len() {
        idx = consume_capture_arg(args, idx, &mut state)?;
    }
    Ok(CaptureOptions {
        scenario_id: state.id.ok_or("bdd capture: expected --scenario-id <id>")?,
        output: state
            .out
            .ok_or("bdd capture: expected --output <receipt-dir>")?,
        renderer: state.renderer,
        software_vulkan: state.sw,
    })
}

fn consume_capture_arg(
    args: &[&str],
    idx: usize,
    state: &mut CaptureParseState,
) -> BuildResult<usize> {
    match args[idx] {
        "--scenario-id" => assign_opt(args, idx, "--scenario-id", &mut state.id),
        "--output" => assign_opt(args, idx, "--output", &mut state.out),
        "--renderer" => assign_opt(args, idx, "--renderer", &mut state.renderer),
        "--software-vulkan" => {
            state.sw = true;
            Ok(idx + 1)
        }
        other => Err(format!("bdd capture {other:?}: unexpected flag")),
    }
}

pub(crate) fn parse_sync(args: &[&str]) -> BuildResult<SyncOptions> {
    let live_dir = args
        .first()
        .filter(|v| !v.is_empty() && !v.starts_with('-'))
        .ok_or("bdd sync: expected <live-dir> [--baseline <path>] [--update]")?;
    let mut baseline = "architecture/rust-port/bdd-source-inventory.json".to_owned();
    let mut update = false;
    let mut idx = 1;
    while idx < args.len() {
        idx = consume_sync_arg(args, idx, &mut baseline, &mut update)?;
    }
    Ok(SyncOptions {
        live_dir: (*live_dir).to_owned(),
        baseline,
        update,
    })
}

fn consume_sync_arg(
    args: &[&str],
    idx: usize,
    baseline: &mut String,
    update: &mut bool,
) -> BuildResult<usize> {
    match args[idx] {
        "--update" => {
            *update = true;
            Ok(idx + 1)
        }
        "--baseline" => {
            *baseline = take_value(args, idx, "--baseline")?.to_owned();
            Ok(idx + 2)
        }
        other => Err(format!(
            "bdd sync {other:?}: expected <live-dir> [--baseline <path>] [--update]"
        )),
    }
}

fn assign_opt(
    args: &[&str],
    idx: usize,
    flag: &str,
    slot: &mut Option<String>,
) -> BuildResult<usize> {
    *slot = Some(take_value(args, idx, flag)?.to_owned());
    Ok(idx + 2)
}

fn take_value<'a>(args: &[&'a str], idx: usize, flag: &str) -> BuildResult<&'a str> {
    args.get(idx + 1)
        .copied()
        .filter(|v| !v.is_empty() && !v.starts_with('-'))
        .ok_or_else(|| format!("bdd {flag}: expected a value"))
}

#[cfg(test)]
#[path = "args_tests.rs"]
mod tests;

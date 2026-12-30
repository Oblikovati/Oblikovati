// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber execution, tee report staging, and world provenance finalization for `oblikovati-bdd`.

use crate::{BddArea, BddWorld, RecordedInput, report};
use cucumber::{
    World as _, WriterExt as _,
    gherkin::Scenario,
    writer::{self, Stats},
};
use std::{
    fs::File,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

std::thread_local! {
    static ACTIVE_BDD_AREA: std::cell::Cell<Option<BddArea>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn current_active_bdd_area() -> Option<BddArea> {
    ACTIVE_BDD_AREA.with(std::cell::Cell::get)
}

/// The scenarios of the source files that a run takes. An empty choice takes all of them.
#[derive(Clone, Debug, Default)]
pub(crate) struct ScenarioChoice {
    /// The text of the user that the name must contain, in upper or lower case.
    pub text: Option<String>,
    /// Take each scenario whose number divided by the second value leaves the first value.
    pub shard: Option<(usize, usize)>,
    /// The source line of one scenario; each example of an outline has its own line.
    pub line: Option<usize>,
}

impl ScenarioChoice {
    fn accepts(&self, scenario: &Scenario, seq: &AtomicUsize) -> bool {
        self.accepts_name(&scenario.name)
            && self.line.is_none_or(|line| line == scenario.position.line)
            && self
                .shard
                .is_none_or(|(index, total)| seq.fetch_add(1, Ordering::Relaxed) % total == index)
    }

    /// `text: Some(" Loft ")` accepts "Make a loft".
    pub(crate) fn accepts_name(&self, name: &str) -> bool {
        let text = self.text.as_deref().unwrap_or_default().trim();
        let name = name.to_ascii_lowercase();
        name.contains(&text.to_ascii_lowercase())
    }
}

pub(crate) struct CucumberRunStats {
    pub passed_steps: usize,
    pub failed_steps: usize,
    pub skipped_steps: usize,
    pub parsing_errors: usize,
    pub execution_has_failed: bool,
}

impl CucumberRunStats {
    fn from_writer(writer: &impl Stats<BddWorld>) -> Self {
        Self {
            passed_steps: writer.passed_steps(),
            failed_steps: writer.failed_steps(),
            skipped_steps: writer.skipped_steps(),
            parsing_errors: writer.parsing_errors(),
            execution_has_failed: writer.execution_has_failed(),
        }
    }
}

pub(crate) fn run_cucumber_scenarios(
    feature_root: &Path,
    choice: &ScenarioChoice,
    report_dir: Option<&Path>,
    provenance_err: &Arc<Mutex<Option<String>>>,
    recorded_provenance: &Arc<Mutex<Vec<RecordedInput>>>,
) -> Result<CucumberRunStats, String> {
    ACTIVE_BDD_AREA.with(|slot| slot.set(infer_area_from_path(feature_root)));
    if let Some(dir) = report_dir {
        return run_cucumber_with_report_files(
            feature_root,
            dir,
            choice,
            provenance_err,
            recorded_provenance,
        );
    }
    let writer = writer::Basic::stdout().summarized().normalized();
    Ok(run_cucumber_with_writer(
        feature_root,
        choice,
        writer,
        provenance_err,
        recorded_provenance,
    ))
}

fn run_cucumber_with_report_files(
    feature_root: &Path,
    report_dir: &Path,
    choice: &ScenarioChoice,
    provenance_err: &Arc<Mutex<Option<String>>>,
    recorded_provenance: &Arc<Mutex<Vec<RecordedInput>>>,
) -> Result<CucumberRunStats, String> {
    report::claim_report_dir(report_dir)?;
    let staging = tempfile::tempdir_in(report_dir)
        .map_err(|e| format!("create report staging dir in {}: {e}", report_dir.display()))?;
    let json_path = staging.path().join("cucumber.json");
    let junit_path = staging.path().join("junit.xml");
    let writer = writer::Basic::stdout()
        .summarized()
        .tee::<BddWorld, _>(writer::Json::for_tee(create_report_file(&json_path)?))
        .tee::<BddWorld, _>(writer::JUnit::for_tee(create_report_file(&junit_path)?, 1))
        .normalized();
    let stats = run_cucumber_with_writer(
        feature_root,
        choice,
        writer,
        provenance_err,
        recorded_provenance,
    );
    report::merge_cucumber_json_file(report_dir, &json_path)?;
    report::merge_junit_xml_file(report_dir, &junit_path)?;
    Ok(stats)
}

fn run_cucumber_with_writer<W>(
    feature_root: &Path,
    choice: &ScenarioChoice,
    writer: W,
    provenance_err: &Arc<Mutex<Option<String>>>,
    recorded_provenance: &Arc<Mutex<Vec<RecordedInput>>>,
) -> CucumberRunStats
where
    W: cucumber::Writer<BddWorld> + Stats<BddWorld> + writer::Normalized + 'static,
    W::Cli: Default,
{
    let err_slot = Arc::clone(provenance_err);
    let prov_slot = Arc::clone(recorded_provenance);
    let runner = BddWorld::cucumber()
        .max_concurrent_scenarios(1)
        .with_writer(writer)
        .with_default_cli()
        .fail_on_skipped()
        .after(move |feature, _, sc, finished, mut world| {
            if !matches!(finished, cucumber::event::ScenarioFinished::StepPassed)
                && let Some(world) = world.as_deref_mut()
            {
                // Its open dialog or changed view would make the next scenarios fail too.
                world.shell.isolated_profile = true;
            }
            let meta = (
                feature
                    .path
                    .as_deref()
                    .and_then(Path::to_str)
                    .unwrap_or("")
                    .to_owned(),
                sc.name.clone(),
                !sc.examples.is_empty(),
                sc.position.line,
            );
            finalize_world_fut(world, Arc::clone(&err_slot), Arc::clone(&prov_slot), meta)
        });
    let seq = AtomicUsize::new(0);
    let choice = choice.clone();
    let selected = move |_: &_, _: Option<&_>, sc: &Scenario| choice.accepts(sc, &seq);
    let result = futures::executor::block_on(runner.filter_run(feature_root, selected));
    CucumberRunStats::from_writer(&result)
}

fn infer_area_from_path(path: &Path) -> Option<BddArea> {
    let norm = format!("{}/", path.to_string_lossy().replace('\\', "/"));
    [
        BddArea::Sketch3d,
        BddArea::AdvancedSurfacing,
        BddArea::SolidModel,
        BddArea::Assembly,
        BddArea::Drawing,
        BddArea::Application,
        BddArea::Sketch,
    ]
    .into_iter()
    .find(|area| norm.contains(&format!("/features/{}/", area.as_str())))
}

fn create_report_file(path: &Path) -> Result<File, String> {
    File::create(path).map_err(|e| format!("create report file {}: {e}", path.display()))
}

fn finalize_world_fut(
    world: Option<&mut BddWorld>,
    provenance_err: Arc<Mutex<Option<String>>>,
    recorded_provenance: Arc<Mutex<Vec<RecordedInput>>>,
    meta: (String, String, bool, usize),
) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + '_>> {
    Box::pin(async move { finalize_world(world, &provenance_err, &recorded_provenance, &meta) })
}

fn finalize_world(
    world: Option<&mut BddWorld>,
    provenance_err: &Mutex<Option<String>>,
    recorded_provenance: &Mutex<Vec<RecordedInput>>,
    meta: &(String, String, bool, usize),
) {
    let Some(w) = world else {
        return;
    };
    crate::steps::shell::write_scenario_final_capture(w, &meta.0, &meta.1, meta.2, meta.3);
    if let Ok(mut entries) = recorded_provenance.lock() {
        entries.extend(w.provenance.entries().iter().cloned());
    }
    if let Err(err) = w.provenance.verify_acceptance()
        && let Ok(mut guard) = provenance_err.lock()
    {
        *guard = Some(err);
    }
    w.recycle_app();
    // A failed step keeps the world for the report, and the next scenario needs the slot.
    w.machine_slot = None;
}

pub(crate) fn validate_cucumber_outcome(
    area: BddArea,
    stats: &CucumberRunStats,
) -> Result<(), String> {
    if stats.execution_has_failed || stats.passed_steps == 0 {
        return Err(format!(
            "BDD area {}: passed_steps={} failed_steps={} skipped_steps={} parsing_errors={}",
            area.as_str(),
            stats.passed_steps,
            stats.failed_steps,
            stats.skipped_steps,
            stats.parsing_errors
        ));
    }
    Ok(())
}

// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber execution harness extracted from `benchmark.rs`.
use super::*;
use cucumber::writer;
use std::{fs, path::PathBuf};

pub(super) const BDD_SHARD_COUNT: usize = 4;

/// True when the caller narrowed the BDD run via environment variables.
pub(super) fn explicit_bdd_filter_active() -> bool {
    [
        "OBK_BDD_FEATURE",
        "OBK_BDD_SCENARIO",
        "OBK_BDD_AREA",
        "OBK_BDD_DIAGNOSTIC",
        "OBK_BDD_REPORTS",
    ]
    .iter()
    .any(|key| std::env::var_os(key).is_some())
}

pub(super) fn feature_shard_bucket(feature: &cucumber::gherkin::Feature) -> usize {
    let key = feature
        .path
        .as_ref()
        .and_then(|path| path.parent())
        .and_then(|folder| folder.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or(&feature.name);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in key.as_bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    (hash as usize) % BDD_SHARD_COUNT
}

/// Run one area's features (optionally restricted to one deterministic shard bucket).
/// `OBK_BDD_SCENARIO` narrows a run to matching scenario names.
pub(super) fn run_scenarios_sharded(
    root: PathBuf,
    keep_feature: fn(&cucumber::gherkin::Feature) -> bool,
    shard: Option<usize>,
) {
    let before = scenario_revision::inspect(&root);
    let source = gap_runner::read_sources(&root);
    if std::env::var_os("OBK_BDD_DIAGNOSTIC").is_some() {
        gap_runner::run(&root, keep_feature);
        let after = scenario_revision::inspect(&root);
        let source_changed = source != gap_runner::read_sources(&root);
        scenario_revision::save(
            &world::reports_folder().join("source-revision.json"),
            &before,
            &after,
            source_changed,
        );
        let result = world::reports_folder().join("gap-report.json");
        scenario_revision::require_pinned(&scenario_root(), &[&result]);
        scenario_revision::require_unchanged(&before, &after, source_changed, &[&result]);
        return;
    }
    let reports = world::reports_folder();
    fs::create_dir_all(&reports).unwrap();
    let arguments = scenario_arguments::Capture::default();
    let capture = arguments.clone();
    let capture_root = scenario_root();
    let json = report_destination::create_file(&reports.join("cucumber.json")).unwrap();
    let junit = report_destination::create_file(&reports.join("junit.xml")).unwrap();
    let writer = writer::Basic::stdout()
        .summarized()
        .tee::<ApplicationWorld, _>(writer::Json::for_tee(json))
        .tee::<ApplicationWorld, _>(writer::JUnit::for_tee(junit, 1))
        .normalized();
    let result = futures::executor::block_on(
        ApplicationWorld::cucumber()
            .max_concurrent_scenarios(1)
            .with_writer(writer)
            // After `with_writer`, which resets the CLI: libtest's arguments are not Cucumber's.
            .with_default_cli()
            .fail_on_skipped_with(|_, _, _| true)
            .before(move |feature, rule, scenario, world| {
                let namespace = scenario_capture_namespace(feature, scenario);
                scenario_arguments::record(&capture, &capture_root, feature, rule, scenario);
                let feature_path = feature.path.clone();
                Box::pin(async move {
                    world.set_capture_namespace(namespace);
                    world.scenario_feature_path = feature_path;
                })
            })
            .after(|feature, _, scenario, _, world| {
                let name = capture_name(feature, scenario);
                Box::pin(async move {
                    if let Some(world) = world {
                        world.save_final_capture(&name);
                        world.close();
                    }
                })
            })
            .filter_run(root.clone(), move |feature, rule, scenario| {
                if let Some(reason) = capture_only::reason(feature, rule, scenario) {
                    println!("Not executed ({reason}): {}", scenario.name);
                    return false;
                }
                if let Some(target_shard) = shard
                    && feature_shard_bucket(feature) != target_shard
                {
                    return false;
                }
                keep_feature(feature) && scenario_selected(&scenario.name)
            }),
    );
    let after = scenario_revision::inspect(&root);
    scenario_arguments::save(
        &reports.join("scenario-arguments.json"),
        &reports.join("cucumber.json"),
        &arguments,
    );
    let source_changed = source != gap_runner::read_sources(&root);
    scenario_revision::save(
        &reports.join("source-revision.json"),
        &before,
        &after,
        source_changed,
    );
    let cucumber = reports.join("cucumber.json");
    let junit = reports.join("junit.xml");
    let argument_report = reports.join("scenario-arguments.json");
    let results = [
        cucumber.as_path(),
        junit.as_path(),
        argument_report.as_path(),
    ];
    scenario_revision::require_pinned(&scenario_root(), &results);
    scenario_revision::require_unchanged(&before, &after, source_changed, &results);
    if result.execution_has_failed() {
        report_parser_errors(&root);
    }
    assert!(
        !result.execution_has_failed(),
        "scenario benchmark: expected no failed, undefined, or skipped steps"
    );
    assert!(
        result.passed_steps() > 0,
        "scenario benchmark: expected at least one executed scenario"
    );
}

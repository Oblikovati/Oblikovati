// SPDX-License-Identifier: GPL-2.0-only
//! Fast hermetic unit tests for `oblikovati-bdd` (`BddArea`, `pump_until`, provenance ledger,
//! decomposed `BddWorld`, and step-binding diagnostic reporting).

use crate::{
    areas::{BddArea, discover_features, resolve_feature_path, write_step_binding_diagnostic},
    input::{InputChannelProvenance, InputProvenanceLedger},
    wait::pump_until,
    world::BddWorld,
};
use std::time::Duration;

#[test]
fn bdd_areas_cover_all_six_domains_including_solid_model_without_skipping() {
    assert_eq!(BddArea::ALL.len(), 6);
    for slug in [
        "application",
        "sketch",
        "solid-model",
        "assembly",
        "drawing",
        "sketch3d",
    ] {
        let area = BddArea::parse(slug).expect("known area slug");
        assert_eq!(area.as_str(), slug);
        let dir = area.bundled_dir();
        let files = discover_features(&dir).expect("bundled feature files");
        assert!(
            !files.is_empty(),
            "area {slug} must ship at least one black-box .feature file in {}",
            dir.display()
        );
    }
    assert!(BddArea::parse("solid_model").is_ok());
    assert!(BddArea::parse("unknown-area").is_err());
}

#[test]
fn pump_until_succeeds_within_frame_budget_and_times_out_cleanly() {
    let counter = std::cell::Cell::new(0usize);
    let outcome = pump_until(
        "counter reaches 3",
        10,
        Duration::ZERO,
        |_| {
            counter.set(counter.get() + 1);
            Ok(())
        },
        || Ok(counter.get() >= 3),
    )
    .expect("pump_until should succeed");
    assert_eq!(outcome.frames, 3);

    let err = pump_until("never true", 4, Duration::ZERO, |_| Ok(()), || Ok(false))
        .expect_err("pump_until should time out cleanly");
    assert!(err.contains("never true"));
    assert!(err.contains("4 frames"));
}

#[test]
fn input_provenance_rejects_synthetic_channel_in_acceptance_mode() {
    let mut non_acceptance = InputProvenanceLedger::new(false);
    non_acceptance
        .record("diagnostic_shortcut", InputChannelProvenance::Synthetic)
        .expect("diagnostic mode permits synthetic provenance");
    non_acceptance.verify_acceptance().unwrap();

    let mut acceptance = InputProvenanceLedger::new(true);
    acceptance
        .record("x11_click", InputChannelProvenance::NativeOsX11XTest)
        .expect("native OS X11 XTest accepted");
    acceptance
        .record(
            "wire.documents.create",
            InputChannelProvenance::PublicWireApi,
        )
        .expect("public wire API accepted");
    acceptance.verify_acceptance().unwrap();

    let err = acceptance
        .record("bypass_hotkey", InputChannelProvenance::Synthetic)
        .expect_err("acceptance mode must fail synthetic input provenance");
    assert!(err.contains("acceptance provenance violation"));
    assert!(InputChannelProvenance::NativeOsX11XTest.is_native_os());
    assert!(InputChannelProvenance::Synthetic.is_synthetic());
}

#[test]
fn world_decomposes_state_across_five_contexts_and_writes_step_diagnostic_json() {
    let world = BddWorld::new();
    assert!(world.shell.active_document_name.is_none());
    assert!(world.sketch.active_sketch_index.is_none());
    assert!(world.part.last_feature_id.is_none());
    assert!(world.assembly.occurrence_names.is_empty());
    assert_eq!(world.drawing.sheet_count, 0);

    let tmp = tempfile::tempdir().unwrap();
    let src = resolve_feature_path(BddArea::SolidModel, None, None);
    let report =
        write_step_binding_diagnostic(BddArea::SolidModel, &src, Some(tmp.path())).unwrap();
    assert_eq!(report.area, "solid-model");
    assert_eq!(report.runner, "oblikovati-bdd");
    assert!(report.scenario_count >= 1);
    assert!(report.step_count >= 3);
    assert!(tmp.path().join("step-bindings.json").is_file());
}

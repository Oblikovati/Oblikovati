// SPDX-License-Identifier: GPL-2.0-only
//! Fast Tier-1 unit tests for `oblikovati-bdd` snapshot verification, provenance, wait, and areas.

use crate::{
    areas::{BddArea, discover_features, resolve_feature_path},
    driver::{LaunchMode, await_automation_addr, effective_child_env},
    input::{InputChannelProvenance, InputProvenanceLedger},
    snapshot::{resolve_root_with, validate_gate_filters, verify_required},
    wait::pump_until,
};
use std::{io::Cursor, path::Path, time::Duration};

#[test]
fn bdd_area_taxonomy_covers_all_seven_areas_including_solid_model_and_surfacing() {
    assert_eq!(BddArea::ALL.len(), 7);
    for area in BddArea::ALL {
        assert_eq!(BddArea::parse(area.as_str()).unwrap(), area);
        assert!(
            !area.ported_scenarios().is_empty(),
            "area {} must have ported pinned scenarios",
            area.as_str()
        );
    }
    assert!(BddArea::parse("nonexistent").is_err());
}

#[test]
fn strict_pinned_gate_refuses_filters_and_unverified_roots() {
    assert!(validate_gate_filters(true, &[]).is_ok());
    assert!(validate_gate_filters(false, &["OBK_BDD_FEATURE"]).is_ok());
    assert!(validate_gate_filters(true, &["OBK_BDD_FEATURE"]).is_err());
    assert!(validate_gate_filters(true, &["OBK_BDD_DIAGNOSTIC"]).is_err());

    let tmp = tempfile::tempdir().unwrap();
    assert!(verify_required(tmp.path(), true, false).is_ok());
    let err = verify_required(tmp.path(), true, true).unwrap_err();
    assert!(err.contains("expected pinned clean checkout"), "{err}");
}

#[test]
fn pinned_snapshot_restores_and_covers_all_six_bundled_areas() {
    let checkout = resolve_root_with(None, true).expect("restore pinned snapshot");
    // The 2026-12-03 local snapshot bundle excludes `advanced-surfacing` (see current.json);
    // live OBK_BDD_ROOT checkouts supply `features/advanced-surfacing/`.
    for area in BddArea::ALL
        .into_iter()
        .filter(|a| *a != BddArea::AdvancedSurfacing)
    {
        let dir = resolve_feature_path(&checkout, area, None);
        let features = discover_features(&dir).expect("discover pinned features");
        assert!(
            !features.is_empty(),
            "area {} must discover pinned .feature files",
            area.as_str()
        );
    }
}

#[test]
fn acceptance_provenance_rejects_synthetic_and_launch_defaults_to_live_window() {
    let mut ledger = InputProvenanceLedger::new(true);
    ledger
        .record("x11_click", InputChannelProvenance::NativeOsX11XTest)
        .unwrap();
    assert!(ledger.has_native_os_input());
    assert!(
        ledger
            .record("fake", InputChannelProvenance::Synthetic)
            .is_err()
    );
    assert_eq!(LaunchMode::from_env(), LaunchMode::LiveWindowTcp);
}

#[test]
fn pump_until_succeeds_within_budget_and_fails_on_timeout() {
    let ticks = std::cell::Cell::new(0usize);
    let outcome = pump_until(
        "converge",
        5,
        Duration::ZERO,
        |_| {
            ticks.set(ticks.get() + 1);
            Ok(())
        },
        || Ok(ticks.get() >= 3),
    )
    .unwrap();
    assert_eq!(outcome.frames_pumped, 3);

    let err = pump_until("never", 2, Duration::ZERO, |_| Ok(()), || Ok(false)).unwrap_err();
    assert!(err.contains("within 2 frame(s)"), "{err}");
}

#[test]
fn effective_child_env_disables_auto_update_isolates_config_and_honors_overrides() {
    let defaults = effective_child_env(Some(Path::new("/tmp/obk-cfg")), &[]);
    assert_eq!(
        defaults,
        vec![
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE".into(), "1".into()),
            ("OBK_CONFIG_DIR".into(), "/tmp/obk-cfg".into()),
        ]
    );
    let overridden = effective_child_env(
        Some(Path::new("/tmp/obk-cfg")),
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "0"),
            ("OBK_CONFIG_DIR", "/custom/cfg"),
        ],
    );
    assert_eq!(
        overridden,
        vec![
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE".into(), "0".into()),
            ("OBK_CONFIG_DIR".into(), "/custom/cfg".into()),
        ]
    );
}

#[test]
fn await_automation_addr_extracts_address_and_rejects_early_eof() {
    let data = Cursor::new(b"startup log\nOBK_AUTOMATION_ADDR=127.0.0.1:41234\ntrailing\n");
    let (addr, drain) = await_automation_addr(data, Duration::from_secs(2)).unwrap();
    assert_eq!(addr, "127.0.0.1:41234");
    drain.join().unwrap();

    let empty = Cursor::new(b"no addr here\n");
    let err = await_automation_addr(empty, Duration::from_secs(2)).unwrap_err();
    assert!(err.contains("OBK_AUTOMATION_ADDR"), "{err}");
}

#[test]
fn drag_interpolation_and_keyboard_keysym_mapping_handle_valid_and_invalid_inputs() {
    use crate::input_actions::{
        KEYSYM_ESCAPE, KEYSYM_RETURN, KEYSYM_TAB, ascii_to_keysym, interpolate_drag_points,
        named_key_keysym,
    };
    let pts = interpolate_drag_points([0, 0], [100, 50], 4);
    assert_eq!(pts, vec![[25, 13], [50, 25], [75, 38], [100, 50]]);
    assert_eq!(
        interpolate_drag_points([10, 20], [30, 40], 0),
        vec![[30, 40]]
    );

    assert_eq!(ascii_to_keysym('a').unwrap(), (b'a' as u32, false));
    assert_eq!(ascii_to_keysym('A').unwrap(), (b'A' as u32, true));
    assert_eq!(ascii_to_keysym('!').unwrap(), (b'!' as u32, true));
    assert!(ascii_to_keysym('\n').is_err());

    assert_eq!(named_key_keysym("Return").unwrap(), KEYSYM_RETURN);
    assert_eq!(named_key_keysym("esc").unwrap(), KEYSYM_ESCAPE);
    assert_eq!(named_key_keysym("Tab").unwrap(), KEYSYM_TAB);
    assert_eq!(named_key_keysym("z").unwrap(), b'z' as u32);
    assert!(named_key_keysym("unknown_key").is_err());
}

#[test]
fn a11y_tree_parsing_widget_lookup_and_text_collection_work_deterministically() {
    use crate::a11y::{
        A11yNode, collect_accessible_text, find_widget_by_name, parse_a11y_tree_json,
    };
    let raw = r#"[
        {"name":"Edit Sheet","role":"dialog","bounds":[100,100,400,300]},
        {"name":"Portrait","role":"radio button","bounds":[120,180,80,24]},
        {"name":"Landscape","role":"radio button","bounds":[210,180,90,24]},
        {"name":"","role":"filler","bounds":null}
    ]"#;
    let nodes = parse_a11y_tree_json(raw).expect("parse a11y JSON");
    assert_eq!(nodes.len(), 4);
    let exact = find_widget_by_name(&nodes, "portrait").expect("exact match");
    assert_eq!(exact.center(), Some([160, 192]));
    let sub = find_widget_by_name(&nodes, "land").expect("substring match");
    assert_eq!(sub.name, "Landscape");
    assert!(find_widget_by_name(&nodes, "   ").is_none());
    let empty_bounds = A11yNode {
        name: "Hidden".into(),
        role: "panel".into(),
        bounds: Some([0, 0, 0, 10]),
    };
    assert_eq!(empty_bounds.center(), None);
    assert_eq!(
        collect_accessible_text(&nodes),
        "Edit Sheet\nPortrait\nLandscape"
    );
    assert!(parse_a11y_tree_json("not json").is_err());
}

#[test]
fn bdd_run_report_writes_and_roundtrips_json_summary() {
    use crate::report::{BddRunReport, BddRunReportInput, write_bdd_run_report};
    let tmp = tempfile::tempdir().unwrap();
    let mut ledger = InputProvenanceLedger::new(true);
    ledger
        .record("x11_click(10,20)", InputChannelProvenance::NativeOsX11XTest)
        .unwrap();
    let report = BddRunReport::new(BddRunReportInput {
        area: BddArea::Drawing,
        feature_path: Path::new("features/drawing/sheets/sheets.feature"),
        scenario_filter: Some("Add a new sheet"),
        passed_steps: 6,
        failed_steps: 0,
        skipped_steps: 0,
        parsing_errors: 0,
        binary_path: Path::new("/usr/bin/oblikovati"),
        provenance_entries: ledger.entries().to_vec(),
    });
    assert!(report.passed());
    let out_path = write_bdd_run_report(tmp.path(), &report).expect("write report");
    let decoded: BddRunReport =
        serde_json::from_str(&std::fs::read_to_string(&out_path).unwrap()).unwrap();
    assert_eq!(decoded, report);
}

#[test]
fn step_binding_diagnostic_verifies_real_compiled_cucumber_bindings() {
    use crate::areas::write_step_binding_diagnostic;
    let tmp = tempfile::tempdir().unwrap();
    let feature_path = tmp.path().join("sample.feature");
    std::fs::write(
        &feature_path,
        concat!(
            "Feature: Step binding diagnostic\n",
            "  Scenario: Mixed bound and unbound steps\n",
            "    Given no physical-property update has been requested for the body since this document instance was opened\n",
            "    When the user chooses Properties\n",
            "    Then an intentionally nonexistent step should be reported as unbound\n",
        ),
    )
    .unwrap();
    let report_dir = tmp.path().join("reports");
    let diag = write_step_binding_diagnostic(
        BddArea::Application,
        tmp.path(),
        &feature_path,
        Some(&report_dir),
    )
    .expect("evaluate step bindings");
    assert_eq!(diag.scenario_count, 1);
    assert_eq!(diag.step_count, 3);
    assert_eq!(diag.bound_steps, 2);
    assert_eq!(diag.unbound_steps, 1);
    assert_eq!(diag.ambiguous_steps, 0);
    assert!(
        diag.sample_unbound_steps
            .iter()
            .any(|s| s.contains("intentionally nonexistent step"))
    );
    let json_text = std::fs::read_to_string(report_dir.join("step-bindings.json")).unwrap();
    let decoded: serde_json::Value = serde_json::from_str(&json_text).unwrap();
    assert_eq!(decoded["bound_steps"], 2);
    assert_eq!(decoded["unbound_steps"], 1);
}

#[test]
fn bdd_run_report_aggregates_targets_and_writes_source_revision_and_cucumber_json() {
    use crate::report::{
        BddRunReport, BddRunReportInput, BddScenarioOutcome, read_pinned_snapshot_commit,
        write_bdd_run_report, write_cucumber_json, write_source_revision,
    };
    let tmp = tempfile::tempdir().unwrap();
    let mut first_ledger = InputProvenanceLedger::new(true);
    first_ledger
        .record("x11_click(10,20)", InputChannelProvenance::NativeOsX11XTest)
        .unwrap();
    let mut second_ledger = InputProvenanceLedger::new(true);
    second_ledger
        .record(
            "x11_scroll(10,20,1)",
            InputChannelProvenance::NativeOsX11XTest,
        )
        .unwrap();
    let mut aggregate = BddRunReport::new(BddRunReportInput {
        area: BddArea::Drawing,
        feature_path: Path::new("features/drawing"),
        scenario_filter: None,
        passed_steps: 0,
        failed_steps: 0,
        skipped_steps: 0,
        parsing_errors: 0,
        binary_path: Path::new("/usr/bin/oblikovati"),
        provenance_entries: Vec::new(),
    });
    let r1 = BddRunReport::new(BddRunReportInput {
        area: BddArea::Drawing,
        feature_path: Path::new("features/drawing/sheets/sheets.feature"),
        scenario_filter: Some("Add a new sheet"),
        passed_steps: 4,
        failed_steps: 0,
        skipped_steps: 0,
        parsing_errors: 0,
        binary_path: Path::new("/usr/bin/oblikovati"),
        provenance_entries: first_ledger.entries().to_vec(),
    });
    let r2 = BddRunReport::new(BddRunReportInput {
        area: BddArea::Drawing,
        feature_path: Path::new("features/drawing/views/views.feature"),
        scenario_filter: Some("Place base view"),
        passed_steps: 5,
        failed_steps: 0,
        skipped_steps: 0,
        parsing_errors: 0,
        binary_path: Path::new("/usr/bin/oblikovati"),
        provenance_entries: second_ledger.entries().to_vec(),
    });
    aggregate.merge_target(&r1);
    aggregate.merge_target(&r2);
    assert_eq!(aggregate.passed_steps, 9);
    assert_eq!(aggregate.provenance_entries.len(), 2);
    assert!(aggregate.passed());

    let summary_path = write_bdd_run_report(tmp.path(), &aggregate).unwrap();
    assert!(summary_path.is_file());

    let commit = read_pinned_snapshot_commit();
    assert_eq!(commit.len(), 40);
    let rev_path = write_source_revision(
        tmp.path(),
        BddArea::Drawing,
        Path::new("/scenario"),
        &commit,
    )
    .unwrap();
    let rev_json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(rev_path).unwrap()).unwrap();
    assert_eq!(rev_json["area"], "drawing");
    assert_eq!(rev_json["snapshot_commit"], commit);
    assert_eq!(rev_json["source_changed"], false);

    let outcomes = vec![
        BddScenarioOutcome {
            feature_path: "features/drawing/sheets/sheets.feature".into(),
            scenario_name: "Add a new sheet".into(),
            passed_steps: 4,
            failed_steps: 0,
            skipped_steps: 0,
            parsing_errors: 0,
        },
        BddScenarioOutcome {
            feature_path: "features/drawing/views/views.feature".into(),
            scenario_name: "Place base view".into(),
            passed_steps: 5,
            failed_steps: 0,
            skipped_steps: 0,
            parsing_errors: 0,
        },
    ];
    let cuc_path = write_cucumber_json(tmp.path(), BddArea::Drawing, &outcomes).unwrap();
    let cuc_json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(cuc_path).unwrap()).unwrap();
    assert_eq!(cuc_json.as_array().unwrap().len(), 2);
    assert_eq!(cuc_json[0]["elements"][0]["name"], "Add a new sheet");
    assert_eq!(
        cuc_json[0]["elements"][0]["steps"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert_eq!(
        cuc_json[1]["elements"][0]["steps"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
}

#[test]
fn bdd_world_widget_helpers_fail_closed_without_process_and_validate_bounds() {
    use crate::{a11y::A11yNode, world::BddWorld, world_widgets::widget_center};
    let mut world = BddWorld::new();
    assert!(world.query_widgets().is_err());
    assert!(world.find_widget("OK").is_err());
    assert!(world.click_widget("OK").is_err());
    assert!(world.double_click_widget("OK").is_err());
    assert!(world.right_click_widget("OK").is_err());
    assert!(world.scroll_at(100, 100, 0).is_err());

    let ok = A11yNode {
        name: "OK".into(),
        role: "push button".into(),
        bounds: Some([10, 20, 40, 20]),
    };
    assert_eq!(widget_center(&ok, "OK").unwrap(), [30, 30]);
    let missing = A11yNode {
        name: "Hidden".into(),
        role: "panel".into(),
        bounds: None,
    };
    assert!(widget_center(&missing, "Hidden").is_err());
}

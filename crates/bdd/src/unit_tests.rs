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
fn bdd_area_taxonomy_covers_all_six_areas_including_solid_model() {
    assert_eq!(BddArea::ALL.len(), 6);
    for area in BddArea::ALL {
        assert_eq!(BddArea::parse(area.as_str()).unwrap(), area);
        if area == BddArea::Drawing {
            assert!(
                area.ported_scenarios().is_empty(),
                "drawing runs all pinned scenarios without a partial allowlist"
            );
        } else {
            assert!(
                !area.ported_scenarios().is_empty(),
                "area {} must have ported pinned scenarios",
                area.as_str()
            );
        }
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
fn pinned_snapshot_restores_and_covers_all_six_areas() {
    let checkout = resolve_root_with(None, true).expect("restore pinned snapshot");
    for area in BddArea::ALL {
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
        enabled: true,
    };
    assert_eq!(empty_bounds.center(), None);
    assert_eq!(
        collect_accessible_text(&nodes),
        "Edit Sheet\nPortrait\nLandscape"
    );
    assert!(parse_a11y_tree_json("not json").is_err());
    let platform_roles = parse_a11y_tree_json(
        r#"[
            {"name":"OK","role":"push button","bounds":[10,200,60,24]},
            {"name":"Cancel","role":"ControlType.Button","bounds":[80,200,60,24]},
            {"name":"Apply","role":"AXButton","bounds":[150,200,60,24]},
            {"name":"Place Views","role":"ControlType.TabItem","bounds":[10,40,90,24]},
            {"name":"Edit Sheet","role":"AXMenuItem","bounds":[40,120,90,22]},
            {"name":"Sheet:1","role":"AXOutlineRow","bounds":[10,160,120,22]},
            {"name":"Crop","role":"AXDialog","bounds":[200,200,240,140]},
            {"name":"Ready","role":"AXApplicationStatus","bounds":[0,776,1280,24]}
        ]"#,
    )
    .expect("parse platform roles");
    let normalized: Vec<&str> = platform_roles.iter().map(|n| n.role.as_str()).collect();
    assert_eq!(
        normalized,
        [
            "button",
            "button",
            "button",
            "tab",
            "list item",
            "tree item",
            "dialog",
            "status bar"
        ]
    );
    let win_nodes = parse_a11y_tree_json(
        r#"[{"name":"Oblikovati","role":"AXWindow","bounds":[120,120,1440,900]}]"#,
    )
    .expect("parse window role");
    let info = crate::world_widgets::window_info_from_a11y_nodes(42, &win_nodes).expect("window");
    assert_eq!(info.bounds, [120, 120, 1440, 900]);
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
fn source_revision_captures_real_git_state_and_matches_evidence_schema() {
    use crate::report::{CheckoutRevisionState, inspect_checkout_revision, write_source_revision};
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let run_git = |args: &[&str]| {
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(args)
            .status()
            .expect("spawn git");
        assert!(status.success(), "git {args:?} failed");
    };
    run_git(&["init", "-q"]);
    run_git(&["config", "user.email", "test@example.com"]);
    run_git(&["config", "user.name", "Test User"]);
    std::fs::write(repo.join("sample.feature"), "Feature: Sample\n").unwrap();
    run_git(&["add", "sample.feature"]);
    run_git(&["commit", "-q", "-m", "initial"]);

    let before = inspect_checkout_revision(&repo);
    assert_eq!(before.root, repo);
    assert_eq!(before.commit.as_deref().map(str::len), Some(40));
    assert_eq!(before.dirty, Some(false));

    let clean_path = write_source_revision(tmp.path(), &before, &before, false).unwrap();
    let clean_json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(clean_path).unwrap()).unwrap();
    assert_eq!(clean_json["source_changed"], false);
    assert_eq!(
        clean_json["before"]["commit"],
        before.commit.as_deref().unwrap()
    );
    assert_eq!(clean_json["before"]["dirty"], false);
    assert_eq!(
        clean_json["after"]["commit"],
        before.commit.as_deref().unwrap()
    );
    assert_eq!(clean_json["after"]["dirty"], false);
    assert_eq!(
        clean_json["before"]["root"],
        repo.to_string_lossy().as_ref()
    );
    assert_eq!(clean_json["after"]["root"], clean_json["before"]["root"]);

    std::fs::write(repo.join("untracked.txt"), "dirty").unwrap();
    let after = inspect_checkout_revision(&repo);
    assert_eq!(after.dirty, Some(true));
    assert_ne!(before, after);
    let dirty_path = write_source_revision(tmp.path(), &before, &after, true).unwrap();
    let dirty_json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dirty_path).unwrap()).unwrap();
    assert_eq!(dirty_json["source_changed"], true);
    assert_eq!(dirty_json["after"]["dirty"], true);

    let unversioned = inspect_checkout_revision(tmp.path());
    assert_eq!(
        unversioned,
        CheckoutRevisionState {
            root: tmp.path().to_path_buf(),
            commit: None,
            dirty: None,
        }
    );
}

#[test]
fn cucumber_tee_writers_emit_real_cucumber_json_and_junit_xml() {
    use std::sync::{Arc, Mutex};
    let tmp = tempfile::tempdir().unwrap();
    let feature_path = tmp.path().join("real_report.feature");
    std::fs::write(
        &feature_path,
        concat!(
            "Feature: Real Cucumber JSON output\n",
            "  Background:\n",
            "    Given no physical-property update has been requested for the body since this document instance was opened\n",
            "\n",
            "  Scenario: Emit real steps and hooks\n",
            "    When the user chooses Properties\n",
        ),
    )
    .unwrap();
    let report_dir = tmp.path().join("reports");
    let provenance_err = Arc::new(Mutex::new(None));
    let recorded_provenance = Arc::new(Mutex::new(Vec::new()));
    let targets = vec![(feature_path.clone(), "Emit real steps and hooks".to_owned())];
    let stats = crate::run_cucumber_targets(
        &feature_path,
        &targets,
        Some(&report_dir),
        &provenance_err,
        &recorded_provenance,
    )
    .expect("run cucumber with tee writers");
    assert!(!stats.execution_has_failed);
    assert_eq!(stats.passed_steps, 2);

    let cuc_raw = std::fs::read_to_string(report_dir.join("cucumber.json")).unwrap();
    let cuc_json: serde_json::Value = serde_json::from_str(&cuc_raw).unwrap();
    let features = cuc_json.as_array().expect("cucumber.json array");
    assert_eq!(features.len(), 1);
    assert!(
        features[0]["uri"]
            .as_str()
            .unwrap()
            .ends_with("real_report.feature")
    );
    let elements = features[0]["elements"].as_array().unwrap();
    assert_eq!(elements.len(), 2);
    assert_eq!(elements[0]["type"], "background");
    assert_eq!(elements[0]["steps"][0]["keyword"], "Given ");
    assert_eq!(elements[0]["steps"][0]["line"], 3);
    assert_eq!(elements[0]["steps"][0]["result"]["status"], "passed");
    assert_eq!(elements[1]["type"], "scenario");
    assert_eq!(elements[1]["name"], "Emit real steps and hooks");
    assert_eq!(elements[1]["line"], 5);
    assert_eq!(elements[1]["steps"][0]["keyword"], "When ");
    assert_eq!(
        elements[1]["steps"][0]["name"],
        "the user chooses Properties"
    );
    assert_eq!(elements[1]["steps"][0]["line"], 6);
    assert_eq!(elements[1]["steps"][0]["result"]["status"], "passed");
    let after_hooks = elements[1]["after"].as_array().expect("after hooks");
    assert!(!after_hooks.is_empty());
    assert_eq!(after_hooks[0]["result"]["status"], "passed");

    let junit_raw = std::fs::read_to_string(report_dir.join("junit.xml")).unwrap();
    assert!(junit_raw.contains("Emit real steps and hooks"));
}

#[test]
fn cross_platform_input_scripts_and_a11y_probes_cover_win32_and_macos() {
    use crate::{
        a11y::probe_scripts_present,
        input_actions::{KEYSYM_CONTROL_L, KEYSYM_RETURN},
        input_platform::PointerAction,
        input_platform_scripts::{
            macos_scripts::{
                macos_drag_script, macos_key_combo_script, macos_keycode, macos_pointer_script,
                macos_scroll_script,
            },
            win32_scripts::{
                win32_drag_script, win32_key_combo_script, win32_pointer_script,
                win32_scroll_script, win32_vk_code,
            },
        },
    };
    assert!(InputChannelProvenance::NativeOsWin32.is_native_os());
    assert!(InputChannelProvenance::NativeOsMacOsQuartz.is_native_os());
    assert_eq!(probe_scripts_present(), (true, true, true));

    assert!(win32_pointer_script(PointerAction::Click, [10, 20]).contains("SetCursorPos(10,20)"));
    assert!(win32_pointer_script(PointerAction::DoubleClick, [10, 20]).contains("Start-Sleep"));
    assert!(win32_pointer_script(PointerAction::RightClick, [10, 20]).contains("mouse_event(8"));
    assert!(win32_scroll_script([10, 20], 2).contains("240"));
    assert!(win32_drag_script([0, 0], [10, 10], 2).contains("SetCursorPos(10,10)"));
    assert_eq!(win32_vk_code(KEYSYM_RETURN).unwrap(), 0x0D);
    assert!(
        win32_key_combo_script(&[KEYSYM_CONTROL_L], b'z' as u32)
            .unwrap()
            .contains("keybd_event(90")
    );

    assert!(macos_pointer_script(PointerAction::Click, [10, 20]).contains("kCGEventLeftMouseDown"));
    assert!(macos_pointer_script(PointerAction::DoubleClick, [10, 20]).contains("i<=2"));
    assert!(
        macos_pointer_script(PointerAction::RightClick, [10, 20])
            .contains("kCGEventRightMouseDown")
    );
    assert!(macos_scroll_script([10, 20], -3).contains("CGEventCreateScrollWheelEvent"));
    assert!(macos_drag_script([0, 0], [10, 10], 2).contains("kCGEventLeftMouseDragged"));
    assert_eq!(macos_keycode(KEYSYM_RETURN).unwrap(), 36);
    assert!(
        macos_key_combo_script(&[KEYSYM_CONTROL_L], b'z' as u32)
            .unwrap()
            .contains("CGEventCreateKeyboardEvent(null,6,true)")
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
        enabled: true,
    };
    assert_eq!(widget_center(&ok, "OK").unwrap(), [30, 30]);
    let missing = A11yNode {
        name: "Hidden".into(),
        role: "panel".into(),
        bounds: None,
        enabled: true,
    };
    assert!(widget_center(&missing, "Hidden").is_err());
}

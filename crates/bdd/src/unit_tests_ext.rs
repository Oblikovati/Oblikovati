// SPDX-License-Identifier: GPL-2.0-only
//! Extended Tier-1 unit tests for `oblikovati-bdd` Cucumber tee writers, OS scripts, and widgets.

use crate::{input::InputChannelProvenance, world::BddWorld};

#[cucumber::when("the tee-writer probe step runs")]
fn when_tee_writer_probe_step_runs(world: &mut BddWorld) {
    world.shell.body_properties_requested = true;
    world.shell.body_properties_open = true;
    assert!(world.shell.body_properties_requested);
    assert!(world.shell.body_properties_open);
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
            "    When the tee-writer probe step runs\n",
        ),
    )
    .unwrap();
    let report_dir = tmp.path().join("reports");
    let provenance_err = Arc::new(Mutex::new(None));
    let recorded_provenance = Arc::new(Mutex::new(Vec::new()));
    let choice = crate::cucumber_runner::ScenarioChoice {
        text: Some("emit real".to_owned()),
        ..Default::default()
    };
    let stats = crate::cucumber_runner::run_cucumber_scenarios(
        &feature_path,
        &choice,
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
        "the tee-writer probe step runs"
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
        checked: false,
        focused: false,
        value: String::new(),
        modal: false,
    };
    assert_eq!(widget_center(&ok, "OK").unwrap(), [30, 30]);
    let missing = A11yNode {
        name: "Hidden".into(),
        role: "panel".into(),
        bounds: None,
        enabled: true,
        checked: false,
        focused: false,
        value: String::new(),
        modal: false,
    };
    assert!(widget_center(&missing, "Hidden").is_err());
}

/// Regression for PR #4372 review: `when_start_tool` has no panicking stub for a tool. It also
/// binds the tools that the application does not have, because it looks for the live command and
/// tells that the command is missing (#4405).
#[test]
fn surfacing_start_tool_binds_present_and_missing_curve_commands() {
    use crate::step_bindings::evaluate_step_bindings;
    let tmp = tempfile::tempdir().unwrap();
    let ok_tools = ["New CV Curve", "New Edit Point Curve"];
    let missing_tools = ["New Sketch Curve", "Check Model", "Horizon", "Markup"];
    let ok = evaluate_step_bindings(&[write_start_feature(tmp.path(), "ok.feature", &ok_tools)])
        .unwrap();
    let missing = write_start_feature(tmp.path(), "missing.feature", &missing_tools);
    let missing = evaluate_step_bindings(&[missing]).unwrap();
    assert_eq!(
        (ok.step_count, ok.bound_steps, ok.ambiguous_steps),
        (2, 2, 0)
    );
    assert_eq!(
        (
            missing.step_count,
            missing.bound_steps,
            missing.ambiguous_steps
        ),
        (4, 4, 0)
    );
}

fn write_start_feature(dir: &std::path::Path, name: &str, tools: &[&str]) -> std::path::PathBuf {
    let path = dir.join(name);
    let steps: String = tools
        .iter()
        .map(|t| format!("    When I start {t}\n"))
        .collect();
    std::fs::write(&path, format!("Feature: start\n  Scenario: start\n{steps}")).unwrap();
    path
}

#[test]
fn select_command_id_requires_exact_match_and_rejects_fuzzy_single_hits() {
    use crate::steps::advanced_surfacing::shared::select_command_id;
    let hits = vec![
        cmd_info("Surface.CvCurve", "CV Curve", "CVCURVE"),
        cmd_info("Surface.BoundaryPatch", "Boundary Patch", "BOUNDARYPATCH"),
    ];
    assert_eq!(
        select_command_id("CV Curve", &hits).unwrap(),
        "Surface.CvCurve"
    );
    assert_eq!(
        select_command_id("BOUNDARYPATCH", &hits).unwrap(),
        "Surface.BoundaryPatch"
    );
    assert!(select_command_id("Unknown Multi Word", &hits).is_err());
    assert!(select_command_id("Curve", &hits[..1]).is_err());
}

fn cmd_info(id: &str, display_name: &str, alias: &str) -> oblikovati_api::wire::CommandInfo {
    oblikovati_api::wire::CommandInfo {
        id: id.into(),
        display_name: display_name.into(),
        alias: alias.into(),
        ..oblikovati_api::wire::CommandInfo::default()
    }
}

/// Shared dialog steps pick the drawing or assembly behavior from the live active
/// document; without a running host they must fail closed, never guess (#4302).
#[test]
#[should_panic(expected = "wire client to read the active document type")]
fn active_document_type_fails_closed_without_a_live_host() {
    let world = crate::world::BddWorld::new();
    let _ = crate::steps::shell::active_document_type(&world);
}

/// An assembly notice step with no notice open names the titles it expected.
#[test]
#[should_panic(expected = "expected an open assembly notice")]
fn assembly_notice_acknowledgement_fails_closed_when_no_notice_is_open() {
    let mut world = crate::world::BddWorld::new();
    crate::steps::assembly::shared_dialog::acknowledge_assembly_notice(&mut world);
}

#[test]
fn named_key_keysym_maps_super_cmd_command_and_meta_to_super_l() {
    use crate::input_actions::{KEYSYM_SUPER_L, named_key_keysym};
    for name in ["Super", "super", "Cmd", "command", "META"] {
        assert_eq!(
            named_key_keysym(name).unwrap(),
            KEYSYM_SUPER_L,
            "expected {name:?} to map to KEYSYM_SUPER_L"
        );
    }
}

fn loopback_tcp_io() -> crate::driver_transport::TransportIo {
    use std::io::BufReader;
    use std::net::{TcpListener, TcpStream};
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let writer = TcpStream::connect(listener.local_addr().unwrap()).expect("connect loopback");
    let (peer, _) = listener.accept().expect("accept loopback");
    crate::driver_transport::TransportIo::Tcp {
        writer,
        reader: BufReader::new(peer),
    }
}

fn spawn_stdin_blocking_process() -> (crate::driver::AppProcess, std::process::ChildStdin) {
    use crate::driver::{AppProcess, LaunchMode};
    use std::process::{Command, Stdio};
    // Windows adds only `.exe` to a name, and `more` is a `.com` file.
    let prog = if cfg!(windows) { "more.com" } else { "cat" };
    let mut child = Command::new(prog)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let stdin = child.stdin.take().unwrap();
    let proc = AppProcess::from_io(
        LaunchMode::LiveWindowTcp,
        child,
        loopback_tcp_io(),
        None,
        None,
    );
    (proc, stdin)
}

#[test]
fn app_process_has_exited_and_wait_for_exit_track_child_lifecycle() {
    use std::time::Duration;

    let (mut proc, stdin) = spawn_stdin_blocking_process();
    assert!(!proc.has_exited().unwrap());
    assert!(proc.wait_for_exit(Duration::ZERO).unwrap().is_none());
    drop(stdin);
    let status = proc.wait_for_exit(Duration::from_secs(2)).unwrap();
    assert!(status.is_some_and(|s| s.success()));
    assert!(proc.has_exited().unwrap());
}

#[test]
fn wait_for_gives_the_first_value_and_reads_one_time_after_the_limit() {
    use std::time::Duration;
    let mut reads = 0;
    let found = crate::wait::wait_for(Duration::from_secs(5), || {
        reads += 1;
        (reads == 3).then_some(reads)
    });
    assert_eq!(found, Some(3));
    let mut late_reads = 0;
    let missing = crate::wait::wait_for(Duration::ZERO, || {
        late_reads += 1;
        None::<()>
    });
    assert_eq!((missing, late_reads), (None, 1));
}

#[test]
fn a_feature_filter_accepts_the_folder_and_the_path() {
    let feature = "crop-view/crop-view.feature";
    for filter in [
        "",
        "crop-view",
        "crop-view/",
        "crop-view/crop-view",
        feature,
    ] {
        assert!(crate::areas::selects(filter, feature), "{filter:?}");
    }
    for filter in ["crop", "view", "slice-view"] {
        assert!(!crate::areas::selects(filter, feature), "{filter:?}");
    }
}

#[test]
fn an_unknown_feature_does_not_start_the_complete_area() {
    let tmp = tempfile::tempdir().unwrap();
    let area = crate::BddArea::Sketch;
    std::fs::create_dir_all(tmp.path().join("features/sketch/line")).unwrap();
    let check = |filter: &str| {
        let found = crate::resolve_feature_path(tmp.path(), area, Some(filter));
        crate::require_known_feature(tmp.path(), area, Some(filter), &found)
    };
    assert!(check("line").is_ok());
    assert!(check("").is_ok());
    assert!(check("lien").unwrap_err().contains("lien"));
}

#[test]
fn frozen_time_does_not_use_up_the_patience() {
    let second = std::time::Duration::from_secs(1);
    let mut patience = crate::wait::Patience::new(second);
    patience.spend(60 * second);
    assert!(!patience.is_over());
    patience.spend(60 * second);
    assert!(patience.is_over());
}

#[test]
fn wait_until_or_last_returns_matching_value_or_last_observation() {
    use std::time::Duration;
    let mut reads = 0;
    let matched = crate::wait::wait_until_or_last(
        Duration::from_secs(5),
        || {
            reads += 1;
            reads
        },
        |&value| value == 2,
    );
    assert_eq!(matched, 2);
    let mut late_reads = 0;
    let last = crate::wait::wait_until_or_last(
        Duration::ZERO,
        || {
            late_reads += 1;
            late_reads
        },
        |&value| value == 99,
    );
    assert_eq!((last, late_reads), (1, 1));
}

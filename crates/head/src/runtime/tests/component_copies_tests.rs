// SPDX-License-Identifier: GPL-2.0-only
//! The user copies and mirrors components with the window and with clicks (#4433).

use super::{
    assembly_panel_picks_tests::{FIRST, Runtime, placed, position},
    author_extruded_part, call_wire, kept_path,
    part_panel_picks_tests::{click_at, frame, pixel_at},
};
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_gui::{GuiCopyAction, GuiCopyDraft, GuiCopyStatus, GuiCopyWindow, GuiShellAction};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::path::Path;

/// A place on the front face of the second box.
const SECOND: [f64; 2] = [3.5, 0.5];

/// Two saved boxes of 2 by 1 by 0.5 cm, at x = 0 and at x = 2.5, in a saved assembly.
pub(super) fn over_two_files() -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let mut parts = Vec::new();
    for name in ["Box", "Lid"] {
        author_extruded_part(&mut rt, name, "5 mm");
        parts.push(rt.workspace().active_document_id().unwrap().raw());
        save(&mut rt, &format!("/work/{name}.opd"));
    }
    let args = json!({"type": "assembly", "name": "Pair"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, args);
    for (part, name, x) in [(parts[0], "Box:1", 0.0), (parts[1], "Lid:1", 2.5)] {
        let cells = [
            1., 0., 0., x, 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ];
        let args = json!({"document": part, "name": name, "transform": cells});
        call_wire(&mut rt, METHOD_ASSEMBLY_PLACE, args);
    }
    save(&mut rt, "/work/Pair.oad");
    frame(&mut rt);
    let view = json!({
        "eye": [1, 0.5, 20], "target": [1, 0.5, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, view);
    frame(&mut rt);
    rt
}

pub(super) fn save(rt: &mut Runtime, path: &str) {
    let document = rt.workspace().active_document_id().unwrap().raw();
    let args = json!({"document": document, "newFullDocumentName": path});
    call_wire(rt, METHOD_DOCUMENTS_SAVE_AS, args);
}

fn shown(rt: &mut Runtime) -> GuiCopyWindow {
    let window = rt.build_frame_commands().copy_window;
    window.unwrap_or_else(|| panic!("no window: {}", rt.status_message()))
}

fn ask(rt: &mut Runtime, action: GuiCopyAction) {
    rt.handle_shell_action(&GuiShellAction::CopyComponents(action));
    frame(rt);
}

fn change(rt: &mut Runtime, edit: impl FnOnce(&mut GuiCopyDraft)) {
    let mut draft = shown(rt).draft;
    edit(&mut draft);
    ask(rt, GuiCopyAction::Change(Box::new(draft)));
}

fn start(rt: &mut Runtime, command: &str, components: &[[f64; 2]]) {
    rt.start_command(command).unwrap();
    frame(rt);
    for at in components {
        pick(rt, *at);
    }
}

/// A click beside the window; here the window hides the middle of the small view.
fn pick(rt: &mut Runtime, at: [f64; 2]) {
    let pixel = pixel_at(rt, at);
    assert!(rt.takes_copy_items());
    rt.pick_copy_item(pixel);
    frame(rt);
}

fn names(rt: &mut Runtime) -> Vec<Value> {
    placed(rt).iter().map(|row| row["name"].clone()).collect()
}

fn has_file(rt: &mut Runtime, path: &str) -> bool {
    rt.workspace_mut().has_file(Path::new(path)).unwrap()
}

#[test]
fn a_click_makes_the_file_and_places_the_copy() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_two_files();
    start(&mut rt, "Assembly.Copy", &[]);
    assert!(!shown(&mut rt).can_continue);
    pick(&mut rt, FIRST);
    change(&mut rt, |draft| {
        (draft.names_files, draft.grounded) = (true, true)
    });
    let files = shown(&mut rt).files;
    assert_eq!(
        (files[0].output.as_str(), files[0].status.as_str()),
        ("Pair", "")
    );
    assert_eq!(
        (files[1].output.as_str(), files[1].status.as_str()),
        ("Box_CPY", "New File")
    );
    ask(&mut rt, GuiCopyAction::Accept);
    assert_eq!(rt.status_message(), "Place components");
    assert!(rt.build_frame_commands().copy_window.is_none());
    assert!(
        !has_file(&mut rt, "/work/Box_CPY.opd"),
        "nothing before the click"
    );
    click_at(&mut rt, [1.0, 3.0]);
    assert_eq!(rt.status_message(), "Ready");
    assert!(has_file(&mut rt, "/work/Box_CPY.opd"));
    let rows = placed(&mut rt);
    assert_eq!(
        (&rows[2]["name"], &rows[2]["grounded"]),
        (&json!("Box_CPY:1"), &json!(true))
    );
    let [x, y, _] = position(&rows[2]);
    assert!((x - 1.0).abs() < 0.1 && (y - 3.0).abs() < 0.1, "{x}, {y}");
    start(&mut rt, "Assembly.Copy", &[]);
    assert!(
        shown(&mut rt).draft.grounded,
        "the choice stays for the session"
    );
}

#[test]
fn escape_before_the_click_makes_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_two_files();
    start(&mut rt, "Assembly.Copy", &[FIRST]);
    change(&mut rt, |draft| draft.names_files = true);
    ask(&mut rt, GuiCopyAction::Accept);
    rt.escape_active_interaction();
    click_at(&mut rt, [1.0, 3.0]);
    assert_eq!(names(&mut rt), ["Box:1", "Lid:1"]);
    assert!(!has_file(&mut rt, "/work/Box_CPY.opd"));
}

#[test]
fn an_excluded_component_gets_no_copy_and_a_reused_one_gets_no_file() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_two_files();
    start(&mut rt, "Assembly.Copy", &[FIRST, SECOND]);
    ask(&mut rt, GuiCopyAction::SetStatus(1, GuiCopyStatus::Exclude));
    ask(&mut rt, GuiCopyAction::SetStatus(2, GuiCopyStatus::Reuse));
    change(&mut rt, |draft| draft.names_files = true);
    assert_eq!(shown(&mut rt).files.len(), 1, "only the assembly");
    ask(&mut rt, GuiCopyAction::Accept);
    click_at(&mut rt, [1.0, 3.0]);
    assert_eq!(names(&mut rt), ["Box:1", "Lid:1", "Lid:2"]);
}

#[test]
fn one_literal_rule_gives_two_different_names() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_two_files();
    start(&mut rt, "Assembly.Copy", &[FIRST, SECOND]);
    change(&mut rt, |draft| {
        draft.names_files = true;
        draft.file_rule = "SharedCopy".into();
    });
    let window = shown(&mut rt);
    let outputs: Vec<&str> = window.files.iter().map(|it| it.output.as_str()).collect();
    assert_eq!(outputs, ["Pair", "SharedCopy", "SharedCopy1"]);
    assert_eq!(window.files[2].display, "SharedCopy1");
    assert!(!window.can_increment);
    change(&mut rt, |draft| draft.file_rule.clear());
    assert!(!shown(&mut rt).can_continue);
}

#[test]
fn a_name_that_exists_needs_increment() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_two_files();
    start(&mut rt, "Assembly.Copy", &[FIRST]);
    change(&mut rt, |draft| {
        draft.names_files = true;
        draft.file_rule = "Lid".into();
    });
    let window = shown(&mut rt);
    assert!(window.can_increment && !window.can_continue);
    assert!(
        window.refusal.contains("Lid.opd: this name is in use"),
        "{}",
        window.refusal
    );
    change(&mut rt, |draft| draft.increment = true);
    let window = shown(&mut rt);
    assert_eq!(window.files[1].output, "Lid1");
    assert!(window.can_continue, "{}", window.refusal);
}

#[test]
fn a_mirror_makes_an_opposite_hand_file() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_two_files();
    start(&mut rt, "Assembly.Mirror", &[SECOND]);
    assert!(!shown(&mut rt).can_continue, "no plane");
    ask(&mut rt, GuiCopyAction::Plane("YZ Plane"));
    let window = shown(&mut rt);
    assert_eq!(window.plane, "YZ Plane");
    assert!(window.can_continue, "{}", window.refusal);
    assert_eq!(rt.selected_model_items(), ["origin/plane/yz"]);
    let browser = rt.build_frame_commands().browser.expect("a browser");
    assert_eq!(browser.selected_origin_rows, [0]);
    change(&mut rt, |draft| draft.names_files = true);
    ask(&mut rt, GuiCopyAction::Accept);
    assert_eq!(
        names(&mut rt),
        ["Box:1", "Lid:1", "Lid_MIR:1"],
        "{}",
        rt.status_message()
    );
    assert_eq!(position(&placed(&mut rt)[2]), [-2.5, 0.0, 0.0]);
    assert!(has_file(&mut rt, "/work/Lid_MIR.opd"));
}

#[test]
fn a_new_assembly_has_only_the_copies() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_two_files();
    start(&mut rt, "Assembly.Copy", &[SECOND]);
    change(&mut rt, |draft| {
        (draft.names_files, draft.new_assembly) = (true, true)
    });
    assert_eq!(shown(&mut rt).files[0].output, "Pair_CPY");
    ask(&mut rt, GuiCopyAction::Accept);
    click_at(&mut rt, [1.0, 3.0]);
    let front = rt.workspace().active_document().unwrap();
    assert_eq!(
        front.path(),
        Some(Path::new(&kept_path("/work/Pair_CPY.oad"))),
        "{}",
        rt.status_message()
    );
    assert_eq!(names(&mut rt), ["Lid_CPY:1"]);
}

#[test]
fn the_component_under_a_resting_pointer_has_a_green_outline() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_two_files();
    let green = |rt: &mut Runtime| {
        let lines = rt.build_frame_commands().gizmo_lines;
        lines
            .iter()
            .filter(|line| line.1 == [0.2, 0.85, 0.3, 1.0])
            .count()
    };
    for (at, edges) in [(FIRST, 12), ([1.0, 3.0], 0), (SECOND, 12)] {
        let position = pixel_at(&rt, at);
        let modifiers = ViewportModifiers::default();
        let motion = ViewportInput::Motion {
            position,
            modifiers,
        };
        rt.route_viewport_events(&[ViewportEvent::Input(motion)]);
        for _ in 0..2 {
            frame(&mut rt);
        }
        assert_eq!(green(&mut rt), edges, "{at:?}");
    }
}

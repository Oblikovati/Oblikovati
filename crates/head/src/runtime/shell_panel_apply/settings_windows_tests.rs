// SPDX-License-Identifier: GPL-2.0-only
//! General Preferences, the Information Window and the Error Log on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_box},
};
use oblikovati_api::{
    types::{SEVERITY_ERROR, SEVERITY_WARNING},
    wire::{BodyInfo, METHOD_MODEL_SELECT, METHOD_TRANSACTION_UNDO},
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn field(rt: &Runtime, label: &str) -> String {
    let spec = rt.shell.property_panel().active_spec().expect("a window");
    let mut controls = spec.sections.iter().flat_map(|it| &it.controls);
    let found = controls.find(|control| control.id() == label);
    match found {
        Some(Control::TextInput { value, .. }) => value.clone(),
        other => panic!("{label}: expected a text field, got {other:?}"),
    }
}

fn notes(rt: &Runtime) -> Vec<String> {
    let spec = rt.shell.property_panel().active_spec().expect("a window");
    let controls = spec.sections.iter().flat_map(|it| &it.controls);
    let text = controls.filter_map(|control| match control {
        Control::Note { text, .. } => Some(text.clone()),
        _ => None,
    });
    text.collect()
}

fn open(command: &str) -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command(command).unwrap();
    frame(&mut rt);
    rt
}

#[test]
fn a_smaller_undo_depth_removes_the_oldest_edits() {
    let _context = crate::test_context::acquire();
    let mut rt = open(general::COMMAND);
    change(&mut rt, general::UNDO_DEPTH, PanelValue::Text("1".into()));
    assert!(rt.commit_settings_window(false));
    assert!(!rt.settings_window_is_open());
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    let document = rt.workspace.active_document().unwrap();
    assert!(!document.can_undo(), "one edit only can be undone");
}

#[test]
fn a_depth_that_is_not_a_number_keeps_the_window_open() {
    let _context = crate::test_context::acquire();
    let mut rt = open(general::COMMAND);
    for wrong in ["many", "0"] {
        change(&mut rt, general::UNDO_DEPTH, PanelValue::Text(wrong.into()));
        assert!(rt.commit_settings_window(false));
        assert!(rt.settings_window_is_open());
        assert!(rt.status_message.contains(wrong), "{}", rt.status_message);
        assert_eq!(field(&rt, general::UNDO_DEPTH), wrong);
    }
    assert_eq!(rt.workspace.preferences().options.undo_depth, 128);
}

#[test]
fn the_log_shows_only_the_severities_that_are_on() {
    let _context = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let text = |text: &str| vec![text.to_owned()];
    rt.log_file_messages("a.stl", SEVERITY_ERROR, &text("no file"))
        .unwrap();
    rt.log_file_messages("b.stl", SEVERITY_WARNING, &text("open"))
        .unwrap();
    rt.log_file_messages("c.stl", SEVERITY_WARNING, &[])
        .unwrap();
    rt.start_command(error_log::COMMAND).unwrap();
    frame(&mut rt);
    assert_eq!(
        notes(&rt),
        ["Error: a.stl: no file", "Warning: b.stl: open"]
    );
    change(&mut rt, error_log::KINDS[1], PanelValue::Toggle(false));
    assert_eq!(notes(&rt), ["Error: a.stl: no file"]);
    change(&mut rt, error_log::CLEAR, PanelValue::Toggle(true));
    assert_eq!(notes(&rt), ["No messages."]);
}

#[test]
fn different_values_of_two_surfaces_show_as_a_dash() {
    let values = ["1", "3"].map(|degree| {
        let [name, v, su, sv] = ["Patch", "3", "1", "1"].map(String::from);
        [name, degree.to_owned(), v, su, sv]
    });
    assert_eq!(information::common(&values, 1), information::MIXED);
    assert_eq!(information::common(&values, 2), "3");
}

#[test]
fn the_information_window_gives_the_picked_body_another_name() {
    let _context = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    assert!(rt.start_command(information::COMMAND).is_err(), "no pick");
    let body = rt.listed_bodies().unwrap().remove(0);
    let pick = json!({ "refs": [format!("body/{}", body.index)] });
    call_wire(&mut rt, METHOD_MODEL_SELECT, pick);
    rt.start_command(information::COMMAND).unwrap();
    frame(&mut rt);
    assert_eq!(field(&rt, "U Degree"), "1", "a plane");
    change(&mut rt, "Name", PanelValue::Text("Hood".into()));
    assert!(rt.commit_settings_window(true));
    assert_eq!(field(&rt, "Name"), "Hood");
}

fn body(faces: i64, solid: bool) -> BodyInfo {
    BodyInfo {
        faces,
        solid,
        ..BodyInfo::default()
    }
}

#[test]
fn each_selection_option_stops_the_picks_of_its_objects_only() {
    let _context = crate::test_context::acquire();
    let [curve, sheet, solid] = [body(0, false), body(1, false), body(6, true)];
    let face = "face:1a";
    let picks = |name: &str| {
        let mut options = selection::SelectionOptions::default();
        options.change(&Changes::from([(name.into(), PanelValue::Toggle(false))]));
        [
            options.takes_item(&curve, "edge:1b"),
            options.takes_item(&sheet, "edge:1b"),
            options.takes_item(&sheet, face),
            options.takes_item(&solid, face),
        ]
    };
    assert_eq!(picks(selection::CURVES), [false, true, true, true]);
    assert_eq!(picks(selection::SURFACES), [true, false, false, true]);
    assert_eq!(picks(selection::INTERIOR), [true, true, false, true]);
}

#[test]
fn a_box_picks_no_surface_after_the_option_is_off() {
    let _context = crate::test_context::acquire();
    let mut rt = open(selection::COMMAND);
    let solid = vec!["body/0".to_owned()];
    change(&mut rt, selection::SURFACES, PanelValue::Toggle(false));
    change(&mut rt, selection::CURVES, PanelValue::Toggle(false));
    assert!(rt.commit_settings_window(false));
    assert_eq!(rt.allowed_bodies(solid.clone()).unwrap(), solid);
    assert_eq!(rt.allowed_item(None).unwrap(), None);
    rt.start_command(selection::COMMAND).unwrap();
    let spec = rt.shell.property_panel().active_spec().unwrap();
    let off = spec.sections[0].controls.iter();
    let off = off.filter(|it| matches!(it, Control::Toggle { checked: false, .. }));
    assert_eq!(off.count(), 2, "the window keeps the options");
}

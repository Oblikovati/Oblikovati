// SPDX-License-Identifier: GPL-2.0-only
//! The Cross Section Editor on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_box},
};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// Look down on a box from (0, 0) to (2, 1) that is 0.5 cm high, with the open window.
fn running() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    rt
}

fn typed(rt: &mut Runtime, field: &str, text: &str) {
    change(rt, field, PanelValue::Expression(text.into()));
}

fn press(rt: &mut Runtime, button: &str) {
    change(rt, button, PanelValue::Toggle(true));
    frame(rt);
}

/// The places of the shown sections along `axis`, for the planes that are square to it.
fn places(rt: &Runtime, axis: usize) -> Vec<f64> {
    let shown = rt.frame.cross_sections.shown.iter();
    let flat = shown.filter(|it| {
        let first = it.path[0][axis];
        it.path.iter().all(|at| (at[axis] - first).abs() < 1e-6)
    });
    let mut places: Vec<f64> = flat
        .map(|it| (it.path[0][axis] * 1e6).round() / 1e6)
        .collect();
    places.sort_by(f64::total_cmp);
    places.dedup();
    places
}

fn feature_count(rt: &Runtime) -> usize {
    let part = rt.workspace.active_document().unwrap().as_part().unwrap();
    part.document().features().features().len()
}

#[test]
fn ok_shows_the_sections_and_undo_takes_them_away() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    typed(&mut rt, "X Step", "5 mm");
    frame(&mut rt);
    assert!(rt.frame.cross_sections.shown.is_empty(), "not before Apply");
    assert!(rt.commit_head_owned_contextual_panel(false));
    frame(&mut rt);
    assert_eq!(places(&rt, 0), [0.5, 1.0, 1.5]);
    assert!(!rt.build_frame_commands().gizmo_lines.is_empty());
    assert!(!rt.section_editor_is_open());
    call_wire(&mut rt, "transaction.undo", json!({}));
    frame(&mut rt);
    assert!(rt.frame.cross_sections.shown.is_empty());
}

#[test]
fn live_apply_shows_each_edit_and_clear_keeps_the_group() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    press(&mut rt, "Live Apply");
    typed(&mut rt, "X Step", "10 mm");
    frame(&mut rt);
    assert_eq!(places(&rt, 0), [1.0]);
    press(&mut rt, "Clear");
    assert!(rt.frame.cross_sections.shown.is_empty());
    assert_eq!(rt.saved_groups().unwrap()[0].axes[0].step, "10 mm");
}

#[test]
fn a_wrong_value_keeps_the_window_open_and_changes_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    typed(&mut rt, "X Step", "0 mm");
    assert!(rt.commit_head_owned_contextual_panel(false));
    assert!(rt.section_editor_is_open());
    assert!(rt.status_message.contains("step"), "{}", rt.status_message);
    assert!(rt.saved_groups().unwrap().is_empty());
}

#[test]
fn a_plane_of_the_browser_goes_into_the_group() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    change(&mut rt, "X Sections", PanelValue::Toggle(false));
    assert!(rt.offer_section_plane("sketch:1").is_none());
    let plane = json!({
        "kind": "plane-offset", "refs": ["origin/plane/xz"], "offset": "5 mm"
    });
    let name = call_wire(&mut rt, "workPlanes.create", plane)["ref"].clone();
    rt.offer_section_plane(name.as_str().unwrap())
        .unwrap()
        .unwrap();
    assert!(rt.commit_head_owned_contextual_panel(true));
    frame(&mut rt);
    let places = places(&rt, 1);
    assert!(
        places.len() == 1 && (places[0].abs() - 0.5).abs() < 1e-6,
        "{places:?}"
    );
}

#[test]
fn promote_makes_one_curve_for_each_section_as_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    typed(&mut rt, "X Step", "5 mm");
    let before = feature_count(&rt);
    press(&mut rt, "Promote");
    let sections = rt.frame.cross_sections.shown.len();
    assert!(sections > 0);
    assert_eq!(
        feature_count(&rt),
        before + sections,
        "{}",
        rt.status_message
    );
    assert_eq!(rt.status_message, format!("Promote: {sections} curves"));
    call_wire(&mut rt, "transaction.undo", json!({}));
    assert_eq!(feature_count(&rt), before);
}

#[test]
fn a_frame_without_a_change_does_not_cut_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    typed(&mut rt, "X Step", "10 mm");
    rt.commit_head_owned_contextual_panel(false);
    frame(&mut rt);
    rt.frame.cross_sections.shown.clear();
    frame(&mut rt);
    assert!(
        rt.frame.cross_sections.shown.is_empty(),
        "the last result stays"
    );
}

#[test]
fn the_user_adds_and_deletes_groups() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    press(&mut rt, "New Group");
    change(&mut rt, "Name", PanelValue::Text("Section Group 1".into()));
    assert!(rt.commit_head_owned_contextual_panel(true));
    assert!(rt.status_message.contains("Name"), "{}", rt.status_message);
    press(&mut rt, "Delete Group");
    assert!(rt.commit_head_owned_contextual_panel(true));
    assert_eq!(rt.saved_groups().unwrap().len(), 1);
    press(&mut rt, "Delete Group");
    rt.commit_head_owned_contextual_panel(false);
    assert!(rt.saved_groups().unwrap().is_empty());
}

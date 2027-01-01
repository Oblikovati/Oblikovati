// SPDX-License-Identifier: GPL-2.0-only
//! Toggles and Show on the live runtime, in one window and in two windows (#4405).
use super::{
    call_wire,
    part_panel_picks_tests::{change, click_at, frame, runtime_over_box},
};
use crate::runtime::{DesktopRuntime, object_looks::shown_kinds::ShownKind};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, GuiShellAction, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A box, and a line in front of it that is 0.5 cm from its side.
fn runtime_with_line() -> Runtime {
    let mut rt = runtime_over_box();
    let args = json!({"shape": "line", "points": [[0.0, -0.5, 0.0], [2.0, -0.5, 0.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    frame(&mut rt);
    rt
}

fn set_kinds(rt: &mut Runtime, command: &str, boxes: &[(&str, bool)]) {
    rt.start_command(command).unwrap();
    frame(rt);
    for (label, checked) in boxes {
        change(rt, label, PanelValue::Toggle(*checked));
    }
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(rt);
}

fn picked_at(rt: &mut Runtime, at: [f64; 2]) -> usize {
    rt.clear_model_items();
    click_at(rt, at);
    frame(rt);
    frame(rt);
    rt.selected_model_items().len()
}

#[test]
fn hidden_curves_are_not_drawn_and_not_picked_and_leave_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    assert_eq!(picked_at(&mut rt, [1.0, -0.5]), 1);
    set_kinds(&mut rt, "View.Show", &[("Curves", false)]);
    assert!(rt.selected_model_items().is_empty());
    assert!(
        rt.take_work_overlay()
            .expect("a new overlay")
            .lines
            .is_empty()
    );
    assert_eq!(picked_at(&mut rt, [1.0, -0.5]), 0);
    assert_eq!(picked_at(&mut rt, [1.0, 0.5]), 1, "the box stays");
}

#[test]
fn a_hidden_model_has_no_faces_and_takes_no_clicks() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    set_kinds(&mut rt, "View.Toggles", &[("Model", false)]);
    assert!(rt.current_scene().triangles.is_empty());
    assert_eq!(picked_at(&mut rt, [1.0, 0.5]), 0);
    set_kinds(&mut rt, "View.Toggles", &[("Model", true)]);
    assert!(!rt.current_scene().triangles.is_empty());
}

/// Fit must not leave room for a curve that the window does not show (#4405).
#[test]
fn fit_and_view_previous_obey_the_hidden_kinds() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    let args = json!({"shape": "line", "points": [[0.0, -0.5, 0.0], [90.0, -0.5, 0.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    frame(&mut rt);
    rt.show_all();
    let wide = rt.workspace().camera().frustum_bounds().0;
    set_kinds(&mut rt, "View.Toggles", &[("Curves", false)]);
    rt.show_all();
    let near = rt.workspace().camera().frustum_bounds().0;
    assert!(near < wide / 4.0, "{near} of {wide}");
    rt.start_command("View.Previous").unwrap();
    frame(&mut rt);
    assert!(rt.hides(ShownKind::Curves));
}

#[test]
fn only_the_front_window_changes_without_all_windows() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    let first = rt.front_window_id().unwrap();
    rt.run_action(&GuiShellAction::NewDocumentWindow).unwrap();
    let hidden = [("Grid", true), ("Model", false)];
    set_kinds(&mut rt, "View.Toggles", &hidden);
    assert!(
        rt.part_grid().is_some(),
        "the grid starts with its usual options"
    );
    assert!(rt.current_scene().triangles.is_empty());
    rt.run_action(&GuiShellAction::ActivateWindow(first))
        .unwrap();
    assert!(!rt.current_scene().triangles.is_empty());
    set_kinds(
        &mut rt,
        "View.Show",
        &[("Grid", false), ("All Windows", true)],
    );
    let windows = rt.workspace.document_windows();
    assert_eq!(windows.len(), 2);
    for window in windows {
        let hidden = rt.hidden_in(window.id());
        assert!(hidden.contains(&ShownKind::Grid), "{window:?}: {hidden:?}");
    }
}

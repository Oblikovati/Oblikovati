// SPDX-License-Identifier: GPL-2.0-only
//! Set Pivot and Center Pivot on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_box},
};
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const SET: &str = "Surface.SetPivot";
const CENTER: &str = "Surface.CenterPivot";

/// The box from (0, 0) to (2, 1) is selected, and `command` runs.
fn with_box(command: &str) -> Runtime {
    let mut rt = runtime_over_box();
    let first = json!({ "refs": ["body/0"], "mode": "replace" });
    call_wire(&mut rt, "model.select", first);
    rt.start_command(command).unwrap();
    frame(&mut rt);
    rt
}

fn type_x(rt: &mut Runtime, text: &str) {
    assert!(rt.edit_pivot_panel(form::AXES[0], &PanelValue::Expression(text.into())));
}

fn switch(rt: &mut Runtime, name: &str) {
    assert!(rt.edit_pivot_panel(name, &PanelValue::Toggle(false)));
}

#[test]
fn a_typed_line_moves_all_pivots_as_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_box(SET);
    assert_eq!(rt.submit_repl_line("10 20 0").error, "");
    assert_eq!(rt.workspace.object_pivots(0).unwrap(), [[1.0, 2.0, 0.0]; 3]);
    assert_eq!(rt.submit_repl_line("r 10 0 0").error, "");
    assert_eq!(rt.workspace.object_pivots(0).unwrap(), [[2.0, 2.0, 0.0]; 3]);
    assert!(rt.submit_repl_line("1 2").error.contains("x, y and z"));
    rt.workspace.undo_step().unwrap();
    assert_eq!(rt.workspace.object_pivots(0).unwrap(), [[1.0, 2.0, 0.0]; 3]);
}

#[test]
fn the_switches_choose_the_pivots() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_box(SET);
    switch(&mut rt, form::TOGGLES[1]);
    type_x(&mut rt, "1 cm");
    assert!(rt.commit_pivot_panel(true));
    let moved = [1.0, 0.0, 0.0];
    assert_eq!(
        rt.workspace.object_pivots(0).unwrap(),
        [moved, [0.0; 3], moved]
    );
    switch(&mut rt, form::TOGGLES[0]);
    switch(&mut rt, form::TOGGLES[2]);
    type_x(&mut rt, "5");
    rt.commit_pivot_panel(false);
    assert_eq!(rt.status_message, NO_PIVOT);
    assert!(rt.pivot_panel_is_open(), "a refusal keeps the panel");
    type_x(&mut rt, "5 deg");
    rt.commit_pivot_panel(false);
    assert!(rt.status_message.contains("expected a length"));
    assert!(rt.edit_pivot_panel(RESET, &PanelValue::Toggle(true)));
    assert_eq!(rt.frame.object_pivot.moves, [true; 3]);
}

/// A box has no CVs, thus the usual method tells which method is possible.
#[test]
fn a_solid_has_its_center_by_its_geometry() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_box(CENTER);
    rt.commit_pivot_panel(true);
    assert!(rt.status_message.contains("Geometry Bounding Box"));
    let method = PanelValue::Choice("Geometry Bounding Box".into());
    assert!(rt.edit_pivot_panel(form::METHOD, &method));
    switch(&mut rt, form::SCALING);
    rt.commit_pivot_panel(false);
    let [rotate, scale, _] = rt.workspace.object_pivots(0).unwrap();
    assert!((rotate[0] - 1.0).abs() < 1e-6, "{rotate:?}"); // tol:test
    assert!((rotate[1] - 0.5).abs() < 1e-6, "{rotate:?}"); // tol:test
    assert_eq!(scale, [0.0; 3]);
    assert!(!rt.pivot_panel_is_open());
}

#[test]
fn without_an_object_the_tool_asks_for_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    for command in [SET, CENTER] {
        rt.start_command(command).unwrap();
        rt.commit_pivot_panel(false);
        assert!(rt.status_message.contains("pick an object"));
        rt.escape_active_interaction();
        assert!(!rt.frame.object_pivot.is_running());
    }
}

#[test]
fn a_construction_plane_gives_the_axes_of_the_place() {
    let plane = ViewportPlaneFrame::new([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let plane = plane.unwrap();
    let place = in_part([2.0, 3.0, 4.0], Some(&plane));
    assert_eq!(place, [5.0, 2.0, 3.0]);
    assert_eq!(in_plane(place, Some(&plane)), [2.0, 3.0, 4.0]);
    assert_eq!(form::mm_text(-0.0), "0 mm");
    assert_eq!(form::mm_text(12.5), "12.5 mm");
}

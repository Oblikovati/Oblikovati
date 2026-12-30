// SPDX-License-Identifier: GPL-2.0-only
//! Polygon in the window (#4430): a wrong number of sides, its messages, and the kept settings.

use super::{
    sketch_tool_input_tests::{Runtime, click, entities, frame, open_sketch},
    sketch_transform_tests::started,
};
use crate::runtime::sketch_polygon::{POLYGON, POLYGON_MODE};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiConstraintDialogKind, GuiLineChoice, GuiShellAction};

fn sides(rt: &mut Runtime, sides: &str) {
    rt.apply_panel_field_change("sides", PanelValue::Expression(sides.into()));
}

fn kept(rt: &Runtime) -> Vec<PanelValue> {
    let values = rt.kept_sizes().into_iter();
    values.map(|(_, value)| value).collect()
}

#[test]
fn a_wrong_number_of_sides_tells_the_range_and_then_the_failure() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(POLYGON);
    let before = entities(&mut rt, "line").len();
    sides(&mut rt, "121");
    let refused = rt.active_tool_panel_spec().expect("a panel").refused_fields;
    assert!(refused.contains("sides"));
    click(&mut rt, [1.0, 2.0]);
    click(&mut rt, [2.0, 2.0]);
    let notice = rt.build_frame_commands().sheet_notice.expect("a message");
    assert!(notice.text.contains("expected range"), "{}", notice.text);
    assert!(rt.close_sheet_notice());
    let shown = rt.frame.constraint_dialog.as_ref().map(|it| it.kind);
    assert_eq!(shown, Some(GuiConstraintDialogKind::TooManyPolygonSides));
    assert_eq!(entities(&mut rt, "line").len(), before);
    assert!(rt.sketch_picks("points").is_empty(), "the center is next");
}

#[test]
fn the_next_polygon_has_the_same_sides_and_mode() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command(POLYGON).expect("a sketch command");
    sides(&mut rt, "4");
    let mode = PanelValue::Choice("Circumscribed".into());
    rt.apply_panel_field_change(POLYGON_MODE, mode.clone());
    drop(rt.workspace.escape_command_line());
    rt.start_command(POLYGON).expect("a sketch command");
    frame(&mut rt);
    let settings = kept(&rt);
    assert!(settings.contains(&mode), "{settings:?}");
    let four = PanelValue::Expression("4".into());
    assert!(settings.contains(&four), "{settings:?}");
}

#[test]
fn restart_removes_the_center() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(POLYGON);
    let has_restart = |rt: &Runtime| {
        let rows = rt.snap_control_rows();
        rows.iter().any(|row| row.label == "Restart")
    };
    assert!(!has_restart(&rt), "there is nothing to remove");
    click(&mut rt, [1.0, 2.0]);
    assert!(has_restart(&rt));
    rt.handle_shell_action(&GuiShellAction::Line(GuiLineChoice::Restart));
    assert!(rt.sketch_picks("points").is_empty());
    assert!(rt.polygon_is_active());
}

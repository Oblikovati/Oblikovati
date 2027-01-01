// SPDX-License-Identifier: GPL-2.0-only
//! The pointer chooses the side of an arc on the live runtime (#4405).
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{frame, runtime_over_rectangle};

#[test]
fn a_typed_radius_takes_the_side_of_the_pointer() {
    let mut rt = runtime_over_rectangle();
    rt.start_command("Surface.KeypointArc").unwrap();
    frame(&mut rt);
    let tool = rt.workspace.repl_mut().active_tool_mut().unwrap();
    let mode = PanelValue::Choice("Arc (two point)".into());
    let _ = tool.on_panel_edit("arc_mode", mode);
    let points = ["0.2,0.2,0", "1.2,0.2,0"].map(String::from);
    let _ = tool.on_panel_edit("points", PanelValue::Selection(points.into()));
    for at in [[0.7, 0.6, 0.0], [0.7, -0.2, 0.0]] {
        let pixel = rt.end_pixel(at).expect("a place in the view");
        rt.note_cursor(pixel);
        rt.tell_arc_side("no number");
        assert_eq!(
            side(&rt).is_some(),
            at[1] < 0.0,
            "only a number gives the side"
        );
        rt.tell_arc_side("7.5");
        let gap = (side(&rt).unwrap() - at[1]).abs();
        assert!(gap < 0.05, "expected y {} cm, got a gap of {gap}", at[1]);
    }
}

/// Y in cm of the place in the field Side.
fn side<F: DocumentFiles>(rt: &DesktopRuntime<F>) -> Option<f64> {
    let values = rt.workspace.repl().active_tool()?.commit_values();
    let PanelValue::Selection(places) = values.get("side")? else {
        return None;
    };
    places.first()?.split(',').nth(1)?.parse().ok()
}

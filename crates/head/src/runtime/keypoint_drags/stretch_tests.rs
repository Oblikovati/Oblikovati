// SPDX-License-Identifier: GPL-2.0-only
//! A drag of the end of a curve in the Stretch tool, on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_rectangle, selection},
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime_with_line(command: &str) -> Runtime {
    let mut rt = runtime_over_rectangle();
    let points = [[0.4, 0.6, 0.0], [1.0, 0.6, 0.0]];
    let line = json!({ "kind": "cvCurve", "args": { "points": points, "degree": 1 } });
    call_wire(&mut rt, "features.add", line);
    frame(&mut rt);
    rt.start_command(command).unwrap();
    frame(&mut rt);
    rt
}

fn button(position: [i32; 2], pressed: bool) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: Default::default(),
    })
}

/// Press at the first place, move, and release at the second one. `false`: nothing was held.
fn drag(rt: &mut Runtime, from: [f64; 3], to: [f64; 3]) -> bool {
    let [from, to] = [from, to].map(|at| rt.end_pixel(at).unwrap());
    if !rt.try_route_stretch_drag(&button(from, true)) {
        return false;
    }
    let motion = ViewportInput::Motion {
        position: to,
        modifiers: Default::default(),
    };
    assert!(rt.try_route_stretch_drag(&ViewportEvent::Input(motion)));
    let mut shown = GuiCommandState::default();
    rt.apply_stretch_drag(&mut shown);
    assert_eq!(shown.gizmo_lines.len(), 2, "the square and the way");
    rt.try_route_stretch_drag(&button(to, false))
}

fn chosen_end(rt: &Runtime) -> PanelValue {
    let tool = rt.workspace().repl().active_tool().expect("tool");
    tool.commit_values()["movedEnd"].clone()
}

#[test]
fn a_dragged_end_fills_the_panel_and_moves_the_curve() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line("Surface.StretchCurve");
    assert!(drag(&mut rt, [1.0, 0.6, 0.0], [1.6, 0.6, 0.0]));
    assert!(selection(&rt, "curve")[0].starts_with("edge:"));
    assert_eq!(chosen_end(&rt), PanelValue::Choice("End".into()));
    let place = selection(&rt, "position").remove(0);
    let x: f64 = place.split(',').next().unwrap().parse().unwrap();
    assert!((x - 1.6).abs() < 0.02, "{place}");
    assert!(drag(&mut rt, [0.4, 0.6, 0.0], [0.2, 0.6, 0.0]));
    assert_eq!(chosen_end(&rt), PanelValue::Choice("Start".into()));
    rt.commit_part_panel(false).expect("the stretched curve");
}

#[test]
fn a_place_without_an_end_or_another_tool_holds_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line("Surface.StretchCurve");
    assert!(!drag(&mut rt, [0.7, 0.6, 0.0], [1.6, 0.6, 0.0]));
    // Only one runtime can have the window context.
    drop(rt);
    let mut rt = runtime_with_line("Surface.CurveSection");
    assert!(!drag(&mut rt, [1.0, 0.6, 0.0], [1.6, 0.6, 0.0]));
}

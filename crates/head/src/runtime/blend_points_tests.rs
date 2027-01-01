// SPDX-License-Identifier: GPL-2.0-only
//! Blend Curve Add Points on the live runtime (#4405).
use crate::runtime::DesktopRuntime;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, click_at, frame, runtime_over_rectangle},
};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const TOOL: &str = "Surface.BlendCurveAddPoints";

/// The tool over a curve with these points of the XY plane.
fn runtime_with_curve(points: &[[f64; 2]]) -> Runtime {
    let mut rt = runtime_over_rectangle();
    let points: Vec<_> = points.iter().map(|[x, y]| [*x, *y, 0.0]).collect();
    let add = json!({ "kind": "editPointCurve", "args": { "points": points, "degree": 3 } });
    call_wire(&mut rt, "features.add", add);
    frame(&mut rt);
    rt.start_command(TOOL).unwrap();
    frame(&mut rt);
    rt
}

/// The user interface reads a press and its release in two frames, thus the next click must wait.
fn click(rt: &mut Runtime, at: [f64; 2]) {
    click_at(rt, at);
    frame(rt);
    frame(rt);
}

fn choose(rt: &mut Runtime, action: &str) {
    change(rt, super::ACTION, PanelValue::Choice(action.into()));
    frame(rt);
}

fn places(rt: &mut Runtime) -> Vec<[f64; 2]> {
    let points = rt.blend_points().unwrap().into_iter();
    points.map(|(_, [x, y, _])| [x, y]).collect()
}

fn is_near(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 0.02
}

#[test]
fn a_click_on_the_curve_inserts_a_point_and_undo_removes_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_curve(&[[0.2, 0.5], [1.8, 0.5]]);
    click(&mut rt, [1.0, 0.5]);
    let found = places(&mut rt);
    assert_eq!(found.len(), 3, "{}", rt.status_message());
    assert!(is_near(found[1], [1.0, 0.5]), "{found:?}");
    assert_eq!(rt.status_message(), "The blend curve has 3 blend points");
    call_wire(&mut rt, "transaction.undo", json!({}));
    assert_eq!(places(&mut rt).len(), 2);
}

#[test]
fn an_active_end_gets_each_subsequent_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_curve(&[[0.2, 0.5], [1.0, 0.5]]);
    choose(&mut rt, super::EXTEND);
    click(&mut rt, [1.5, 0.8]);
    assert!(
        rt.status_message()
            .contains("on an end of a blend curve first")
    );
    click(&mut rt, [1.0, 0.5]);
    for at in [[1.4, 0.7], [1.8, 0.5]] {
        click(&mut rt, at);
        let last = *places(&mut rt).last().unwrap();
        assert!(is_near(last, at), "{last:?}: {}", rt.status_message());
    }
    assert_eq!(places(&mut rt).len(), 4);
}

#[test]
fn a_curve_with_two_points_refuses_to_lose_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_curve(&[[0.2, 0.5], [1.0, 0.8], [1.8, 0.5]]);
    choose(&mut rt, super::REMOVE);
    click(&mut rt, [1.0, 0.8]);
    assert_eq!(places(&mut rt).len(), 2, "{}", rt.status_message());
    click(&mut rt, [1.8, 0.5]);
    assert_eq!(places(&mut rt).len(), 2);
    let refusal = "refused: a blend curve must keep 2 blend points, got 1";
    assert!(
        rt.status_message().contains(refusal),
        "{}",
        rt.status_message()
    );
    let panel = rt.shell.property_panel().active_spec().unwrap();
    assert!(panel.diagnostics[0].message.contains(refusal));
}

/// A tool that picks points shows the hidden ones while its panel is open (#4405).
#[test]
fn a_click_hides_the_points_of_the_curve_and_undo_shows_them() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_curve(&[[0.2, 0.5], [1.8, 0.5]]);
    choose(&mut rt, super::HIDE);
    click(&mut rt, [1.0, 0.5]);
    let status = rt.status_message().to_owned();
    assert_eq!(status, "The blend points of the curve are hidden");
    assert_eq!(rt.blend_point_marks().unwrap()[0].len(), 0);
    rt.start_command("Surface.PickBlendPoint").unwrap();
    assert_eq!(places(&mut rt).len(), 2);
    rt.start_command(TOOL).unwrap();
    assert_eq!(places(&mut rt).len(), 0);
    call_wire(&mut rt, "transaction.undo", json!({}));
    assert_eq!(places(&mut rt).len(), 2);
}

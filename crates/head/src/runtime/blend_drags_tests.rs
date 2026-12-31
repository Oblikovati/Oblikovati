// SPDX-License-Identifier: GPL-2.0-only
//! Drags in the tools of a blend curve on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_rectangle},
};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A blend between two lines that go along X, seen from above.
fn runtime_with_blend(tool: &str) -> (Runtime, u64) {
    let mut rt = runtime_over_rectangle();
    let mut lines = Vec::new();
    for points in [
        [[0.2, 0.2, 0.0], [0.8, 0.2, 0.0]],
        [[1.2, 0.8, 0.0], [1.8, 0.8, 0.0]],
    ] {
        let line = json!({ "kind": "cvCurve", "args": { "points": points, "degree": 1 } });
        lines.push(call_wire(&mut rt, "features.add", line)["id"].clone());
    }
    let sides = json!({
        "curveA": { "featureId": lines[0] }, "curveB": { "featureId": lines[1] },
        "atA": "end", "atB": "start", "continuityA": "g1", "continuityB": "g1"
    });
    let made = call_wire(
        &mut rt,
        "features.add",
        json!({ "kind": "blendCurve", "args": sides }),
    );
    frame(&mut rt);
    rt.start_command(tool).unwrap();
    frame(&mut rt);
    rt.refresh_blend_ends();
    (rt, made["id"].as_u64().unwrap())
}

fn button(position: [i32; 2], pressed: bool) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: Default::default(),
    })
}

fn drag(rt: &mut Runtime, from: [i32; 2], to: [i32; 2]) {
    assert!(
        rt.try_route_blend_drag(&button(from, true)),
        "nothing at {from:?}"
    );
    let motion = ViewportInput::Motion {
        position: to,
        modifiers: Default::default(),
    };
    assert!(rt.try_route_blend_drag(&ViewportEvent::Input(motion)));
    assert!(rt.try_route_blend_drag(&button(to, false)));
    rt.refresh_blend_ends();
}

fn first_end(rt: &Runtime) -> ShownEnd {
    rt.frame.blend_drags.ends[0]
}

#[test]
fn an_attached_end_slides_along_its_curve() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = runtime_with_blend("Surface.BlendCurveEdit");
    let from = rt.end_pixel([0.8, 0.2, 0.0]).unwrap();
    let to = rt.end_pixel([0.5, 0.6, 0.0]).unwrap();
    drag(&mut rt, from, to);
    let [x, y, _] = first_end(&rt).at;
    assert!((x - 0.5).abs() < 0.02 && (y - 0.2).abs() < 1e-9, "{x} {y}");
    call_wire(&mut rt, "transaction.undo", json!({}));
    rt.refresh_blend_ends();
    assert_eq!(first_end(&rt).at[0], 0.8);
}

#[test]
fn a_tangent_stops_at_a_hundredth_of_a_millimetre() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = runtime_with_blend("Surface.BlendCurveEdit");
    let grip = rt.grip_pixel(&first_end(&rt)).unwrap();
    drag(&mut rt, grip, [grip[0] - 400, grip[1]]);
    let (tip, length) = first_end(&rt).tangent.unwrap();
    assert!((length - 1e-3).abs() < 1e-9, "{length} cm");
    assert!(tip[0] > 0.8, "{tip:?}");
    let mut shown = GuiCommandState::default();
    rt.apply_blend_drags(&mut shown);
    let texts: Vec<_> = shown
        .gizmo_lines
        .iter()
        .map(|line| line.2.as_str())
        .collect();
    assert!(texts.contains(&"Tangent A 0.010 mm"), "{texts:?}");
}

#[test]
fn a_box_picks_the_points_in_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = runtime_with_blend("Surface.PickBlendPoint");
    let points = json!([[0.2, 0.5, 0.0], [0.8, 0.6, 0.0], [1.8, 0.5, 0.0]]);
    let curve = json!({ "kind": "editPointCurve", "args": { "points": points, "degree": 3 } });
    let curve = call_wire(&mut rt, "features.add", curve)["id"].clone();
    frame(&mut rt);
    let corners = [[0.1, 0.9, 0.0], [1.0, 0.1, 0.0]].map(|at| rt.end_pixel(at).unwrap());
    drag(&mut rt, corners[0], corners[1]);
    let wanted = [0, 1].map(|index| format!("blendPoint:{curve}:{index}"));
    assert_eq!(rt.selected_model_items(), wanted);
}

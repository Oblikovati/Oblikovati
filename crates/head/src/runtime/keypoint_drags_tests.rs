// SPDX-License-Identifier: GPL-2.0-only
//! Drag Keypoints on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_rectangle},
};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A line to (1, 0.2), and an arc that continues it.
fn runtime_with_chain() -> Runtime {
    let mut rt = runtime_over_rectangle();
    for (shape, points) in [
        ("line", json!([[0.2, 0.2, 0.0], [1.0, 0.2, 0.0]])),
        (
            "arc",
            json!([[1.0, 0.2, 0.0], [1.3, 0.5, 0.0], [1.6, 0.2, 0.0]]),
        ),
    ] {
        let args = json!({ "shape": shape, "points": points });
        let request = json!({ "kind": "keypointCurve", "args": args });
        call_wire(&mut rt, "features.add", request);
    }
    frame(&mut rt);
    rt.start_command(COMMAND).unwrap();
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

/// True when the tool took the press at `from`.
fn drag(rt: &mut Runtime, from: [f64; 3], to: [f64; 3]) -> bool {
    let [from, to] = [from, to].map(|at| rt.end_pixel(at).expect("in the view"));
    let taken = rt.try_route_keypoint_drag(&button(from, true));
    let motion = ViewportInput::Motion {
        position: to,
        modifiers: Default::default(),
    };
    rt.try_route_keypoint_drag(&ViewportEvent::Input(motion));
    rt.try_route_keypoint_drag(&button(to, false));
    rt.refresh_keypoints();
    taken
}

/// The keypoint that two curves have.
fn shared(rt: &Runtime) -> [f64; 3] {
    let keypoints = &rt.frame.keypoint_drags.keypoints;
    let shared: Vec<_> = keypoints.iter().filter(|it| it.1.len() == 2).collect();
    assert_eq!((keypoints.len(), shared.len()), (4, 1), "{keypoints:?}");
    shared[0].0
}

#[test]
fn a_drag_moves_the_keypoint_of_both_curves_as_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_chain();
    let start = shared(&rt);
    assert!(drag(&mut rt, start, [1.1, 0.4, 0.0]));
    let [x, y, _] = shared(&rt);
    assert!((x - 1.1).abs() < 0.02 && (y - 0.4).abs() < 0.02, "{x} {y}");
    call_wire(&mut rt, "transaction.undo", json!({}));
    rt.refresh_keypoints();
    assert_eq!(shared(&rt), start);
}

#[test]
fn a_press_beside_the_keypoints_selects_and_escape_ends_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_chain();
    let start = shared(&rt);
    assert!(!drag(&mut rt, [0.6, 0.6, 0.0], [0.8, 0.6, 0.0]));
    rt.escape_active_interaction();
    frame(&mut rt);
    assert!(!drag(&mut rt, start, [1.1, 0.4, 0.0]));
}

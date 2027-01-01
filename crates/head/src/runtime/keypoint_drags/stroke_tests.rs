// SPDX-License-Identifier: GPL-2.0-only
//! New Sketch Curve on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_rectangle},
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn drawing() -> Runtime {
    let mut rt = runtime_over_rectangle();
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    rt
}

fn draw(rt: &mut Runtime, places: &[[f64; 3]]) {
    let pixels: Vec<_> = places.iter().map(|at| rt.end_pixel(*at).unwrap()).collect();
    let button = |position, pressed| {
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed,
            position,
            modifiers: Default::default(),
        })
    };
    assert!(rt.try_route_keypoint_drag(&button(pixels[0], true)));
    for position in &pixels {
        let motion = ViewportInput::Motion {
            position: *position,
            modifiers: Default::default(),
        };
        rt.try_route_keypoint_drag(&ViewportEvent::Input(motion));
    }
    rt.try_route_keypoint_drag(&button(pixels[pixels.len() - 1], false));
}

fn wave() -> Vec<[f64; 3]> {
    let place = |step: u32| {
        let x = 0.05 * f64::from(step);
        [x, 0.5 + 0.3 * (3.0 * x).sin(), 0.0]
    };
    (4..36).map(place).collect()
}

fn features(rt: &mut Runtime) -> Vec<Value> {
    let found = call_wire(rt, "model.tree", json!({}));
    found["features"].as_array().cloned().unwrap_or_default()
}

#[test]
fn a_stroke_makes_one_curve_and_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = drawing();
    let before = features(&mut rt).len();
    draw(&mut rt, &wave());
    assert!(
        rt.status_message.contains("mm from the stroke"),
        "{}",
        rt.status_message
    );
    assert_eq!(features(&mut rt).len(), before + 1);
    assert!(
        rt.stroke_panel_is_open(),
        "the tool stays for the next stroke"
    );
    call_wire(&mut rt, "transaction.undo", json!({}));
    assert_eq!(features(&mut rt).len(), before);
}

#[test]
fn a_click_makes_nothing_and_a_wrong_number_is_refused() {
    let _lease = crate::test_context::acquire();
    let mut rt = drawing();
    let before = features(&mut rt).len();
    draw(&mut rt, &[[0.5, 0.5, 0.0]; 2]);
    rt.edit_stroke_panel(TOLERANCE, &PanelValue::Text("50".into()));
    draw(&mut rt, &wave());
    assert!(
        rt.status_message.contains("expected 0.01 to 10"),
        "{}",
        rt.status_message
    );
    assert_eq!(features(&mut rt).len(), before);
    rt.edit_stroke_panel(RESET, &PanelValue::Toggle(true));
    assert_eq!(rt.frame.keypoint_drags.stroke.limits(), Ok((3, 1.0, 2)));
    assert!(rt.end_stroke_tool() && !rt.stroke_panel_is_open());
}

// SPDX-License-Identifier: GPL-2.0-only
//! Move on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_box},
};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// The box from (0, 0) to (2, 1) is selected, and Move runs.
fn moving_box() -> Runtime {
    let mut rt = runtime_over_box();
    let first = json!({ "refs": ["body/0"], "mode": "replace" });
    call_wire(&mut rt, "model.select", first);
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    rt
}

fn low_corner(rt: &mut Runtime) -> [f64; 3] {
    let found = call_wire(
        rt,
        METHOD_BODY_RANGE_BOX,
        json!({ "bodyIndex": 0, "precise": true }),
    );
    std::array::from_fn(|axis| found["min"][axis].as_f64().unwrap())
}

fn assert_low_corner(rt: &mut Runtime, expected: [f64; 3]) {
    let found = low_corner(rt);
    let gap = Vec3::sub(found, expected).map(f64::abs);
    assert!(
        gap.iter().all(|gap| *gap < 1e-6),
        "expected {expected:?}, got {found:?}"
    );
}

#[test]
fn a_typed_step_and_a_typed_place_move_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = moving_box();
    let start = low_corner(&mut rt);
    assert_eq!(rt.submit_repl_line("r 10 0 -5").error, "");
    assert_low_corner(&mut rt, Vec3::sub(start, [-1.0, 0.0, 0.5]));
    assert_eq!(rt.submit_repl_line("20 30 40").error, "");
    let middle = [2.0, 3.0, 4.0];
    let half = [1.0, 0.5];
    let found = low_corner(&mut rt);
    assert!((found[0] - middle[0] + half[0]).abs() < 1e-6, "{found:?}");
    assert!((found[1] - middle[1] + half[1]).abs() < 1e-6, "{found:?}");
    assert!(rt.submit_repl_line("1 2 3 4").error.contains("1 to 3"));
}

#[test]
fn a_line_without_a_selection_tells_what_to_do() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command(COMMAND).unwrap();
    assert!(rt.submit_repl_line("r 1").error.contains("select surfaces"));
    rt.escape_active_interaction();
    assert!(!rt.frame.object_move.is_running());
}

fn button(button: ViewportButton, pressed: bool, position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button,
        pressed,
        position,
        modifiers: Default::default(),
    })
}

#[test]
fn each_button_moves_along_its_axis() {
    let _lease = crate::test_context::acquire();
    let mut rt = moving_box();
    let mut expected = low_corner(&mut rt);
    let ten = PanelValue::Choice("10".into());
    assert!(rt.edit_move_panel(SENSITIVITY, &ten));
    let buttons = [
        ViewportButton::Left,
        ViewportButton::Middle,
        ViewportButton::Right,
    ];
    for (axis, pressed) in buttons.into_iter().enumerate() {
        let at = rt
            .badge_pixel([1.0, 0.5, 0.5])
            .expect("a place in the view");
        assert!(rt.try_route_object_drag(&button(pressed, true, at)));
        let to = [at[0] + 50, at[1]];
        assert!(rt.try_route_object_drag(&button(pressed, false, to)));
        frame(&mut rt);
        expected[axis] += 0.5;
        assert_low_corner(&mut rt, expected);
    }
}

#[test]
fn a_local_step_turns_with_the_object() {
    let quarter = turned([1.0, 2.0, 3.0], [0.0, 0.0, 90.0]);
    let gap = Vec3::sub(quarter, [-2.0, 1.0, 3.0]);
    assert!(gap.iter().all(|gap| gap.abs() < 1e-12), "{quarter:?}");
    // X goes first: Y becomes Z, and the turn about Y takes Z to X.
    let both = turned([0.0, 1.0, 0.0], [90.0, 90.0, 0.0]);
    let gap = Vec3::sub(both, [1.0, 0.0, 0.0]);
    assert!(gap.iter().all(|gap| gap.abs() < 1e-12), "{both:?}");
}

#[test]
fn local_mode_uses_the_rotation_of_the_body() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let turn = json!({
        "type": "rotateAboutLine", "point": [0.0, 0.0, 0.0], "dir": [0.0, 0.0, 1.0], "angle": "90 deg"
    });
    let turn = json!({ "kind": "moveBody", "args": { "bodyIndex": 0, "operations": [turn] } });
    call_wire(&mut rt, "features.add", turn);
    frame(&mut rt);
    let first = json!({ "refs": ["body/0"], "mode": "replace" });
    call_wire(&mut rt, "model.select", first);
    rt.start_command(COMMAND).unwrap();
    assert!(rt.edit_move_panel(KIND, &PanelValue::Choice(LOCAL.into())));
    let start = low_corner(&mut rt);
    assert_eq!(rt.submit_repl_line("10 0 0").error, "");
    assert_low_corner(&mut rt, Vec3::sub(start, [0.0, -1.0, 0.0]));
}

#[test]
fn reset_brings_the_usual_choices_back() {
    let mut tool = ObjectMove::default();
    assert!(tool.edit(KIND, &PanelValue::Choice(LOCAL.into())));
    assert!(tool.edit(SENSITIVITY, &PanelValue::Choice("50".into())));
    assert!(tool.is_local && tool.sensitivity == "50");
    assert!(tool.edit(RESET, &PanelValue::Toggle(true)));
    assert!(!tool.is_local && tool.sensitivity == SENSITIVITIES[0]);
    assert!(!tool.edit("other", &PanelValue::Toggle(true)));
}

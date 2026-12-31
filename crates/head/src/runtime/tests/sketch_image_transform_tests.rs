// SPDX-License-Identifier: GPL-2.0-only
//! Move, Scale, and Measure take an image at its sides (#4430).

use super::{
    sketch_tool_input_tests::{Runtime, click, frame, hover},
    sketch_transform_tests::switch,
};
use crate::runtime::sketch_images::tests::with_image_at;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiShellAction, GuiSketchMoveAction as Action};

/// One pixel of the test view, in centimeters.
const PIXEL: f64 = 0.02;

/// The lower left corner of the image of 1 cm by 1 cm. The panel of Move covers the right half of
/// the test view, and the panel of Scale covers the left half.
const LEFT_HALF: [f64; 2] = [-3.0, 0.0];
const RIGHT_HALF: [f64; 2] = [1.0, 0.0];

fn placed(corner: [f64; 2]) -> Runtime {
    let mut rt = with_image_at([corner[0], corner[1] + 1.0]);
    rt.escape_active_interaction();
    frame(&mut rt);
    image_is(&rt, corner, 1.0);
    rt
}

/// A place on the right side of the image, away from its middle and its ends.
fn right_side([x, y]: [f64; 2]) -> [f64; 2] {
    [x + 1.0, y + 0.3]
}

fn image_is(rt: &Runtime, corner: [f64; 2], size: f64) {
    let images = rt.workspace.sketch_images();
    let [(_, image)] = images[..] else {
        panic!("expected one image, got {}", images.len());
    };
    let off = [0, 1].map(|axis| (image.anchor[axis] - corner[axis]).abs());
    assert!(off.iter().all(|off| *off < PIXEL), "{:?}", image.anchor);
    assert!((image.width - size).abs() < 1.0e-9, "{}", image.width);
    assert!((image.height - size).abs() < 1.0e-9, "{}", image.height);
}

fn act(rt: &mut Runtime, action: Action) {
    rt.handle_shell_action(&GuiShellAction::SketchMove(action));
    frame(rt);
}

#[test]
fn move_takes_an_image_at_its_side_and_its_corner_as_the_base_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = placed(LEFT_HALF);
    act(&mut rt, Action::Start);
    click(&mut rt, [-2.5, 0.3]);
    assert_eq!(rt.status_message(), "No sketch geometry at this point");
    click(&mut rt, right_side(LEFT_HALF));
    act(&mut rt, Action::ChooseBase);
    assert_eq!(rt.status_message(), "Select base point");
    click(&mut rt, LEFT_HALF);
    assert_eq!(rt.status_message(), "Select endpoint for Move");
    click(&mut rt, [-3.0, 2.0]);
    assert_eq!(rt.status_message(), "Select sketch geometry to move");
    image_is(&rt, [-3.0, 2.0], 1.0);
    rt.run_command_or_status("Edit.Undo");
    image_is(&rt, LEFT_HALF, 1.0);
}

#[test]
fn scale_makes_an_image_larger_about_its_corner() {
    let _lease = crate::test_context::acquire();
    let mut rt = placed(RIGHT_HALF);
    rt.start_command("Sketch.Scale").expect("Scale");
    click(&mut rt, right_side(RIGHT_HALF));
    switch(&mut rt, "base_point", true);
    click(&mut rt, RIGHT_HALF);
    let can_apply = |rt: &Runtime| {
        rt.active_tool_panel_spec()
            .expect("Scale")
            .actions
            .can_apply
    };
    assert!(!can_apply(&rt), "an image has no size of zero");
    drop(rt.take_sketch_preview());
    rt.apply_panel_field_change("primary", PanelValue::Text("2".into()));
    frame(&mut rt);
    assert!(can_apply(&rt));
    assert!(
        rt.take_sketch_preview().flatten().is_some(),
        "the new frame"
    );
    rt.commit_panel_tool(true);
    image_is(&rt, RIGHT_HALF, 2.0);
    rt.run_command_or_status("Edit.Undo");
    image_is(&rt, RIGHT_HALF, 1.0);
}

#[test]
fn measure_tells_the_length_of_a_side_of_an_image() {
    let _lease = crate::test_context::acquire();
    let mut rt = placed(RIGHT_HALF);
    rt.start_command("Inspect.Measure").expect("Measure");
    click(&mut rt, right_side(RIGHT_HALF));
    let panel = rt.build_frame_commands().measure_panel.expect("the panel");
    let length = "Length 10.000 mm".to_owned();
    assert!(panel.rows.contains(&length), "{:?}", panel.rows);
}

#[test]
fn a_click_on_a_side_selects_the_image_and_a_free_place_clears_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = placed(RIGHT_HALF);
    let free = [1.5, 0.3];
    click(&mut rt, free);
    let empty = strokes_shown(&mut rt);
    click(&mut rt, right_side(RIGHT_HALF));
    // The pointer is at the free place before the button goes down, as with a mouse. The strokes
    // stayed there when only the selection of the image changed.
    hover(&mut rt, free);
    assert!(strokes_shown(&mut rt) > empty);
    click(&mut rt, free);
    assert_eq!(strokes_shown(&mut rt), empty);
}

/// The number of strokes that the window got last. It must have new ones.
fn strokes_shown(rt: &mut Runtime) -> usize {
    let strokes = rt.take_sketch_preview().flatten();
    let strokes = strokes.expect("new strokes");
    let drawn = strokes.sample_preview(0.1, &Default::default());
    drawn.expect("a drawing").len()
}

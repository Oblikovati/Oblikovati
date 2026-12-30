// SPDX-License-Identifier: GPL-2.0-only
//! View Flip and View Both on the live runtime (#4405).
use super::part_panel_picks_tests::{change, click_at, frame, runtime_over_box};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// The lowest and the highest place along Y in the picture. The box goes from 0 to 1.
fn span_y(rt: &Runtime) -> [f32; 2] {
    let triangles = rt.current_scene().triangles.iter();
    let places = triangles.flat_map(|it| it.positions.map(|at| at[1]));
    places.fold([f32::MAX, f32::MIN], |[low, high], y| {
        [low.min(y), high.max(y)]
    })
}

fn run(rt: &mut Runtime, command: &str) {
    rt.start_command(command).unwrap();
    frame(rt);
}

#[test]
fn view_flip_shows_the_image_and_a_click_on_it_selects_the_model() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    run(&mut rt, "View.Flip");
    assert_eq!(span_y(&rt), [-1.0, 0.0]);
    click_at(&mut rt, [1.0, -0.5]);
    assert_eq!(rt.selected_model_items().len(), 1);
    run(&mut rt, "View.Flip");
    assert_eq!(span_y(&rt), [0.0, 1.0]);
}

#[test]
fn the_image_of_view_both_cannot_be_picked() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    run(&mut rt, "View.Both");
    assert_eq!(span_y(&rt), [-1.0, 1.0]);
    click_at(&mut rt, [1.0, -0.5]);
    assert!(rt.selected_model_items().is_empty());
}

#[test]
fn the_picture_follows_the_axis_and_cancel_shows_the_model_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    run(&mut rt, "View.Flip");
    change(&mut rt, "axis", PanelValue::Choice("YZ Plane".into()));
    assert_eq!(
        span_y(&rt),
        [0.0, 1.0],
        "the image is on the other side in X"
    );
    change(&mut rt, "reset", PanelValue::Toggle(true));
    assert_eq!(span_y(&rt), [-1.0, 0.0]);
    rt.escape_active_interaction();
    assert_eq!(span_y(&rt), [0.0, 1.0]);
}

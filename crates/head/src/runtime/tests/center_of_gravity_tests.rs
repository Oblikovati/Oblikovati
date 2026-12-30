// SPDX-License-Identifier: GPL-2.0-only
//! Center of Gravity of the View ribbon (#4429).
use super::call_wire;
use super::model_selection_tests::{Runtime, runtime_over_box};
use oblikovati_api::types::{WORK_PLANE_OFFSET, WORK_REF_XY_PLANE};
use oblikovati_api::wire::METHOD_WORK_PLANES_CREATE;
use oblikovati_foundation::{ApplicationPrompt, PromptFrequency};
use serde_json::json;

fn update(rt: &mut Runtime) {
    rt.start_command("View.CenterOfGravity").expect("ask");
    assert!(rt.frame.sheet_notice.is_some() && !rt.frame.cog_visible);
    rt.start_command("View.CenterOfGravity.Confirm")
        .expect("update");
    assert!(rt.frame.sheet_notice.is_none() && rt.frame.cog_visible);
}

/// The triad was in the middle of the bounds of the picture, also for a part with one heavy side.
#[test]
fn the_triad_is_at_the_center_of_the_mass() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.frame.scene_bounds = Some([[-9.0; 3], [0.0; 3]]);
    assert_eq!(rt.shown_center_of_gravity(), None);
    update(&mut rt);
    let found = rt.shown_center_of_gravity().expect("center");
    let near = (0..3).all(|at| (found[at] - [1.0, 0.5, 0.25][at]).abs() < 1.0e-6);
    assert!(near, "expected [1, 0.5, 0.25], got {found:?}");
}

#[test]
fn a_change_of_the_part_makes_the_center_out_of_date() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    update(&mut rt);
    rt.start_command("View.CenterOfGravity").expect("hide");
    rt.start_command("View.CenterOfGravity").expect("show");
    assert!(rt.frame.cog_visible, "the center is current");
    rt.start_command("View.CenterOfGravity").expect("hide");
    let plane = json!({"kind": WORK_PLANE_OFFSET.0, "refs": [WORK_REF_XY_PLANE], "offset": "9 mm"});
    call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, plane);
    update(&mut rt);
}

/// The choice in the message had no effect: the message came back each time.
#[test]
fn a_suppressed_question_updates_the_center_at_once() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.handle_shell_action(&oblikovati_gui::GuiShellAction::SetPromptFrequency {
        prompt: ApplicationPrompt::UpdateCenterOfGravity,
        frequency: PromptFrequency::SuppressForSession,
    });
    rt.start_command("View.CenterOfGravity").expect("show");
    assert!(rt.frame.sheet_notice.is_none() && rt.frame.cog_visible);
    assert!(rt.shown_center_of_gravity().is_some());
}

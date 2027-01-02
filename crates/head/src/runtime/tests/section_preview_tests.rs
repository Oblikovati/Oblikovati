// SPDX-License-Identifier: GPL-2.0-only
//! The cut that the view shows while the user edits a section (#4429).

use super::super::section_view_planes::SectionPlaneDraft;
use super::model_selection_tests::{Runtime, click_model, runtime_over_box};
use oblikovati_gui::{
    GuiSectionManipulationMode, GuiSectionViewAction as Action, GuiSectionViewMode, GuiShellAction,
};

fn act(rt: &mut Runtime, actions: &[Action]) {
    for action in actions {
        rt.handle_shell_action(&GuiShellAction::SectionView(action.clone()));
    }
}

/// The highest and the lowest point of the shown model.
fn heights(rt: &Runtime) -> [f32; 2] {
    let points = rt
        .current_scene
        .triangles
        .iter()
        .flat_map(|it| it.positions);
    points.fold([f32::MIN, f32::MAX], |[high, low], [_, _, z]| {
        [high.max(z), low.min(z)]
    })
}

fn assert_heights(rt: &Runtime, expected: [f32; 2]) {
    let found = heights(rt);
    let near = (0..2).all(|at| (found[at] - expected[at]).abs() < 2.0e-3);
    assert!(near, "expected heights {expected:?}, got {found:?}");
}

/// The box is 5 mm high, and the click is on its top face.
fn half_section_on_top() -> Runtime {
    let mut rt = runtime_over_box();
    act(&mut rt, &[Action::RequestMode(GuiSectionViewMode::Half)]);
    click_model(&mut rt, [660, 390], false);
    rt
}

/// The plane had the direction of the XY plane for each face, also for a side of the box.
#[test]
fn a_face_gives_its_own_plane_and_a_move_cuts_into_the_model() {
    let _lease = crate::test_context::acquire();
    let mut rt = half_section_on_top();
    let draft = rt.frame.section_planes[0];
    assert!((draft.normal[2] - 1.0).abs() < 1.0e-9, "{draft:?}");
    assert_heights(&rt, [0.5, 0.0]);
    act(&mut rt, &[Action::SetOffsetMm(2.0)]);
    assert_heights(&rt, [0.3, 0.0]);
}

#[test]
fn an_edit_shows_only_the_edited_section_and_cancel_shows_the_saved_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = half_section_on_top();
    act(&mut rt, &[Action::SetOffsetMm(2.0), Action::Accept]);
    assert_heights(&rt, [0.3, 0.0]);
    act(&mut rt, &[Action::PromptEditExisting, Action::Flip]);
    assert_heights(&rt, [0.5, 0.3]);
    act(&mut rt, &[Action::Cancel]);
    assert_heights(&rt, [0.3, 0.0]);
    // The canceled flip must not come back with the next edit.
    act(&mut rt, &[Action::PromptEditExisting]);
    assert_heights(&rt, [0.3, 0.0]);
}

/// The live clipping planes had the section too, and they always cut a quarter.
#[test]
fn three_quarters_keep_more_than_a_quarter_and_no_live_plane() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    act(&mut rt, &[Action::RequestMode(GuiSectionViewMode::Quarter)]);
    let planes = [
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
    ];
    let drafts = planes
        .map(|(normal, u_axis)| SectionPlaneDraft::on_axes([[1.0, 0.5, 0.25], normal, u_axis]));
    rt.frame.section_planes = drafts;
    act(&mut rt, &[Action::NextPlane, Action::NextPlane]);
    assert_heights(&rt, [0.25, 0.0]);
    let whole = Action::SwitchTwoPlaneMode(GuiSectionViewMode::ThreeQuarter);
    act(&mut rt, &[whole, Action::Accept]);
    assert_heights(&rt, [0.5, 0.0]);
    assert!(rt.live_clip_planes().is_empty());
    assert_eq!(rt.active_section_regions().len(), 2);
}

#[test]
fn the_window_gets_the_plane_and_the_turn_ring_only_during_an_edit() {
    let _lease = crate::test_context::acquire();
    let mut rt = half_section_on_top();
    let shown = |rt: &Runtime| {
        let session = rt.shown_section_view().session.expect("session");
        (session.plane_outline.len(), session.rotate_ring.is_empty())
    };
    assert_eq!(shown(&rt), (4, true));
    let turn = Action::SetManipulationMode(GuiSectionManipulationMode::Rotate);
    act(&mut rt, &[turn]);
    assert_eq!(shown(&rt), (4, false));
    act(&mut rt, &[Action::Accept]);
    let state = rt.shown_section_view();
    assert!(state.session.is_none());
    assert_eq!(state.active_section, Some(GuiSectionViewMode::Half));
}

/// The toolbar of the first face covered the place of the second face.
#[test]
fn the_toolbar_of_a_face_stays_away_during_the_edit() {
    let _lease = crate::test_context::acquire();
    let mut rt = half_section_on_top();
    assert_eq!(rt.build_frame_commands().face_toolbar_anchor, None);
    act(&mut rt, &[Action::Accept]);
    assert!(rt.build_frame_commands().face_toolbar_anchor.is_some());
}

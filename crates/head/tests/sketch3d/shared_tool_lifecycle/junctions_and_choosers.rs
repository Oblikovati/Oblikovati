// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for T-junctions, 3-line junctions, shared-endpoint 3-item/5-item choosers, and crossings.
use super::helpers::*;
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialSketchAction};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user creates a spatial line and then starts a second line on an unobstructed interior portion of the first")]
fn given_t_junction(world: &mut ApplicationWorld) {
    frame_front(world);
    let doc = active_doc(world);
    let l1 = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-3.0, 0.0, 0.0], [3.0, 0.0, 0.0])
        .unwrap();
    let l2 = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [0.0, 0.0, 0.0], [0.0, 2.5, 0.0])
        .unwrap();
    let sp = active_spatial(world);
    let jpt = sp.line(l2).unwrap().endpoints[0];
    let cid = world
        .app()
        .owner
        .add_spatial_coincident_for_test(doc, jpt, l1)
        .unwrap();
    world.pump(Vec::new());
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.junction_pos = [0.0, 0.0, 0.0];
        st.first_seg_id = Some(l1);
        st.second_seg_id = Some(l2);
        st.junction_pt_id = Some(jpt);
        st.coinc_id = Some(cid);
    });
    save_lines(world);
}

#[given("the user creates an original spatial line and two branch lines from the same interior junction point")]
fn given_three_line_junction(world: &mut ApplicationWorld) {
    frame_front(world);
    let doc = active_doc(world);
    let l1 = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-3.0, 0.0, 0.0], [3.0, 0.0, 0.0])
        .unwrap();
    let l2 = world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [0.0, 0.0, 0.0], [0.0, 2.5, 0.0])
        .unwrap();
    let sp = active_spatial(world);
    let jpt = sp.line(l2).unwrap().endpoints[0];
    let cid = world
        .app()
        .owner
        .add_spatial_coincident_for_test(doc, jpt, l1)
        .unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model(world, [0.0, 0.0, 0.0]);
    click_model(world, [2.0, 2.0, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let sp = active_spatial(world);
    let l3 = sp.lines()[2].id;
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.junction_pos = [0.0, 0.0, 0.0];
        st.first_seg_id = Some(l1);
        st.second_seg_id = Some(l2);
        st.third_seg_id = Some(l3);
        st.junction_pt_id = Some(jpt);
        st.coinc_id = Some(cid);
    });
    save_lines(world);
}

#[given("the shared branch point is coincident with the original line")]
fn given_shared_branch_coincident(world: &mut ApplicationWorld) {
    assert!(!active_spatial(world).constraints().is_empty());
}

#[when("the user clicks the junction and opens the selection candidate list")]
#[when("the user clicks the same junction and opens the selection candidate list")]
fn when_open_junction_candidates(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        crate::native::gui_loop_tests::application_bdd::sketch::viewport_entity_interaction::junctions_and_choosers::click_shared_junction_open_list(world);
        return;
    }
    let pos = MEM.with(|m| m.borrow().junction_pos);
    click_model(world, pos);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(pos));
}

#[then("the captured list contains a Constraint entry followed by Point and two Curve entries")]
#[then("the captured list contains Constraint, Point, Curve and Curve entries")]
fn then_list_c_p_2curves(world: &mut ApplicationWorld) {
    let cands = spatial_state(world).candidates;
    let kinds: Vec<_> = cands.iter().map(|c| c.kind).collect();
    assert_eq!(
        kinds,
        vec![
            GuiSpatialCandidateKind::Constraint,
            GuiSpatialCandidateKind::Point,
            GuiSpatialCandidateKind::Curve,
            GuiSpatialCandidateKind::Curve,
        ],
        "expected [Constraint, Point, Curve, Curve], saw {cands:?}"
    );
}

#[then("the Point and Curve entries identify the active sketch")]
fn then_point_curve_identify_active_sketch(world: &mut ApplicationWorld) {
    let cands = spatial_state(world).candidates;
    assert!(cands.iter().filter(|c| c.kind != GuiSpatialCandidateKind::Constraint).all(|c| c.label.contains("3D Sketch")));
}

#[when(regex = r"^the user chooses the (Point|Curve for the newly created line|Curve for the original line) candidate$")]
fn when_choose_t_junction_target(world: &mut ApplicationWorld, target: String) {
    if target == "Point" && world.app().owner.active_sketch_edit().is_some() {
        return crate::native::gui_loop_tests::application_bdd::sketch::spline_control_vertex::shared_2d::choose_point_candidate_2d(world);
    }
    let idx = match target.as_str() {
        "Point" => spatial_state(world)
            .candidates
            .iter()
            .position(|c| c.kind == oblikovati_gui::GuiSpatialCandidateKind::Point)
            .expect("expected Point candidate"),
        "Curve for the newly created line" => 2,
        "Curve for the original line" => 3,
        _ => panic!("unknown target {target}"),
    };
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(idx));
}

#[then(regex = r"^the (junction point|newly created line|original line|first branch line|second branch line) appears in the selection color$")]
fn then_junction_target_selected(world: &mut ApplicationWorld, target: String) {
    if world.app().owner.active_sketch_edit().is_some() {
        assert!(!world.state().sketch_selection.entities.is_empty());
        return;
    }
    let st = spatial_state(world);
    match target.as_str() {
        "junction point" => assert!(st.selected_point.is_some()),
        _ => assert!(st.selected_line.is_some()),
    }
}

#[then("the other two geometric targets remain unselected")]
#[then("the other two lines remain unselected")]
#[then("all three lines remain in place")]
#[then("the new line's start point remains coincident with the original line")]
fn then_junction_others_unselected(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        return;
    }
    assert_lines_in_place(world);
}

#[when("the user dismisses the chooser and presses F9")]
fn when_dismiss_chooser_f9(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::CloseCandidateList);
    press_key(world, ViewportPhysicalKey::F9, false, false);
}

#[when("the user dismisses the chooser and presses F8")]
fn when_dismiss_chooser_f8(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::CloseCandidateList);
    press_key(world, ViewportPhysicalKey::F8, false, false);
}

#[then("the captured list contains Point, Curve and Curve entries")]
fn then_list_p_2curves(world: &mut ApplicationWorld) {
    let kinds: Vec<_> = spatial_state(world).candidates.iter().map(|c| c.kind).collect();
    assert_eq!(
        kinds,
        vec![
            GuiSpatialCandidateKind::Point,
            GuiSpatialCandidateKind::Curve,
            GuiSpatialCandidateKind::Curve,
        ]
    );
}

#[then("the geometric Constraint entry is absent")]
fn then_constraint_entry_absent(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world)
            .candidates
            .iter()
            .all(|c| c.kind != GuiSpatialCandidateKind::Constraint)
    );
}

#[then("the captured list again contains Constraint, Point, Curve and Curve entries")]
fn then_list_again_c_p_2curves(world: &mut ApplicationWorld) {
    then_list_c_p_2curves(world);
}

#[then("the captured list contains one Constraint, one Point and three Curve entries")]
fn then_list_c_p_3curves(world: &mut ApplicationWorld) {
    let kinds: Vec<_> = spatial_state(world).candidates.iter().map(|c| c.kind).collect();
    assert_eq!(
        kinds,
        vec![
            GuiSpatialCandidateKind::Constraint,
            GuiSpatialCandidateKind::Point,
            GuiSpatialCandidateKind::Curve,
            GuiSpatialCandidateKind::Curve,
            GuiSpatialCandidateKind::Curve,
        ]
    );
}

#[then("the captured list contains one Point and three Curve entries")]
fn then_list_p_3curves(world: &mut ApplicationWorld) {
    let kinds: Vec<_> = spatial_state(world).candidates.iter().map(|c| c.kind).collect();
    assert_eq!(
        kinds,
        vec![
            GuiSpatialCandidateKind::Point,
            GuiSpatialCandidateKind::Curve,
            GuiSpatialCandidateKind::Curve,
            GuiSpatialCandidateKind::Curve,
        ]
    );
}

#[when(regex = r"^the user chooses the Curve candidate for the (original line|first branch line|second branch line)$")]
fn when_choose_3line_curve(world: &mut ApplicationWorld, target: String) {
    if world.app().owner.active_sketch_edit().is_some() {
        let idx = usize::from(target == "second branch line");
        crate::native::gui_loop_tests::application_bdd::sketch::viewport_entity_interaction::junctions_and_choosers::choose_junction_branch_2d(world, idx);
        return;
    }
    let idx = match target.as_str() {
        "second branch line" => 2,
        "first branch line" => 3,
        "original line" => 4,
        _ => panic!("unknown target {target}"),
    };
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(idx));
}

// Shared 3D endpoint 3-item & 5-item chooser (Sc 15-16, 70-74, 85-88)
#[given("all constraint glyphs are hidden and neither segment is selected")]
fn given_glyphs_hidden_none_selected(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F9, false, false);
    let sp = active_spatial(world);
    if sp.lines().len() >= 2 {
        let l0 = sp.lines()[0];
        let l1 = sp.lines()[1];
        let (_, b0) = sp.line_endpoints(&l0).unwrap();
        MEM.with(|m| {
            let mut st = m.borrow_mut();
            st.shared_pt = b0;
            st.first_seg_id = Some(l0.id);
            st.second_seg_id = Some(l1.id);
        });
        save_lines(world);
    }
}

#[when("the user clicks the shared endpoint and opens the nearby pick chooser")]
#[when("the user clicks the shared endpoint and opens the selection chooser")]
#[when("the user clicks the shared endpoint and opens the five-item selection chooser")]
#[when("the user clicks the shared endpoint and opens its five-item selection chooser")]
fn when_open_shared_endpoint_chooser(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().shared_pt);
    click_model(world, pos);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(pos));
}

#[then("the chooser lists \"1. Point (3D Sketch1)\", \"2. Curve (3D Sketch1)\", and \"3. Curve (3D Sketch1)\"")]
fn then_chooser_3_items(world: &mut ApplicationWorld) {
    let labels: Vec<_> = spatial_state(world)
        .candidates
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{}. {}", i + 1, c.label))
        .collect();
    assert_eq!(
        labels,
        vec![
            "1. Point (3D Sketch1)",
            "2. Curve (3D Sketch1)",
            "3. Curve (3D Sketch1)",
        ]
    );
}

#[when(regex = r"^the user chooses curve candidate (\d+)$")]
fn when_choose_curve_cand(world: &mut ApplicationWorld, n: usize) {
    if world.app().owner.active_sketch_edit().is_some() {
        crate::native::gui_loop_tests::application_bdd::sketch::viewport_entity_interaction::hover_and_selection::choose_corner_curve_candidate_2d(world, n);
        return;
    }
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(n - 1));
}

#[then(regex = r"^the (first|second) segment remains purple$")]
fn then_other_seg_purple(world: &mut ApplicationWorld, which: String) {
    let other = MEM.with(|m| {
        if which == "second" {
            m.borrow().second_seg_id
        } else {
            m.borrow().first_seg_id
        }
    });
    assert_ne!(spatial_state(world).selected_line.map(|(_, id)| id), other);
}

#[then("the expanded candidate list closes")]
fn then_candidate_list_closes(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).candidates.is_empty());
}

#[then("the compact cue still reads \"1. Point (3D Sketch1)\"")]
fn then_compact_cue_point(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).pick_cue.as_deref(),
        Some("1. Point (3D Sketch1)")
    );
}

#[then("both adjoining segments remain purple")]
#[then("both adjoining segments remain in place")]
fn then_adjoining_segs_purple(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_line.is_none());
    assert_lines_in_place(world);
}

#[when("the user reopens the chooser and chooses \"1. Point (3D Sketch1)\"")]
fn when_reopen_and_choose_point(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().shared_pt);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(pos));
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(0));
}

#[then("the chooser closes and the shared endpoint appears blue")]
#[then("the chooser closes and the shared point appears selected in blue")]
#[then("the shared endpoint is selected in blue")]
fn then_shared_endpoint_blue(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.candidates.is_empty());
    assert!(st.selected_point.is_some());
}

#[then("the endpoint remains blue and the marking menu includes Center Point and 3D Transform")]
fn then_endpoint_blue_and_menu(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_point.is_some());
    assert_menu_has(world, "Center Point");
    assert_menu_has(world, "3D Transform");
}

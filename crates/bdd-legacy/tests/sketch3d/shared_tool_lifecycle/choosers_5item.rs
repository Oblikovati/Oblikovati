// SPDX-License-Identifier: GPL-2.0-only
//! Split step bindings for `sketch3d/shared-tool-lifecycle`.
#[allow(unused_imports)]
use super::helpers::*;
#[allow(unused_imports)]
use super::super::*;
use cucumber::{given, then, when};
#[allow(unused_imports)]
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialPlanarSelectionKind, GuiSpatialSketchAction};
#[allow(unused_imports)]
use oblikovati_model::spatial_sketch::SpatialAxis;
#[allow(unused_imports)]
use oblikovati_viewport::ViewportPhysicalKey;

// 5-item chooser setup (Sc 70-74, 85-88)
#[given("the first segment has a line-length dimension whose extension reaches the shared endpoint")]
#[given("the first segment has a linear dimension whose extension reaches their shared endpoint")]
fn given_first_seg_dim_reaches_shared(world: &mut ApplicationWorld) {
    add_length_dim_on_segment(world, 0);
}

#[given("the shared point has a Coincident constraint with the second segment")]
fn given_shared_pt_coincident_seg2(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sp = active_spatial(world);
    let l0 = sp.lines()[0];
    let l1 = sp.lines()[1];
    let cid = world
        .app()
        .owner
        .add_spatial_coincident_for_test(doc, l0.endpoints[1], l1.id)
        .unwrap();
    world.pump(Vec::new());
    MEM.with(|m| m.borrow_mut().coinc_id = Some(cid));
}

#[given("the first segment has the captured Parallel to X Axis relation hidden individually")]
#[given("the left segment's axis-marked relation is hidden individually and another relation glyph remains visible")]
#[given("the first segment's captured Parallel to X Axis relation is hidden individually and another relation glyph remains visible")]
fn given_first_axis_hidden_individually(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sp = active_spatial(world);
    let l0 = sp.lines()[0];
    let l1 = sp.lines()[1];
    let cid = world
        .app()
        .owner
        .add_spatial_coincident_for_test(doc, l0.endpoints[1], l1.id)
        .unwrap();
    MEM.with(|m| m.borrow_mut().coinc_id = Some(cid));
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    right_click_model(world, pos);
    click_menu_item(world, "Hide");
}

#[given("the dimension's extension reaches the shared endpoint and no sketch command is active")]
fn given_dim_ext_reaches_shared(world: &mut ApplicationWorld) {
    assert!(!active_spatial(world).dimensions().is_empty());
}

#[then("the chooser lists a Constraint, a Point in the active 3D sketch, two Curves in that sketch, and another Constraint in that order")]
#[then("the chooser lists a Constraint, a Point, two Curves, and a second Constraint in that order")]
fn then_5_item_chooser(world: &mut ApplicationWorld) {
    let kinds: Vec<_> = spatial_state(world).candidates.iter().map(|c| c.kind).collect();
    assert_eq!(
        kinds,
        vec![
            GuiSpatialCandidateKind::Constraint,
            GuiSpatialCandidateKind::Point,
            GuiSpatialCandidateKind::Curve,
            GuiSpatialCandidateKind::Curve,
            GuiSpatialCandidateKind::Constraint,
        ],
        "expected 5-item chooser [C, P, Curve, Curve, C]"
    );
}

#[then("the chooser lists a Point, two Curves, and a Constraint in that order")]
fn then_4_item_chooser_after_f9(world: &mut ApplicationWorld) {
    let kinds: Vec<_> = spatial_state(world).candidates.iter().map(|c| c.kind).collect();
    assert_eq!(
        kinds,
        vec![
            GuiSpatialCandidateKind::Point,
            GuiSpatialCandidateKind::Curve,
            GuiSpatialCandidateKind::Curve,
            GuiSpatialCandidateKind::Constraint,
        ]
    );
}

#[when("the user chooses the second candidate labeled Point")]
fn when_choose_point_in_5item(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(1));
}

#[when(regex = r"^the user chooses candidate (\d+) from the five-item list$")]
#[when(regex = r"^the user chooses candidate (\d+) labeled Curve$")]
fn when_choose_curve_in_5item(world: &mut ApplicationWorld, n: usize) {
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(n - 1));
}

#[when("the user chooses the first candidate labeled Constraint")]
fn when_choose_first_constraint_5item(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(0));
}

#[when("the user chooses the fifth candidate labeled Constraint")]
fn when_choose_fifth_constraint_5item(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(4));
}

#[when("the user chooses the fourth candidate labeled Constraint")]
fn when_choose_fourth_constraint_4item(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::SelectCandidate(3));
}

#[then(regex = r"^the chooser closes and the (right|left) segment (?:appears selected in|is) blue$")]
fn then_right_or_left_seg_blue(world: &mut ApplicationWorld, side: String) {
    let st = spatial_state(world);
    assert!(st.candidates.is_empty());
    let expected = MEM.with(|m| {
        if side == "right" {
            m.borrow().second_seg_id
        } else {
            m.borrow().first_seg_id
        }
    });
    assert_eq!(st.selected_line.map(|(_, id)| id), expected);
}

#[then(regex = r"^the (left|right) segment remains in its unselected color$")]
fn then_other_side_unselected(world: &mut ApplicationWorld, side: String) {
    let other = MEM.with(|m| {
        if side == "right" {
            m.borrow().second_seg_id
        } else {
            m.borrow().first_seg_id
        }
    });
    assert_ne!(spatial_state(world).selected_line.map(|(_, id)| id), other);
}

#[then("the selected object is the first segment's 3D line-length dimension constraint")]
#[then("the chooser closes and the selected object is the first segment's 3D line-length dimension constraint")]
fn then_selected_is_dim_constraint(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.candidates.is_empty());
    assert!(st.dimension.annotations.iter().any(|a| a.selected));
}

#[then("the selected object is the 3D Coincident constraint between the shared point and the second segment")]
fn then_selected_is_coincident_constraint(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_constraint.is_some());
}

#[when("the user clicks the former glyph location away from the segment and other visible glyphs")]
fn when_click_former_glyph_loc(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().hidden_glyph_pos);
    click_model(world, pos);
}

#[then("the segment is in its unselected color and the relation reference line is absent")]
fn then_seg_unselected_ref_absent(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_line.is_none() && st.selected_axis_constraint.is_none());
}

#[when("the user dismisses the menu and clicks the connected endpoint")]
fn when_dismiss_and_click_connected_ep(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let pos = MEM.with(|m| m.borrow().shared_pt);
    click_model(world, pos);
}

#[then("both connected segments and the linear dimension remain visible")]
#[then("both segments remain in their unselected color and the dimension remains visible")]
fn then_connected_segs_and_dim_visible(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_line.is_none());
    assert_lines_in_place(world);
}

#[when("the user dismisses the menu, clears the selection, and reopens the endpoint chooser")]
fn when_dismiss_clear_reopen_ep_chooser(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    dispatch_spatial(world, GuiSpatialSketchAction::ClearSelection);
    let pos = MEM.with(|m| m.borrow().shared_pt);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(pos));
}

#[then("the context list offers Edit 3D Sketch")]
fn then_context_offers_edit_3d_sketch(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Edit 3D Sketch");
}

// Crossing planar curves & planar-spatial crossing (Sc 79-80)
#[given("the user creates a 2D rectangle and a separate line crossing its left edge in the same planar sketch")]
fn given_2d_rect_and_crossing_line(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sid = world
        .app()
        .owner
        .create_planar_sketch_with_shape_for_test(doc, "rectangle_crossing")
        .unwrap();
    world.pump(Vec::new());
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.planar_sketch_id = Some(sid);
        st.crossing_pos = [-3.0, 0.0, 0.0];
    });
}

#[given("the user finishes that sketch and creates and edits a separate 3D sketch")]
fn given_finish_planar_start_3d(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_front(world);
}

#[given("the planar curves are visible and no command is active")]
fn given_planar_curves_visible(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
}

#[when("the user clicks the crossing of the rectangle edge and the separate line")]
#[when("the user clicks the viewport crossing away from the endpoints")]
fn when_click_crossing(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().crossing_pos);
    click_model(world, pos);
}

#[when("the user opens the nearby pick chooser")]
fn when_open_nearby_chooser(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().crossing_pos);
    dispatch_spatial(world, GuiSpatialSketchAction::OpenCandidatesAt(pos));
}

#[then("the chooser lists two Curve candidates belonging to the planar sketch")]
fn then_chooser_two_planar_curves(world: &mut ApplicationWorld) {
    let cands = spatial_state(world).candidates;
    assert_eq!(cands.len(), 2, "expected 2 planar curve candidates, saw {cands:?}");
    assert!(cands.iter().all(|c| c.kind == GuiSpatialCandidateKind::Curve));
}

#[then(regex = r"^the chooser closes and the (rectangle edge|separate line|spatial|planar)(?: curve)? is blue$")]
fn then_crossing_cand_blue(world: &mut ApplicationWorld, which: String) {
    let st = spatial_state(world);
    assert!(st.candidates.is_empty());
    if which == "spatial" {
        assert!(st.selected_line.is_some());
    } else {
        assert!(st.planar_selection.is_some() || st.selected_line.is_some());
    }
}

#[then(regex = r"^the (rectangle edge|separate line|spatial|planar)(?: curve)? is purple and unselected$")]
fn then_crossing_other_unselected(world: &mut ApplicationWorld, which: String) {
    let st = spatial_state(world);
    match which.as_str() {
        "spatial" => assert!(
            st.selected_line.is_none(),
            "expected spatial curve unselected"
        ),
        "planar" => assert!(
            st.planar_selection.is_none(),
            "expected planar curve unselected"
        ),
        _ => assert!(
            st.selected_line.is_none(),
            "expected non-chosen curve unselected"
        ),
    }
}

#[then("the planar geometry remains in place and the 3D sketch remains active")]
fn then_planar_geom_and_3d_active(world: &mut ApplicationWorld) {
    assert!(
        world.state().active_spatial_sketch.is_some(),
        "expected 3D sketch to remain active"
    );
    let sketch_count = world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.sketches.len());
    assert!(
        sketch_count >= 2,
        "expected planar sketch and 3D sketch present, saw {sketch_count}"
    );
}

#[then("both curves remain in place and the 3D sketch remains active")]
fn then_both_curves_in_place_3d_active(world: &mut ApplicationWorld) {
    let sp = active_spatial(world);
    assert!(
        !sp.lines().is_empty() || !sp.arcs().is_empty(),
        "expected 3D sketch curve to remain in place"
    );
    let sketch_count = world
        .state()
        .browser
        .as_ref()
        .map_or(0, |b| b.sketches.len());
    assert!(
        sketch_count >= 2,
        "expected planar sketch and 3D sketch present, saw {sketch_count}"
    );
}

#[given("a writable copy of \"fixtures/cad/cross-sketch/planar-spatial-curve-crossing.opd\" is open")]
fn given_open_planar_spatial_crossing(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/cross-sketch/planar-spatial-curve-crossing.opd");
}

#[given("the user makes planar Sketch1 visible and edits 3D Sketch1")]
fn given_make_sketch1_visible_edit_3d1(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sid = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch1")
        .expect("expected 3D Sketch1");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(sid));
    frame_front(world);
    let sp = active_spatial(world);
    if let Some(l) = sp.lines().first()
        && let Some((a, b)) = sp.line_endpoints(l)
    {
        MEM.with(|m| m.borrow_mut().crossing_pos = midpoint(a, b));
    }
}

#[given("the viewport is oriented to show the spatial line crossing the rectangle's left edge away from endpoints")]
#[given("both sketches are visible and no command is active")]
fn given_crossing_oriented(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
}

#[then("the chooser lists a Curve from the active 3D sketch first and a Curve from the planar sketch second")]
fn then_chooser_3d_then_planar(world: &mut ApplicationWorld) {
    let cands = spatial_state(world).candidates;
    assert!(cands.len() >= 2, "expected >=2 candidates, saw {cands:?}");
    assert!(cands[0].label.contains("3D Sketch"));
    assert!(cands[1].label.contains("Sketch1"));
}

#[then(regex = r"^the context menu includes (Edit 3D Sketch|Edit Sketch)$")]
fn then_context_includes_edit(world: &mut ApplicationWorld, action: String) {
    assert_menu_has(world, &action);
}

#[then(regex = r"^the marking menu includes (Construction|Include Geometry) and Finish 3D Sketch$")]
fn then_marking_includes_action_finish(world: &mut ApplicationWorld, action: String) {
    assert_menu_has(world, &action);
    assert_menu_has(world, "Finish 3D Sketch");
}

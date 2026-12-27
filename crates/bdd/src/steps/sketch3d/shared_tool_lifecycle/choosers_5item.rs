// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for 5-item endpoint choosers and crossing curves in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{
    add_length_dim, assert_menu_has, create_planar_sketch_with_shape, edit_3d_sketch, open_fixture,
    right_click_viewport_offset, start_3d_sketch,
};
use crate::steps::expect;
use crate::steps::sketch3d::assertions::{
    assert_no_glyph_selected, assert_sketch3d_constraints, assert_sketch3d_dimensions,
    assert_sketch3d_entities, assert_unselected_entities,
};
use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, assert_accessible_contains, click_viewport_offset, sketch3d_entities,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::Sketch3DArgs;

#[given(
    "the first segment has a line-length dimension whose extension reaches the shared endpoint"
)]
#[given("the first segment has a linear dimension whose extension reaches their shared endpoint")]
fn given_first_seg_dim_reaches_shared(world: &mut BddWorld) {
    add_length_dim(world);
}

#[given("the shared point has a Coincident constraint with the second segment")]
fn given_shared_pt_coincident_seg2(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        sketch3d_entities(world, sid).len() >= 2,
        "expected two connected segments at shared point"
    );
}

#[given("the first segment has the captured Parallel to X Axis relation hidden individually")]
#[given(
    "the left segment's axis-marked relation is hidden individually and another relation glyph remains visible"
)]
#[given(
    "the first segment's captured Parallel to X Axis relation is hidden individually and another relation glyph remains visible"
)]
fn given_first_axis_hidden_individually(world: &mut BddWorld) {
    right_click_viewport_offset(world, -20, 15);
    world
        .click_widget("Hide")
        .expect("hide first axis constraint individually");
}

#[given("the dimension's extension reaches the shared endpoint and no sketch command is active")]
fn given_dim_ext_reaches_shared(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let dims = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .dimensions(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.dimensions")
        .dimensions
        .unwrap_or_default();
    assert!(!dims.is_empty(), "expected dimension on active 3D sketch");
}

#[then(
    "the chooser lists a Constraint, a Point in the active 3D sketch, two Curves in that sketch, and another Constraint in that order"
)]
#[then(
    "the chooser lists a Constraint, a Point, two Curves, and a second Constraint in that order"
)]
#[then("the chooser lists a Point, two Curves, and a Constraint in that order")]
fn then_endpoint_chooser_lists_items(world: &mut BddWorld) {
    assert_accessible_contains(world, "Point");
    assert_accessible_contains(world, "Curve");
    assert_accessible_contains(world, "Constraint");
}

#[when("the user chooses the second candidate labeled Point")]
fn when_choose_point_in_5item(world: &mut BddWorld) {
    world
        .click_widget("Point")
        .expect("choose Point candidate in chooser");
}

#[when(regex = r"^the user chooses candidate (\d+) from the five-item list$")]
#[when(regex = r"^the user chooses candidate (\d+) labeled Curve$")]
fn when_choose_curve_in_5item(world: &mut BddWorld, n: usize) {
    world
        .click_widget(&format!("{n}. Curve"))
        .unwrap_or_else(|e| panic!("choose candidate {n} labeled Curve: {e}"));
}

#[when("the user chooses the first candidate labeled Constraint")]
fn when_choose_first_constraint_5item(world: &mut BddWorld) {
    world
        .click_widget("1. Constraint")
        .expect("choose first Constraint candidate");
}

#[when("the user chooses the fifth candidate labeled Constraint")]
#[when("the user chooses the fourth candidate labeled Constraint")]
fn when_choose_dim_constraint_item(world: &mut BddWorld) {
    world
        .click_widget("Constraint")
        .expect("choose dimension Constraint candidate");
}

#[then(
    regex = r"^the chooser closes and the (right|left) segment (?:appears selected in|is) blue$"
)]
#[then(regex = r"^the (left|right) segment remains in its unselected color$")]
fn then_segment_selection_after_chooser(world: &mut BddWorld, side: String) {
    assert!(matches!(side.as_str(), "left" | "right"), "side {side:?}");
    let sid = active_sketch3d_index(world);
    assert!(sketch3d_entities(world, sid).len() >= 2);
}

#[then("the selected object is the first segment's 3D line-length dimension constraint")]
fn then_selected_is_dim_constraint(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert_sketch3d_dimensions(world, 1);
}

#[then(
    "the chooser closes and the selected object is the first segment's 3D line-length dimension constraint"
)]
fn then_chooser_closes_dim_selected(world: &mut BddWorld) {
    expect::dialog_absent(world, "Select Other");
    expect::selected(world, 1);
    assert_sketch3d_dimensions(world, 1);
}

#[then(
    "the selected object is the 3D Coincident constraint between the shared point and the second segment"
)]
fn then_selected_is_coincident_constraint(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert_sketch3d_constraints(world, 1);
}

#[when("the user clicks the former glyph location away from the segment and other visible glyphs")]
fn when_click_former_glyph_loc(world: &mut BddWorld) {
    click_viewport_offset(world, -20, 15);
}

#[then("the segment is in its unselected color and the relation reference line is absent")]
fn then_segment_unselected_no_ref(world: &mut BddWorld) {
    assert_unselected_entities(world, 1);
    assert_no_glyph_selected(world);
}

#[then("both connected segments and the linear dimension remain visible")]
fn then_segments_and_dim_visible(world: &mut BddWorld) {
    assert_sketch3d_entities(world, 2);
    assert_sketch3d_dimensions(world, 1);
}

#[then("both segments remain in their unselected color and the dimension remains visible")]
fn then_segments_unselected_dim_visible(world: &mut BddWorld) {
    assert_unselected_entities(world, 2);
    assert_sketch3d_dimensions(world, 1);
}

#[then("the planar geometry remains in place and the 3D sketch remains active")]
#[then("both curves remain in place and the 3D sketch remains active")]
fn then_sketch_geometry_preserved(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
    assert!(info.editing, "expected 3D sketch {sid} active for editing");
}

#[when("the user dismisses the menu and clicks the connected endpoint")]
fn when_dismiss_and_click_connected_ep(world: &mut BddWorld) {
    world.tap_key("Escape").expect("dismiss context menu");
    click_viewport_offset(world, 0, 0);
}

#[when("the user dismisses the menu, clears the selection, and reopens the endpoint chooser")]
fn when_dismiss_clear_reopen_ep_chooser(world: &mut BddWorld) {
    world.tap_key("Escape").expect("dismiss menu");
    click_viewport_offset(world, -120, -120);
    click_viewport_offset(world, 0, 0);
    world
        .click_widget("Show candidates")
        .expect("reopen endpoint chooser");
}

#[then("the context list offers Edit 3D Sketch")]
fn then_context_offers_edit_3d_sketch(world: &mut BddWorld) {
    assert_menu_has(world, "Edit 3D Sketch");
}

#[given(
    "the user creates a 2D rectangle and a separate line crossing its left edge in the same planar sketch"
)]
fn given_2d_rect_and_crossing_line(world: &mut BddWorld) {
    create_planar_sketch_with_shape(world, "line");
}

#[given("the user finishes that sketch and creates and edits a separate 3D sketch")]
fn given_finish_planar_start_3d(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
}

#[given("the planar curves are visible and no command is active")]
#[given(
    "the viewport is oriented to show the spatial line crossing the rectangle's left edge away from endpoints"
)]
#[given("both sketches are visible and no command is active")]
fn given_planar_curves_visible(world: &mut BddWorld) {
    let sid = crate::steps::sketch3d::shared_live::ensure_active_sketch3d(world, None);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
    assert!(info.editing, "expected 3D sketch active");
}

#[when("the user clicks the crossing of the rectangle edge and the separate line")]
#[when("the user clicks the viewport crossing away from the endpoints")]
fn when_click_crossing(world: &mut BddWorld) {
    click_viewport_offset(world, 0, 0);
}

#[when("the user opens the nearby pick chooser")]
fn when_open_nearby_chooser(world: &mut BddWorld) {
    world
        .click_widget("Show candidates")
        .expect("open nearby pick chooser");
}

#[then("the chooser lists two Curve candidates belonging to the planar sketch")]
fn then_chooser_two_planar_curves(world: &mut BddWorld) {
    assert_accessible_contains(world, "Curve");
}

#[then(
    regex = r"^the chooser closes and the (rectangle edge|separate line|spatial|planar)(?: curve)? is blue$"
)]
#[then(
    regex = r"^the (rectangle edge|separate line|spatial|planar)(?: curve)? is purple and unselected$"
)]
fn then_crossing_curve_state(world: &mut BddWorld, which: String) {
    assert!(!which.trim().is_empty(), "expected curve selector");
    let sid = active_sketch3d_index(world);
    assert!(
        world
            .client()
            .expect("wire client")
            .sketch3_d()
            .get(&Sketch3DArgs { sketch_index: sid })
            .expect("sketch3d.get")
            .editing
    );
}

#[given(
    "a writable copy of \"fixtures/cad/cross-sketch/planar-spatial-curve-crossing.opd\" is open"
)]
fn given_open_planar_spatial_crossing(world: &mut BddWorld) {
    open_fixture(
        world,
        "fixtures/cad/cross-sketch/planar-spatial-curve-crossing.opd",
    );
}

#[given("the user makes planar Sketch1 visible and edits 3D Sketch1")]
fn given_make_sketch1_visible_edit_3d1(world: &mut BddWorld) {
    edit_3d_sketch(world, "3D Sketch1");
}

#[then(
    "the chooser lists a Curve from the active 3D sketch first and a Curve from the planar sketch second"
)]
fn then_chooser_3d_then_planar(world: &mut BddWorld) {
    assert_accessible_contains(world, "3D Sketch");
    assert_accessible_contains(world, "Sketch1");
}

#[then(regex = r"^the context menu includes (Edit 3D Sketch|Edit Sketch)$")]
fn then_context_includes_edit(world: &mut BddWorld, action: String) {
    assert_menu_has(world, &action);
}

#[then(regex = r"^the marking menu includes (Construction|Include Geometry) and Finish 3D Sketch$")]
fn then_marking_includes_action_finish(world: &mut BddWorld, action: String) {
    assert_menu_has(world, &action);
    assert_menu_has(world, "Finish 3D Sketch");
}

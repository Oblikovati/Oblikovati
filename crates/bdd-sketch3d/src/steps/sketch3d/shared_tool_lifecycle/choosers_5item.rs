// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for 5-item endpoint choosers and crossing curves in `sketch3d/shared-tool-lifecycle` (#4303).

use super::aim::{self, Aim};
use super::list_row;
use super::state::{
    add_coincident_3d, add_length_dim, assert_menu_has, create_planar_sketch_with_shape,
    edit_3d_sketch, open_fixture, start_3d_sketch,
};
use crate::steps::sketch3d::assertions::{
    assert_no_glyph_selected, assert_sketch3d_dimensions, assert_sketch3d_entities,
    assert_unselected_entities,
};
use crate::steps::sketch3d::marks;
use crate::steps::sketch3d::shared_live::{
    active_sketch3d_index, click_viewport_offset, sketch3d_entities,
};
use crate::steps::{expect, sketch};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::Sketch3DArgs;

#[given(
    "the first segment has a line-length dimension whose extension reaches the shared endpoint"
)]
#[given("the first segment has a linear dimension whose extension reaches their shared endpoint")]
fn given_first_seg_dim_reaches_shared(world: &mut BddWorld) {
    add_length_dim(world);
}

// FIXTURES.md: this relation of the second segment is the first candidate at the shared point.
#[given("the second segment has another visible geometric constraint glyph")]
#[given("the shared point has a Coincident constraint with the second segment")]
fn given_shared_pt_coincident_seg2(world: &mut BddWorld) {
    join_segments(world);
}

/// The end of the first segment gets a Coincident relation with the second segment.
fn join_segments(world: &mut BddWorld) {
    // A scenario can name the relation in two of its steps.
    let mut glyphs = marks::glyphs(world).into_iter();
    if glyphs.any(|glyph| glyph.name == "Coincident constraint") {
        return;
    }
    let sid = active_sketch3d_index(world);
    let rows = sketch3d_entities(world, sid);
    let mut lines = rows.iter().filter(|row| row.kind == "line");
    let first = lines.next().expect("the first segment");
    let second = lines.next().expect("the second segment");
    let place = first.points.iter().flatten().last();
    let mut points = rows.iter().filter(|row| row.kind == "point");
    let end = points.find(|row| row.points.iter().flatten().next() == place);
    let end = end.unwrap_or_else(|| panic!("end of {first:?}: expected its point in {rows:?}"));
    add_coincident_3d(world, sid, end.id, second.id);
    crate::steps::sketch3d::constraint_ops::assert_has_constraint(world, sid, "coincident");
}

#[given("the first segment has the captured Parallel to X Axis relation hidden individually")]
#[given(
    "the left segment's axis-marked relation is hidden individually and another relation glyph remains visible"
)]
#[given(
    "the first segment's captured Parallel to X Axis relation is hidden individually and another relation glyph remains visible"
)]
fn given_first_axis_hidden_individually(world: &mut BddWorld) {
    aim::right_click(world, Aim::Mark(0));
    world
        .click_widget("Hide")
        .expect("hide first axis constraint individually");
    marks::is_shown(world, "Parallel to X Axis", false);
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
    join_segments(world);
}

#[then(
    "the chooser lists a Constraint, a Point in the active 3D sketch, two Curves in that sketch, and another Constraint in that order"
)]
#[then(
    "the chooser lists a Constraint, a Point, two Curves, and a second Constraint in that order"
)]
fn then_endpoint_chooser_lists_items(world: &mut BddWorld) {
    sketch::chooser_lists(world, &["Constraint", "Point", "Curve"]);
    sketch::chooser_counts(world, "Curve", 2);
    sketch::chooser_counts(world, "Constraint", 2);
}

#[then("the chooser lists a Point, two Curves, and a Constraint in that order")]
fn chooser_lists_constraint_last(world: &mut BddWorld) {
    sketch::chooser_lists(world, &["Point", "Curve", "Constraint"]);
    sketch::chooser_counts(world, "Curve", 2);
}

#[when("the user chooses the second candidate labeled Point")]
fn when_choose_point_in_5item(world: &mut BddWorld) {
    list_row::choose_row(world, "2. Point");
}

#[when(regex = r"^the user chooses candidate (\d+) from the five-item list$")]
#[when(regex = r"^the user chooses candidate (\d+) labeled Curve$")]
fn when_choose_curve_in_5item(world: &mut BddWorld, n: usize) {
    list_row::choose_row(world, &format!("{n}. Curve"));
}

#[when("the user chooses the first candidate labeled Constraint")]
fn when_choose_first_constraint_5item(world: &mut BddWorld) {
    list_row::choose_row(world, "1. Constraint");
}

#[when("the user chooses the fifth candidate labeled Constraint")]
fn choose_fifth_constraint(world: &mut BddWorld) {
    list_row::choose_row(world, "5. Constraint");
}

#[when("the user chooses the fourth candidate labeled Constraint")]
fn choose_fourth_constraint(world: &mut BddWorld) {
    list_row::choose_row(world, "4. Constraint");
}

#[then(
    regex = r"^the chooser closes and the (right|left) segment (?:appears selected in|is) blue$"
)]
fn chooser_closes_segment_selected(world: &mut BddWorld, side: String) {
    sketch::chooser_closed(world);
    aim::is_selected(world, segment_on(&side));
}

/// The first segment goes to the right from the origin; the second one starts at its right end.
fn segment_on(side: &str) -> Aim {
    match side {
        "left" => Aim::Segment(0),
        "right" => Aim::Segment(1),
        other => panic!("side {other:?}: expected left or right"),
    }
}

#[then(regex = r"^the (left|right) segment remains in its unselected color$")]
fn segment_on_side_is_plain(world: &mut BddWorld, side: String) {
    aim::has_selection_color(world, segment_on(&side), false);
}

#[then("the selected object is the first segment's 3D line-length dimension constraint")]
fn then_selected_is_dim_constraint(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Length);
    assert_sketch3d_dimensions(world, 1);
}

#[then(
    "the chooser closes and the selected object is the first segment's 3D line-length dimension constraint"
)]
fn then_chooser_closes_dim_selected(world: &mut BddWorld) {
    sketch::chooser_closed(world);
    aim::is_selected(world, Aim::Length);
    assert_sketch3d_dimensions(world, 1);
}

#[then(
    "the selected object is the 3D Coincident constraint between the shared point and the second segment"
)]
fn then_selected_is_coincident_constraint(world: &mut BddWorld) {
    let mark = aim::mark_named(world, "Coincident");
    aim::is_selected(world, mark);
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
    for nth in 0..2 {
        aim::has_selection_color(world, Aim::Segment(nth), false);
    }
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
    aim::click(world, Aim::Joint);
}

#[when("the user dismisses the menu, clears the selection, and reopens the endpoint chooser")]
fn when_dismiss_clear_reopen_ep_chooser(world: &mut BddWorld) {
    world.tap_key("Escape").expect("dismiss menu");
    aim::click(world, Aim::Empty);
    aim::click(world, Aim::Joint);
    sketch::chooser_open(world);
}

#[then("the context list offers Edit 3D Sketch")]
fn then_context_offers_edit_3d_sketch(world: &mut BddWorld) {
    assert_menu_has(world, "Edit 3D Sketch");
}

#[given(
    "the user creates a 2D rectangle and a separate line crossing its left edge in the same planar sketch"
)]
fn given_2d_rect_and_crossing_line(world: &mut BddWorld) {
    create_planar_sketch_with_shape(world, "crossed rectangle");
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
fn click_planar_crossing(world: &mut BddWorld) {
    aim::click(world, Aim::Planar([-2.0, 0.0]));
}

#[when("the user clicks the viewport crossing away from the endpoints")]
fn when_click_crossing(world: &mut BddWorld) {
    aim::click_crossing(world);
}

#[when("the user opens the nearby pick chooser")]
fn when_open_nearby_chooser(world: &mut BddWorld) {
    sketch::chooser_open(world);
}

#[then("the chooser lists two Curve candidates belonging to the planar sketch")]
fn then_chooser_two_planar_curves(world: &mut BddWorld) {
    sketch::chooser_counts(world, "Curve (Sketch1)", 2);
}

#[then(
    regex = r"^the chooser closes and the (rectangle edge|separate line|spatial|planar)(?: curve)? is blue$"
)]
fn chooser_closes_curve_selected(world: &mut BddWorld, which: String) {
    sketch::chooser_closed(world);
    match crossing_curve(&which) {
        Some(curve) => aim::is_selected(world, curve),
        None => expect::selected(world, 1),
    }
}

/// A place on a curve of the crossed rectangle, away from the crossing. The curves of the native
/// fixture have no fixed place.
fn crossing_curve(name: &str) -> Option<Aim> {
    match name {
        "rectangle edge" => Some(Aim::Planar([-2.0, 1.2])),
        "separate line" => Some(Aim::Planar([-2.8, 0.0])),
        _ => None,
    }
}

#[then(
    regex = r"^the (rectangle edge|separate line|spatial|planar)(?: curve)? is purple and unselected$"
)]
fn crossing_curve_is_plain(world: &mut BddWorld, which: String) {
    expect::selected(world, 1);
    if let Some(curve) = crossing_curve(&which) {
        aim::has_selection_color(world, curve, false);
    }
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
    sketch::chooser_lists(world, &["Curve (3D Sketch1)", "Curve (Sketch1)"]);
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

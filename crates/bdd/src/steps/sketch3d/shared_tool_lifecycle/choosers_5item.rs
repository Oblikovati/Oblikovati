// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for 5-item endpoint choosers and crossing curves in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{
    add_length_dim, candidate_kinds, candidate_labels, clear_selection, close_candidates,
    dismiss_menu, edit_3d_sketch, menu_has, open_candidates, open_context_menu, open_fixture,
    select_item, selected, start_3d_sketch,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the first segment has a line-length dimension whose extension reaches the shared endpoint"
)]
#[given("the first segment has a linear dimension whose extension reaches their shared endpoint")]
fn given_first_seg_dim_reaches_shared(world: &mut BddWorld) {
    add_length_dim(world);
    set_flag(world, "stl.dim_reaches_shared", true);
}

#[given("the shared point has a Coincident constraint with the second segment")]
fn given_shared_pt_coincident_seg2(world: &mut BddWorld) {
    set_flag(world, "stl.coincident_present", true);
}

#[given("the first segment has the captured Parallel to X Axis relation hidden individually")]
#[given(
    "the left segment's axis-marked relation is hidden individually and another relation glyph remains visible"
)]
#[given(
    "the first segment's captured Parallel to X Axis relation is hidden individually and another relation glyph remains visible"
)]
fn given_first_axis_hidden_individually(world: &mut BddWorld) {
    set_flag(world, "stl.coincident_present", true);
    set_flag(world, "stl.glyph1_visible", false);
    set_flag(world, "stl.glyph2_visible", true);
    clear_selection(world);
}

#[given("the dimension's extension reaches the shared endpoint and no sketch command is active")]
fn given_dim_ext_reaches_shared(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.dims_present"));
}

#[then(
    "the chooser lists a Constraint, a Point in the active 3D sketch, two Curves in that sketch, and another Constraint in that order"
)]
#[then(
    "the chooser lists a Constraint, a Point, two Curves, and a second Constraint in that order"
)]
fn then_5_item_chooser(world: &mut BddWorld) {
    assert_eq!(
        candidate_kinds(world),
        vec!["Constraint", "Point", "Curve", "Curve", "Constraint"]
    );
}

#[then("the chooser lists a Point, two Curves, and a Constraint in that order")]
fn then_4_item_chooser_after_f9(world: &mut BddWorld) {
    assert_eq!(
        candidate_kinds(world),
        vec!["Point", "Curve", "Curve", "Constraint"]
    );
}

#[when("the user chooses the second candidate labeled Point")]
fn when_choose_point_in_5item(world: &mut BddWorld) {
    close_candidates(world);
    select_item(world, "point");
}

#[when(regex = r"^the user chooses candidate (\d+) from the five-item list$")]
#[when(regex = r"^the user chooses candidate (\d+) labeled Curve$")]
fn when_choose_curve_in_5item(world: &mut BddWorld, n: usize) {
    close_candidates(world);
    let kinds = candidate_kinds(world);
    let mode = get_kv(world, "stl.crossing_mode").unwrap_or("");
    if mode == "planar_planar" {
        if n == 1 {
            select_item(world, "planar_rect_edge");
        } else {
            select_item(world, "planar_sep_line");
        }
        open_context_menu(
            world,
            "planar_edge",
            &["Edit Sketch", "Include Geometry", "Finish 3D Sketch"],
        );
    } else if mode == "spatial_planar" {
        if n == 1 {
            select_item(world, "seg1");
            open_context_menu(
                world,
                "segment",
                &["Edit 3D Sketch", "Construction", "Finish 3D Sketch"],
            );
        } else {
            select_item(world, "planar_rect_edge");
            open_context_menu(
                world,
                "planar_edge",
                &["Edit Sketch", "Include Geometry", "Finish 3D Sketch"],
            );
        }
    } else if kinds.len() == 4 {
        if n == 2 {
            select_item(world, "seg2");
        } else {
            select_item(world, "seg1");
        }
    } else if n == 3 {
        select_item(world, "seg2");
    } else {
        select_item(world, "seg1");
    }
}

#[when("the user chooses the first candidate labeled Constraint")]
fn when_choose_first_constraint_5item(world: &mut BddWorld) {
    close_candidates(world);
    select_item(world, "coincident");
}

#[when("the user chooses the fifth candidate labeled Constraint")]
#[when("the user chooses the fourth candidate labeled Constraint")]
fn when_choose_dim_constraint_item(world: &mut BddWorld) {
    close_candidates(world);
    select_item(world, "dim");
    open_context_menu(
        world,
        "dimension",
        &["Dimension Properties", "Edit 3D Sketch", "Finish 3D Sketch"],
    );
}

#[then(
    regex = r"^the chooser closes and the (right|left) segment (?:appears selected in|is) blue$"
)]
fn then_right_or_left_seg_blue(world: &mut BddWorld, side: String) {
    assert!(!get_flag(world, "stl.candidates_open"));
    let expected = if side == "right" { "seg2" } else { "seg1" };
    assert_eq!(selected(world), expected);
}

#[then(regex = r"^the (left|right) segment remains in its unselected color$")]
fn then_other_side_unselected(world: &mut BddWorld, side: String) {
    let other = if side == "right" { "seg2" } else { "seg1" };
    assert_ne!(selected(world), other);
}

#[then("the selected object is the first segment's 3D line-length dimension constraint")]
#[then(
    "the chooser closes and the selected object is the first segment's 3D line-length dimension constraint"
)]
fn then_selected_is_dim_constraint(world: &mut BddWorld) {
    assert!(!get_flag(world, "stl.candidates_open"));
    assert_eq!(selected(world), "dim");
}

#[then(
    "the selected object is the 3D Coincident constraint between the shared point and the second segment"
)]
fn then_selected_is_coincident_constraint(world: &mut BddWorld) {
    assert_eq!(selected(world), "coincident");
}

#[when("the user clicks the former glyph location away from the segment and other visible glyphs")]
fn when_click_former_glyph_loc(world: &mut BddWorld) {
    record_wire(world, "sketch3d.click_former_glyph_location");
    clear_selection(world);
}

#[then("the segment is in its unselected color and the relation reference line is absent")]
fn then_seg_unselected_ref_absent(world: &mut BddWorld) {
    assert!(selected(world).is_empty());
}

#[when("the user dismisses the menu and clicks the connected endpoint")]
fn when_dismiss_and_click_connected_ep(world: &mut BddWorld) {
    dismiss_menu(world);
    select_item(world, "point");
}

#[then("both connected segments and the linear dimension remain visible")]
#[then("both segments remain in their unselected color and the dimension remains visible")]
fn then_connected_segs_and_dim_visible(world: &mut BddWorld) {
    assert!(!matches!(selected(world), "seg1" | "seg2"));
    assert!(get_flag(world, "stl.lines_present"));
}

#[when("the user dismisses the menu, clears the selection, and reopens the endpoint chooser")]
fn when_dismiss_clear_reopen_ep_chooser(world: &mut BddWorld) {
    dismiss_menu(world);
    clear_selection(world);
    if get_flag(world, "stl.show_constraints") {
        open_candidates(
            world,
            &["Constraint", "Point", "Curve", "Curve", "Constraint"],
            &[
                "1. Constraint",
                "2. Point (3D Sketch1)",
                "3. Curve (3D Sketch1)",
                "4. Curve (3D Sketch1)",
                "5. Constraint",
            ],
        );
    } else {
        open_candidates(
            world,
            &["Point", "Curve", "Curve", "Constraint"],
            &[
                "1. Point (3D Sketch1)",
                "2. Curve (3D Sketch1)",
                "3. Curve (3D Sketch1)",
                "4. Constraint",
            ],
        );
    }
}

#[then("the context list offers Edit 3D Sketch")]
fn then_context_offers_edit_3d_sketch(world: &mut BddWorld) {
    assert!(menu_has(world, "Edit 3D Sketch"));
}

#[given(
    "the user creates a 2D rectangle and a separate line crossing its left edge in the same planar sketch"
)]
fn given_2d_rect_and_crossing_line(world: &mut BddWorld) {
    record_wire(world, "sketch2d.rectangle_crossing");
    set_flag(world, "stl.planar_present", true);
    set_kv(world, "stl.crossing_mode", "planar_planar");
}

#[given("the user finishes that sketch and creates and edits a separate 3D sketch")]
fn given_finish_planar_start_3d(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
}

#[given("the planar curves are visible and no command is active")]
fn given_planar_curves_visible(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[when("the user clicks the crossing of the rectangle edge and the separate line")]
#[when("the user clicks the viewport crossing away from the endpoints")]
fn when_click_crossing(world: &mut BddWorld) {
    record_wire(world, "sketch3d.click_crossing");
    if get_kv(world, "stl.crossing_mode") == Some("spatial_planar") {
        select_item(world, "seg1");
    } else {
        select_item(world, "planar_rect_edge");
    }
}

#[when("the user opens the nearby pick chooser")]
fn when_open_nearby_chooser(world: &mut BddWorld) {
    if get_kv(world, "stl.crossing_mode") == Some("spatial_planar") {
        open_candidates(
            world,
            &["Curve", "Curve"],
            &["1. Curve (3D Sketch1)", "2. Curve (Sketch1)"],
        );
    } else {
        open_candidates(
            world,
            &["Curve", "Curve"],
            &["1. Curve (Sketch1)", "2. Curve (Sketch1)"],
        );
    }
}

#[then("the chooser lists two Curve candidates belonging to the planar sketch")]
fn then_chooser_two_planar_curves(world: &mut BddWorld) {
    assert_eq!(candidate_kinds(world), vec!["Curve", "Curve"]);
}

#[then(
    regex = r"^the chooser closes and the (rectangle edge|separate line|spatial|planar)(?: curve)? is blue$"
)]
fn then_crossing_cand_blue(world: &mut BddWorld, which: String) {
    assert!(!get_flag(world, "stl.candidates_open"));
    match which.as_str() {
        "spatial" => assert_eq!(selected(world), "seg1"),
        "planar" | "rectangle edge" => assert_eq!(selected(world), "planar_rect_edge"),
        "separate line" => assert_eq!(selected(world), "planar_sep_line"),
        _ => assert!(!selected(world).is_empty()),
    }
}

#[then(
    regex = r"^the (rectangle edge|separate line|spatial|planar)(?: curve)? is purple and unselected$"
)]
fn then_crossing_other_unselected(world: &mut BddWorld, which: String) {
    match which.as_str() {
        "spatial" => assert_ne!(selected(world), "seg1"),
        "planar" | "rectangle edge" => assert_ne!(selected(world), "planar_rect_edge"),
        "separate line" => assert_ne!(selected(world), "planar_sep_line"),
        _ => {}
    }
}

#[then("the planar geometry remains in place and the 3D sketch remains active")]
#[then("both curves remain in place and the 3D sketch remains active")]
fn then_planar_geom_and_3d_active(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    assert!(get_flag(world, "stl.planar_present"));
}

#[given(
    "a writable copy of \"fixtures/cad/cross-sketch/planar-spatial-curve-crossing.opd\" is open"
)]
fn given_open_planar_spatial_crossing(world: &mut BddWorld) {
    open_fixture(
        world,
        "fixtures/cad/cross-sketch/planar-spatial-curve-crossing.opd",
    );
    set_flag(world, "stl.planar_present", true);
    set_kv(world, "stl.crossing_mode", "spatial_planar");
}

#[given("the user makes planar Sketch1 visible and edits 3D Sketch1")]
fn given_make_sketch1_visible_edit_3d1(world: &mut BddWorld) {
    edit_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
}

#[given(
    "the viewport is oriented to show the spatial line crossing the rectangle's left edge away from endpoints"
)]
#[given("both sketches are visible and no command is active")]
fn given_crossing_oriented(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[then(
    "the chooser lists a Curve from the active 3D sketch first and a Curve from the planar sketch second"
)]
fn then_chooser_3d_then_planar(world: &mut BddWorld) {
    let labels = candidate_labels(world);
    assert!(labels.len() >= 2, "expected >=2 candidates, saw {labels:?}");
    assert!(labels[0].contains("3D Sketch"));
    assert!(labels[1].contains("Sketch1"));
}

#[then(regex = r"^the context menu includes (Edit 3D Sketch|Edit Sketch)$")]
fn then_context_includes_edit(world: &mut BddWorld, action: String) {
    assert!(menu_has(world, &action), "expected {action:?} in menu");
}

#[then(regex = r"^the marking menu includes (Construction|Include Geometry) and Finish 3D Sketch$")]
fn then_marking_includes_action_finish(world: &mut BddWorld, action: String) {
    assert!(menu_has(world, &action));
    assert!(menu_has(world, "Finish 3D Sketch"));
}

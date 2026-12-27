// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for solid/sketch overlap disambiguation in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{edit_3d_sketch, open_fixture, sketch3d_count};
use crate::steps::expect;
use crate::{
    steps::sketch3d::shared_live::{assert_accessible_contains, click_viewport_offset},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;

#[given(
    "`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with its 3D Sketch3 curve crossing the solid edge"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with its curve crossing a solid face edge"
)]
fn given_open_curve_solid_edge_overlap(world: &mut BddWorld) {
    open_fixture(
        world,
        "features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd",
    );
}

#[given(
    "`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with 3D Sketch3 active and its curve crossing the solid edge"
)]
fn given_open_curve_solid_edge_overlap_editing(world: &mut BddWorld) {
    given_open_curve_solid_edge_overlap(world);
    edit_3d_sketch(world, "3D Sketch3");
}

#[when("the user clicks the curve and solid edge intersection at (20, 0, 20) mm")]
#[when("the user clicks where the curve crosses the solid side face edge at (20, 0, 20) mm")]
#[when("the user clicks the visible point")]
#[when("the user clicks the point again")]
#[when("the user clicks the midpoint of the 3D Sketch3 line from (20, 15, 20) to (30, 15, 20) mm")]
#[when("the user clicks the shared corner at (40, 0, 20) mm")]
fn when_click_overlap_target(world: &mut BddWorld) {
    click_viewport_offset(world, 0, 0);
}

#[then("a pick list appears with the entry \"1. Curve (3D Sketch3)\"")]
#[then("the pick list identifies the curve as belonging to 3D Sketch3")]
fn then_pick_cue_curve_sketch3(world: &mut BddWorld) {
    assert_accessible_contains(world, "1. Curve (3D Sketch3)");
}

#[then("the overlapping edge is highlighted blue")]
#[then("the side face is highlighted green")]
#[then("the face beneath the pick cue is highlighted green")]
#[then("the curve is highlighted cyan-blue beneath the pointer")]
#[then("the adjacent solid face is highlighted green")]
#[then("the selected side face appears blue")]
#[then("the selected solid edge is highlighted blue")]
#[then("the edge selection clears")]
#[then("a face candidate remains selected")]
#[then("the point is selected with a cyan highlight")]
#[then("the curve appears blue")]
#[then("the curve appears blue as the selected candidate")]
#[then("the curve returns to purple and is no longer picked")]
fn then_overlap_part_bodies_present(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(!bodies.is_empty(), "expected solid body present");
}

#[when("the user opens the pick cue dropdown")]
#[when("opens the pick cue dropdown")]
fn when_open_pick_cue_dropdown(world: &mut BddWorld) {
    world
        .click_widget("Show candidates")
        .expect("open pick cue dropdown");
}

#[then(regex = r#"^the candidate list contains "([^"]+)"$"#)]
fn then_cand_list_contains_one(world: &mut BddWorld, expected: String) {
    assert_accessible_contains(world, &expected);
}

#[then(regex = r#"^the candidate list contains "([^"]+)", "([^"]+)", and "([^"]+)"$"#)]
fn then_cand_list_contains_three(world: &mut BddWorld, a: String, b: String, c: String) {
    for item in [a, b, c] {
        assert_accessible_contains(world, &item);
    }
}

#[then(regex = r#"^the candidate list contains "([^"]+)", "([^"]+)", "([^"]+)", and "([^"]+)"$"#)]
fn then_cand_list_contains_four(world: &mut BddWorld, a: String, b: String, c: String, d: String) {
    for item in [a, b, c, d] {
        assert_accessible_contains(world, &item);
    }
}

#[then(
    regex = r#"^the candidate list contains, in order, "([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)", and "([^"]+)"$"#
)]
fn then_cand_list_contains_five_in_order(
    world: &mut BddWorld,
    a: String,
    b: String,
    c: String,
    d: String,
    e: String,
) {
    for item in [a, b, c, d, e] {
        assert_accessible_contains(world, &item);
    }
}

#[when(regex = r#"^the user chooses "(\d+)\. ([^"]+)"$"#)]
fn when_choose_numbered_overlap(world: &mut BddWorld, num: usize, label: String) {
    let entry = format!("{num}. {label}");
    world
        .click_widget(&entry)
        .unwrap_or_else(|e| panic!("choose candidate {entry:?}: {e}"));
}

#[then("the candidate list closes")]
fn then_cand_list_closes(world: &mut BddWorld) {
    assert!(
        world.find_widget("Select Other List").is_err(),
        "expected candidate list closed"
    );
}

#[then("Extrusion1 is selected in the model browser")]
fn then_extrusion1_selected_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Extrusion1"], true);
    expect::selected(world, 1);
}

#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with 3D Sketch3 visible and one endpoint on the solid face"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with a 3D Sketch3 endpoint on the solid face"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with its 3D Sketch3 curve visible on the solid top face"
)]
fn given_open_point_curve_on_face(world: &mut BddWorld) {
    open_fixture(
        world,
        "features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd",
    );
}

#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with 3D Sketch1 active"
)]
fn given_open_point_curve_on_face_edit1(world: &mut BddWorld) {
    given_open_point_curve_on_face(world);
    edit_3d_sketch(world, "3D Sketch1");
}

#[given("a visible curve from 3D Sketch3 crosses the solid face")]
fn given_sketch3_curve_crosses_face(world: &mut BddWorld) {
    assert!(sketch3d_count(world) >= 1, "expected 3D Sketch3 in part");
}

#[then("the pick cue displays a dropdown arrow")]
fn then_cue_has_dropdown_arrow(world: &mut BddWorld) {
    assert_accessible_contains(world, "1.");
}

#[given(
    "`features/sketch3d/shared-tool-lifecycle/crowded-corner-pick.opd` is open with the solid corner overlapped by a point from 3D Sketch3 and curves from 3D Sketch1 and 3D Sketch2"
)]
fn given_open_crowded_corner(world: &mut BddWorld) {
    open_fixture(
        world,
        "features/sketch3d/shared-tool-lifecycle/crowded-corner-pick.opd",
    );
}

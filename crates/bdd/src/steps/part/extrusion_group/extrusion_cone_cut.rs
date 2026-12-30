// SPDX-License-Identifier: GPL-2.0-only
//! Cuts over the API whose taper closes the profile, and a cut that ends at such a cone (#4432).

use super::extrude_ops::{all_healthy, keep_volume, one_solid, volume_before};
use crate::{
    steps::{
        expect,
        part::{
            drawn_part::{base_sketch, circle, extrude, faces_of_kind, level_sketch, polygon},
            panel,
            patterns_work_group::ops::{body_count, body_volume_cm3},
            shared_fixtures::new_part,
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;
use std::f64::consts::PI;

const LENGTH_MM: f64 = 8.0;
/// The circle that a taper of 60 degrees closes at a depth of 1.1 mm.
const DIMPLE_MM: f64 = 1.91;
const WIDE_CIRCLE_MM: f64 = 2.7;
const TAPER_DEG: f64 = 60.0;
/// The circumradius of the hexagon, and the distance of the floor from the cone (mm).
const HEXAGON_MM: f64 = 1.732;
const OFFSET_MM: f64 = 3.0;

/// The depth (mm) at which the taper closes a circle.
fn apex_depth(radius: f64) -> f64 {
    radius / TAPER_DEG.to_radians().tan()
}

/// The volume (mm3) that a cut with a closed taper removes.
fn cone_mm3(radius: f64) -> f64 {
    PI * radius.powi(2) * apex_depth(radius) / 3.0
}

/// A cylinder with a circle on its end face.
fn cylinder_with_circle(world: &mut BddWorld, radius: f64, circle_radius: f64) {
    new_part(world);
    let round = base_sketch(world);
    circle(world, round, [0.0, 0.0], radius);
    extrude(
        world,
        round,
        json!({ "distance": format!("{LENGTH_MM} mm") }),
    );
    keep_volume(world);
    let end = level_sketch(world, LENGTH_MM);
    circle(world, end, [0.0, 0.0], circle_radius);
    world.sketch.active_sketch_index = Some(end);
}

/// Cut into the cylinder from its end face, with walls that lean inward by 60 degrees.
fn cut_inward(world: &mut BddWorld, extent: serde_json::Value) {
    let sketch = world.sketch.active_sketch_index.expect("a drawn sketch");
    let mut args = extent;
    args["operation"] = json!("cut");
    args["direction"] = json!("negative");
    args["taper"] = json!(format!("-{TAPER_DEG} deg"));
    extrude(world, sketch, args);
}

#[given(
    "a cylinder 8 mm long and 6 mm in diameter with a circle of radius 1.91 mm sketched on its end face"
)]
fn given_cylinder_with_end_circle_sketch(world: &mut BddWorld) {
    cylinder_with_circle(world, 3.0, DIMPLE_MM);
}

#[when("a cut of depth 6 mm with an inward taper of 60 deg is added through the bridge")]
fn when_add_inward_tapered_cut_through_bridge(world: &mut BddWorld) {
    cut_inward(world, json!({ "distance": "6 mm" }));
}

#[then("the cut ends at the cone apex 1.1 mm deep and removes about 4.2 mm3, as in SolidWorks")]
fn then_assert_cone_apex_volume_removed(world: &mut BddWorld) {
    let removed = (volume_before(world) - body_volume_cm3(world, 0)) * 1000.0;
    panel::same_volume(removed, cone_mm3(DIMPLE_MM));
    assert!((removed - 4.2).abs() < 0.05, "about 4.2 mm3: {removed}");
    let cone = cone_face(world);
    let [low, _] = solid_pick::face_heights(world, 0, &cone);
    let depth = LENGTH_MM - low * 10.0;
    assert!(
        (depth - apex_depth(DIMPLE_MM)).abs() < 0.01,
        "apex: expected 1.1 mm deep, got {depth} mm"
    );
}

/// The only conical face of the first body.
fn cone_face(world: &BddWorld) -> String {
    let mut cones = faces_of_kind(world, 0, "cone");
    assert_eq!(cones.len(), 1, "conical faces");
    cones.remove(0)
}

#[then("the result is one healthy solid with a conical face")]
fn then_assert_one_healthy_solid_with_conical_face(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    all_healthy(world);
    cone_face(world);
}

#[then("a following extrude-to-offset-from-surface cut can reference that conical face")]
fn then_assert_downstream_offset_from_surface_cut_on_cone(world: &mut BddWorld) {
    keep_volume(world);
    cut_hexagon_beyond_cone(world);
    all_healthy(world);
    let removed = volume_before(world) - body_volume_cm3(world, 0);
    assert!(removed > 0.0, "the following cut removed {removed} cm3");
}

fn cut_hexagon_beyond_cone(world: &mut BddWorld) {
    let sketch = level_sketch(world, LENGTH_MM);
    let corner = |turn: u32| {
        let angle = f64::from(turn) * PI / 3.0;
        [HEXAGON_MM * angle.cos(), HEXAGON_MM * angle.sin()]
    };
    let corners: Vec<_> = (0..6).map(corner).collect();
    polygon(world, sketch, &corners);
    let cone = cone_face(world);
    let cut = json!({
        "extent": "offset-from-surface",
        "toFace": cone,
        "offset": format!("{OFFSET_MM} mm"),
        "operation": "cut",
        "direction": "negative",
    });
    extrude(world, sketch, cut);
}

#[given("a 6 mm diameter cylinder 8 mm long with a 60 deg conical dimple cut into its end face")]
fn given_cylinder_with_conical_dimple(world: &mut BddWorld) {
    cylinder_with_circle(world, 3.0, DIMPLE_MM);
    cut_inward(world, json!({ "distance": "6 mm" }));
    keep_volume(world);
}

#[when(
    "a hexagon pocket is cut from the end face with offset-from-surface 3 mm from the conical face"
)]
fn when_cut_hexagon_pocket_offset_from_cone(world: &mut BddWorld) {
    cut_hexagon_beyond_cone(world);
}

/// The floor is parallel to the cone, thus each of its points is 3 mm from the cone.
#[then("the pocket floor lies 3 mm beyond the cone apex")]
fn then_assert_pocket_floor_beyond_cone_apex(world: &mut BddWorld) {
    all_healthy(world);
    // The pocket is narrower than the dimple, thus a ring of the first cone stays around it.
    let cones = faces_of_kind(world, 0, "cone");
    assert_eq!(cones.len(), 2, "the floor and the rest of the dimple");
    let heights = cones
        .iter()
        .map(|key| solid_pick::face_heights(world, 0, key));
    let low = heights.map(|[low, _]| low).fold(f64::MAX, f64::min);
    let along_axis = OFFSET_MM / TAPER_DEG.to_radians().sin();
    let expected = apex_depth(DIMPLE_MM) + along_axis;
    let depth = LENGTH_MM - low * 10.0;
    assert!(
        (depth - expected).abs() < 0.01,
        "floor: expected {expected} mm below the end face, got {depth} mm"
    );
}

#[then("the volume removed is about 27 mm3 for a 1.732 mm circumradius hexagon")]
fn then_assert_offset_cone_volume_removed(world: &mut BddWorld) {
    let removed = (volume_before(world) - body_volume_cm3(world, 0)) * 1000.0;
    assert!((removed - 27.0).abs() < 0.5, "about 27 mm3: {removed}");
}

#[given("a part whose end face carries a circle sketch of radius 2.7 mm")]
fn given_part_with_end_face_circle_2_7mm(world: &mut BddWorld) {
    cylinder_with_circle(world, 6.0, WIDE_CIRCLE_MM);
}

#[when("a cut with extent through-all and a taper of 60 deg is added through the bridge")]
fn when_add_tapered_through_all_cut_through_bridge(world: &mut BddWorld) {
    cut_inward(world, json!({ "extent": "through-all" }));
}

#[then(
    "the cut is created as in SolidWorks, where a draft is allowed with the Through All end condition"
)]
fn then_assert_tapered_through_all_cut_created(world: &mut BddWorld) {
    assert_eq!(body_count(world), 1, "bodies after the cut");
    let removed = cone_mm3(WIDE_CIRCLE_MM) / 1000.0;
    one_solid(world, volume_before(world) - removed);
}

#[then("the error \"Extrude Taper A requires a distance extent\" is not raised")]
fn then_assert_no_taper_distance_extent_error(world: &mut BddWorld) {
    all_healthy(world);
    expect::text_absent(world, &["Extrude Taper A requires a distance extent"]);
}

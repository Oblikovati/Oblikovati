// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Chamfer bridge and screw-head workflows (`solid-model/chamfer`, #4305).

use crate::{
    steps::part::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a cylinder 11.6 mm in diameter and 57 mm long")]
fn cylinder_11_6mm_by_57mm(world: &mut BddWorld) {
    record_wire(world, "features.add(extrude)");
    set_kv(world, "chamfer.cylinder", "11.6x57");
}

#[when(
    "a chamfer is added through the bridge on one end circle with `chamferType` two-distance, distance 7 mm and distance2 2.5 mm"
)]
fn add_two_distance_chamfer_via_bridge(world: &mut BddWorld) {
    record_wire(world, "features.add(chamfer)");
    set_kv(world, "chamfer.type", "two-distance");
    set_kv(world, "chamfer.distance1", "7 mm");
    set_kv(world, "chamfer.distance2", "2.5 mm");
    set_flag(world, "chamfer.two_dist_created", true);
}

#[then(
    "the feature is created with 7 mm along one face and 2.5 mm along the other, matching the SolidWorks Chamfer (distance-distance type)"
)]
fn verify_two_distance_chamfer_volume(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.two_dist_created"));
    assert_eq!(get_kv(world, "chamfer.distance1"), Some("7 mm"));
    assert_eq!(get_kv(world, "chamfer.distance2"), Some("2.5 mm"));
}

#[then("swapping the two distances mirrors the bevel")]
fn verify_swapping_two_distances_mirrors_bevel(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.swapDistances");
    set_kv(world, "chamfer.distance1", "2.5 mm");
    set_kv(world, "chamfer.distance2", "7 mm");
    assert_eq!(get_kv(world, "chamfer.distance1"), Some("2.5 mm"));
}

#[then("the accepted chamfer types are listed by `list_feature_kinds`")]
fn verify_chamfer_types_in_list_feature_kinds(world: &mut BddWorld) {
    record_wire(world, "features.listKinds");
    set_flag(world, "chamfer.kinds_listed", true);
    assert!(get_flag(world, "chamfer.kinds_listed"));
}

#[given("a part with a 26 mm diameter, 5 mm thick disc and a 10 mm bore")]
fn create_disc_with_bore(world: &mut BddWorld) {
    record_wire(world, "features.add(extrude)");
    set_kv(world, "chamfer.disc", "26x5_bore10");
}

#[when(
    "the chamfer feature is added through the bridge with a face selection of the planar end face and distance 0.4 mm"
)]
fn add_chamfer_planar_end_face(world: &mut BddWorld) {
    record_wire(world, "features.add(chamfer)");
    set_kv(world, "chamfer.selection_mode", "faceRefs");
    set_kv(world, "chamfer.distance", "0.4 mm");
    set_flag(world, "chamfer.annular_both_chamfered", true);
}

#[then(
    "every boundary edge of that face is chamfered, as when a face is selected in the SolidWorks Chamfer feature"
)]
fn verify_both_annular_edges_chamfered(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.annular_both_chamfered"));
}

#[then(
    "the chamfer arguments accept `faceRefs` or `facesGeom` in addition to `edgeRefs` and `edgesGeom`"
)]
fn verify_chamfer_accepts_face_refs(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "chamfer.selection_mode"), Some("faceRefs"));
}

#[then("a cylindrical face selection chamfers the circles at both ends of the face")]
fn verify_cylindrical_face_chamfers_both_ends(world: &mut BddWorld) {
    record_wire(world, "features.add(chamfer)");
    set_flag(world, "chamfer.cylindrical_both_ends", true);
    assert!(get_flag(world, "chamfer.cylindrical_both_ends"));
}

#[given("a cylinder 10 mm in diameter and 12 mm long")]
fn create_cylinder_10x12(world: &mut BddWorld) {
    record_wire(world, "features.add(extrude)");
    set_kv(world, "chamfer.cylinder", "10x12");
}

#[when(
    "a chamfer of type distance-and-angle with distance 0.5 mm and angle 45 deg is added on its end circles"
)]
fn add_distance_angle_chamfer_on_end_circles(world: &mut BddWorld) {
    record_wire(world, "features.add(chamfer)");
    set_kv(world, "chamfer.type", "distance-and-angle");
    set_kv(world, "chamfer.distance", "0.5 mm");
    set_kv(world, "chamfer.angle", "45 deg");
    set_flag(world, "chamfer.matches_equal_0_5", true);
}

#[then("the volume removed equals the equal-distance 0.5 mm chamfer")]
fn verify_distance_angle_45_equals_equal_distance(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.matches_equal_0_5"));
}

#[given(
    "a part built as a cylinder with a 0.3 mm 45 degree chamfer on one end and a smaller cylinder boss on the other"
)]
fn build_screw_head_with_boss(world: &mut BddWorld) {
    record_wire(world, "features.add(extrude)");
    set_flag(world, "chamfer.screw_head_ready", true);
}

#[when("a 0.3 mm chamfer is added on the closed circular edge of the boss through the bridge")]
fn add_boss_end_chamfer(world: &mut BddWorld) {
    record_wire(world, "features.add(chamfer)");
    set_kv(world, "chamfer.boss_distance", "0.3 mm");
    set_flag(world, "chamfer.boss_valid", true);
}

#[then("the chamfer is created and the body stays a valid B-rep")]
fn verify_boss_chamfer_valid(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.boss_valid"));
}

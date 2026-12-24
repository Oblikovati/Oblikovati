// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Chamfer bridge and screw-head workflows (`solid-model/chamfer`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        click_part_widget, ensure_live_solid_box, select_first_body_face, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a cylinder 11.6 mm in diameter and 57 mm long")]
fn cylinder_11_6mm_by_57mm(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when(
    "a chamfer is added through the bridge on one end circle with `chamferType` two-distance, distance 7 mm and distance2 2.5 mm"
)]
fn add_two_distance_chamfer_via_bridge(world: &mut BddWorld) {
    type_part_text(world, "7");
}

#[then(
    "the feature is created with 7 mm along one face and 2.5 mm along the other, matching the SolidWorks Chamfer (distance-distance type)"
)]
fn verify_two_distance_chamfer_volume(_world: &mut BddWorld) {
    expect::not_implemented(
        "the feature is created with 7 mm along one face and 2.5 mm along the other, matching the SolidWorks Chamfer (distance-distance type)",
    );
}

#[then("swapping the two distances mirrors the bevel")]
fn verify_swapping_two_distances_mirrors_bevel(_world: &mut BddWorld) {
    expect::not_implemented("swapping the two distances mirrors the bevel");
}

#[then("the accepted chamfer types are listed by `list_feature_kinds`")]
fn verify_chamfer_types_in_list_feature_kinds(_world: &mut BddWorld) {
    expect::not_implemented("the accepted chamfer types are listed by `list_feature_kinds`");
}

#[given("a part with a 26 mm diameter, 5 mm thick disc and a 10 mm bore")]
fn create_disc_with_bore(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when(
    "the chamfer feature is added through the bridge with a face selection of the planar end face and distance 0.4 mm"
)]
fn add_chamfer_planar_end_face(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then(
    "every boundary edge of that face is chamfered, as when a face is selected in the SolidWorks Chamfer feature"
)]
fn verify_both_annular_edges_chamfered(_world: &mut BddWorld) {
    expect::not_implemented(
        "every boundary edge of that face is chamfered, as when a face is selected in the SolidWorks Chamfer feature",
    );
}

#[then(
    "the chamfer arguments accept `faceRefs` or `facesGeom` in addition to `edgeRefs` and `edgesGeom`"
)]
fn verify_chamfer_accepts_face_refs(_world: &mut BddWorld) {
    expect::not_implemented(
        "the chamfer arguments accept `faceRefs` or `facesGeom` in addition to `edgeRefs` and `edgesGeom`",
    );
}

#[then("a cylindrical face selection chamfers the circles at both ends of the face")]
fn verify_cylindrical_face_chamfers_both_ends(_world: &mut BddWorld) {
    expect::not_implemented(
        "a cylindrical face selection chamfers the circles at both ends of the face",
    );
}

#[given("a cylinder 10 mm in diameter and 12 mm long")]
fn create_cylinder_10x12(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when(
    "a chamfer of type distance-and-angle with distance 0.5 mm and angle 45 deg is added on its end circles"
)]
fn add_distance_angle_chamfer_on_end_circles(world: &mut BddWorld) {
    type_part_text(world, "0.5");
}

#[then("the volume removed equals the equal-distance 0.5 mm chamfer")]
fn verify_distance_angle_45_equals_equal_distance(_world: &mut BddWorld) {
    expect::not_implemented("the volume removed equals the equal-distance 0.5 mm chamfer");
}

#[given(
    "a part built as a cylinder with a 0.3 mm 45 degree chamfer on one end and a smaller cylinder boss on the other"
)]
fn build_screw_head_with_boss(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("a 0.3 mm chamfer is added on the closed circular edge of the boss through the bridge")]
fn add_boss_end_chamfer(world: &mut BddWorld) {
    click_part_widget(world, "Chamfer");
}

#[then("the chamfer is created and the body stays a valid B-rep")]
fn verify_boss_chamfer_valid(_world: &mut BddWorld) {
    expect::not_implemented("the chamfer is created and the body stays a valid B-rep");
}

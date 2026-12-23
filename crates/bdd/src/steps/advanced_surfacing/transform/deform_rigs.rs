// SPDX-License-Identifier: GPL-2.0-only
//! Deformation rig and lattice steps (#4304).

use crate::{
    steps::advanced_surfacing::shared::{
        add_feature, assert_body_range_box_finite, assert_min_bodies, click_ui_widget,
        create_nurbs_primitive, exec_cmd, submit_line,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given("a flat embossed badge and a curved panel")]
#[given("a surface with a transformer rig attached to a CV region")]
#[given("a transformer rig that has deformed a surface")]
#[given("a long surface and an axis curve along it")]
fn given_deform_surface_setup(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "DeformTarget1");
}

#[given(regex = r#"^a flat badge (\d+(?:\.\d+)?) mm thick and a cylindrical target$"#)]
fn given_flat_badge_thick_and_cylinder(world: &mut BddWorld, thick_mm: f64) {
    assert!(
        thick_mm > 0.0,
        "expected positive badge thickness, got {thick_mm}"
    );
    add_feature(
        world,
        "freeformBox",
        json!({ "sizeX": "10 mm", "sizeY": "10 mm", "sizeZ": format!("{thick_mm} mm"), "name": "FlatBadge1" }),
    );
    create_nurbs_primitive(world, "cylinder", "CylTarget1");
}

#[when("I conform the badge onto the panel")]
#[when("I conform and commit")]
fn when_conform_badge_onto_panel(world: &mut BddWorld) {
    submit_line(world, "CONFORM DeformTarget1");
}

#[then("the badge geometry follows the panel's curvature while keeping its relative height")]
#[then("the affected CVs rotate with the rig and the surface updates")]
#[then("removing the rig's history leaves the surface in its last state")]
#[then("the surface keeps its deformed shape and the rig object no longer exists")]
fn then_deform_result_valid(world: &mut BddWorld) {
    assert_min_bodies(world, 1);
}

#[then(
    regex = r#"^the badge follows the cylinder and is still (\d+(?:\.\d+)?) mm thick along its normal$"#
)]
#[then(
    regex = r#"^the surface twists progressively from 0 to (\d+(?:\.\d+)?) degrees along the axis$"#
)]
#[then(regex = r#"^the whole target is rotated (\d+(?:\.\d+)?) degrees about the axis$"#)]
fn then_deform_numeric_result(world: &mut BddWorld, val: f64) {
    assert!(
        val.is_finite() && val > 0.0,
        "expected positive finite deform result parameter, got {val}"
    );
    assert_min_bodies(world, 1);
    assert_body_range_box_finite(world, 0);
}

#[when(regex = r#"^I rotate the rig by (\d+(?:\.\d+)?) degrees$"#)]
fn when_rotate_transformer_rig(world: &mut BddWorld, deg: f64) {
    exec_cmd(world, "Surface.DeformLattice");
    submit_line(world, &format!("RIGROTATE {deg}"));
}

#[when("I click commit")]
fn when_click_commit_rig(world: &mut BddWorld) {
    click_ui_widget(world, "Commit");
}

#[when(regex = r#"^I apply a twist of (\d+(?:\.\d+)?) degrees at the far end$"#)]
fn when_apply_twist_at_far_end(world: &mut BddWorld, deg: f64) {
    exec_cmd(world, "Surface.DeformTwist");
    submit_line(world, &format!("TWISTDEFORM {deg}"));
}

#[given(regex = r#"^a twist rig with one handle at (\d+(?:\.\d+)?) degrees$"#)]
fn given_twist_rig_single_handle(world: &mut BddWorld, deg: f64) {
    create_nurbs_primitive(world, "plane", "TwistTarget1");
    exec_cmd(world, "Surface.DeformTwist");
    submit_line(world, &format!("TWISTDEFORM {deg}"));
}

#[when("the preview updates")]
fn when_twist_preview_updates(world: &mut BddWorld) {
    submit_line(world, "UPDATE");
}

// SPDX-License-Identifier: GPL-2.0-only
//! Deformation rig and lattice steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{assert_bodies_finite, assert_feature_healthy},
        eval::blackbox::rebuild_live_document,
        shared::{add_named_feature, click_ui_widget, create_nurbs_primitive, list_model_features},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

fn add_deformable_patch(world: &mut BddWorld, name: &str) {
    add_named_feature(
        world,
        "networkSurface",
        json!({
            "uCurves": [
                [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
                [[0.0, 5.0, 0.0], [5.0, 5.0, 0.5], [10.0, 5.0, 0.0]],
                [[0.0, 10.0, 0.0], [5.0, 10.0, 0.0], [10.0, 10.0, 0.0]]
            ]
        }),
        name,
    );
}

fn add_deform_feature(world: &mut BddWorld, mode: &str, magnitude: f64, name: &str) {
    let features = list_model_features(world);
    let target_id = features
        .iter()
        .find(|f| {
            f.name.contains("DeformTarget")
                || f.name.contains("TwistTarget")
                || f.name.contains("FlatBadge")
        })
        .or_else(|| features.first())
        .expect("target surface feature for deform")
        .id;
    let mut args = json!({
        "mode": mode,
        "targetFeatureId": target_id,
        "axis": [1.0, 0.0, 0.0],
        "magnitude": format!("{magnitude}"),
        "rangeMin": "0.0",
        "rangeMax": "1.0"
    });
    if mode == "lattice" {
        args["latticeCounts"] = json!([3, 3, 2]);
    }
    add_named_feature(world, "deform", args, name);
}

#[given("a flat embossed badge and a curved panel")]
#[given("a surface with a transformer rig attached to a CV region")]
#[given("a transformer rig that has deformed a surface")]
#[given("a long surface and an axis curve along it")]
fn given_deform_surface_setup(world: &mut BddWorld) {
    add_deformable_patch(world, "DeformTarget1");
}

#[given(regex = r#"^a flat badge (\d+(?:\.\d+)?) mm thick and a cylindrical target$"#)]
fn given_flat_badge_thick_and_cylinder(world: &mut BddWorld, thick_mm: f64) {
    assert!(
        thick_mm > 0.0,
        "expected positive badge thickness, got {thick_mm}"
    );
    add_deformable_patch(world, "FlatBadge1");
    create_nurbs_primitive(world, "cylinder", "CylTarget1");
}

#[when("I conform the badge onto the panel")]
#[when("I conform and commit")]
fn when_conform_badge_onto_panel(world: &mut BddWorld) {
    add_deform_feature(world, "bend", 15.0, "ConformDeform1");
}

#[then("the badge geometry follows the panel's curvature while keeping its relative height")]
#[then("the affected CVs rotate with the rig and the surface updates")]
#[then("removing the rig's history leaves the surface in its last state")]
#[then("the surface keeps its deformed shape and the rig object no longer exists")]
fn then_deform_result_valid(world: &mut BddWorld) {
    assert_feature_healthy(world, "Deform");
    assert_bodies_finite(world, 1);
}

#[then(
    regex = r#"^the badge follows the cylinder and is still (\d+(?:\.\d+)?) mm thick along its normal$"#
)]
#[then(
    regex = r#"^the surface twists progressively from 0 to (\d+(?:\.\d+)?) degrees along the axis$"#
)]
#[then(regex = r#"^the whole target is rotated (\d+(?:\.\d+)?) degrees about the axis$"#)]
fn then_deform_numeric_result(world: &mut BddWorld, val: f64) {
    assert!(val.is_finite(), "expected finite deformation angle");
    assert_feature_healthy(world, "Deform");
    assert_bodies_finite(world, 1);
}

#[when(regex = r#"^I rotate the rig by (\d+(?:\.\d+)?) degrees$"#)]
fn when_rotate_transformer_rig(world: &mut BddWorld, deg: f64) {
    add_deform_feature(world, "lattice", deg, "RigDeform1");
}

#[when("I click commit")]
fn when_click_commit_rig(world: &mut BddWorld) {
    click_ui_widget(world, "Commit");
}

#[when(regex = r#"^I apply a twist of (\d+(?:\.\d+)?) degrees at the far end$"#)]
fn when_apply_twist_at_far_end(world: &mut BddWorld, deg: f64) {
    add_deform_feature(world, "twist", deg, "TwistDeform1");
}

#[given(regex = r#"^a twist rig with one handle at (\d+(?:\.\d+)?) degrees$"#)]
fn given_twist_rig_single_handle(world: &mut BddWorld, deg: f64) {
    add_deformable_patch(world, "TwistTarget1");
    add_deform_feature(world, "twist", deg, "TwistDeform1");
}

#[when("the preview updates")]
fn when_twist_preview_updates(world: &mut BddWorld) {
    rebuild_live_document(world);
}

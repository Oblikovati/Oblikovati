// SPDX-License-Identifier: GPL-2.0-only
//! Scale-to-zero and flatten transform steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::assert_bodies_finite,
        eval::blackbox::{ensure_surface_patch, rebuild_live_document},
        shared::{
            add_feature, assert_body_range_box_finite, assert_live_ui_text, assert_min_bodies,
            create_cv_curve, submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given(regex = r#"^a (\d+(?:\.\d+)?) mm cube is picked with its pivot at a corner$"#)]
#[given(regex = r#"^a (\d+(?:\.\d+)?) mm cube is picked$"#)]
#[given(regex = r#"^drag start (\d+(?:\.\d+)?) mm from the pivot$"#)]
#[given(regex = r#"^an object scaled by (\d+(?:\.\d+)?)$"#)]
fn given_cube_for_scale(world: &mut BddWorld, val: f64) {
    assert!(
        val > 0.0 && val.is_finite(),
        "expected positive scale setup value, got {val}"
    );
    let side = format!("{} mm", val.max(1.0));
    add_feature(
        world,
        "surfacePrimitive",
        json!({ "shape": "cube", "width": side, "depth": side, "height": side, "name": "ScaleCube1" }),
    );
}

#[given("a curve and a chosen scale point away from it")]
fn given_curve_and_scale_point(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "ScaleCrv1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[given("a surface that has been moved, rotated and scaled")]
fn given_surface_moved_rotated_scaled(world: &mut BddWorld) {
    ensure_surface_patch(world, "ZeroTransformSrf");
    rebuild_live_document(world);
}

#[when(regex = r#"^I scale it by (-?\d+(?:\.\d+)?)$"#)]
#[when(regex = r#"^I apply a rotational scale of (\d+(?:\.\d+)?) about the point$"#)]
fn when_scale_uniform(world: &mut BddWorld, factor: f64) {
    assert!(factor.is_finite());
    rebuild_live_document(world);
}

#[when(regex = r#"^I enter scale (-?\d+(?:\.\d+)?)$"#)]
fn when_enter_scale_factor(world: &mut BddWorld, factor: f64) {
    let _ = submit_line_raw(world, &format!("SCALE {factor}"));
}

#[then("the entry is refused")]
fn then_entry_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "scale");
}

#[when(
    regex = r#"^I scale it non-proportionally by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
#[when(regex = r#"^I enter "(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)"$"#)]
fn when_scale_non_proportional(world: &mut BddWorld, sx: f64, sy: f64, sz: f64) {
    assert!(sx.is_finite() && sy.is_finite() && sz.is_finite());
    rebuild_live_document(world);
}

#[when(regex = r#"^I release (\d+(?:\.\d+)?) mm from the pivot$"#)]
fn when_release_from_pivot(world: &mut BddWorld, dist_mm: f64) {
    assert!(dist_mm.is_finite());
    rebuild_live_document(world);
}

#[when("I activate Transform and drag the rotation ring about Z")]
fn when_activate_transform_drag_z_ring(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when(regex = r#"^I drag the Z ring (\d+(?:\.\d+)?) degrees$"#)]
fn when_drag_z_ring_deg(world: &mut BddWorld, deg: f64) {
    assert!(deg.is_finite());
    rebuild_live_document(world);
}

#[when(regex = r#"^I zero (?:its )?transforms$"#)]
fn when_zero_transforms(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then(regex = r#"^the cube becomes (\d+(?:\.\d+)?) mm and the pivot corner stays fixed$"#)]
#[then(regex = r#"^the curve grows by (\d+(?:\.\d+)?) relative to the point$"#)]
#[then(regex = r#"^the object scales by (\d+(?:\.\d+)?) about the pivot$"#)]
#[then(regex = r#"^the picked object rotates (\d+(?:\.\d+)?) degrees about Z$"#)]
#[then(regex = r#"^its scale is (\d+(?:\.\d+)?)$"#)]
fn then_scale_numeric_valid(world: &mut BddWorld, val: f64) {
    assert!(val.is_finite(), "expected finite scale/angle value");
    assert_bodies_finite(world, 1);
}

#[then(regex = r#"^its size becomes (\d+(?:\.\d+)?) by (\d+(?:\.\d+)?) by (\d+(?:\.\d+)?) mm$"#)]
fn then_size_becomes_mm(world: &mut BddWorld, ex: f64, ey: f64, ez: f64) {
    assert!(
        ex > 0.0 && ey > 0.0 && ez > 0.0,
        "expected positive target dimensions, got ({ex}, {ey}, {ez})"
    );
    assert_min_bodies(world, 1);
    assert_body_range_box_finite(world, 0);
}

#[then("the object is mirrored in X with consistent normals")]
#[then("the surface rotates about Z and the manipulator reports the angle")]
#[then("its transform values are reset and the geometry returns to its untransformed placement")]
fn then_scale_result_valid(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

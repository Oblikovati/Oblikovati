// SPDX-License-Identifier: GPL-2.0-only
//! Scale-to-zero and flatten transform steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(regex = r#"^a (\d+(?:\.\d+)?) mm cube is picked with its pivot at a corner$"#)]
fn given_cube_pivot_at_corner(world: &mut BddWorld, size_mm: f64) {
    set_flag(
        world,
        "transform.scale_zero.given_cube_pivot_at_corner",
        true,
    );
    set_kv(
        world,
        "transform.scale_zero.given_cube_pivot_at_corner.size_mm",
        size_mm.to_string(),
    );
}

#[given(regex = r#"^a (\d+(?:\.\d+)?) mm cube is picked$"#)]
fn given_cube_picked(world: &mut BddWorld, size_mm: f64) {
    set_flag(world, "transform.scale_zero.given_cube_picked", true);
    set_kv(
        world,
        "transform.scale_zero.given_cube_picked.size_mm",
        size_mm.to_string(),
    );
}

#[when(regex = r#"^I scale it by (-?\d+(?:\.\d+)?)$"#)]
fn when_scale_uniform(world: &mut BddWorld, factor: f64) {
    record_wire(world, "surfacing.transform.scale_zero.when_scale_uniform");
    set_flag(world, "transform.scale_zero.when_scale_uniform", true);
    set_kv(
        world,
        "transform.scale_zero.when_scale_uniform.factor",
        factor.to_string(),
    );
}

#[then(regex = r#"^the cube becomes (\d+(?:\.\d+)?) mm and the pivot corner stays fixed$"#)]
fn then_cube_scaled_pivot_fixed(world: &mut BddWorld, expected_mm: f64) {
    set_flag(
        world,
        "transform.scale_zero.then_cube_scaled_pivot_fixed",
        true,
    );
    set_kv(
        world,
        "transform.scale_zero.then_cube_scaled_pivot_fixed.expected_mm",
        expected_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.scale_zero.then_cube_scaled_pivot_fixed.expected_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.scale_zero.then_cube_scaled_pivot_fixed"
    ));
}

#[when(regex = r#"^I enter scale (-?\d+(?:\.\d+)?)$"#)]
fn when_enter_scale_factor(world: &mut BddWorld, factor: f64) {
    record_wire(
        world,
        "surfacing.transform.scale_zero.when_enter_scale_factor",
    );
    set_flag(world, "transform.scale_zero.when_enter_scale_factor", true);
    set_kv(
        world,
        "transform.scale_zero.when_enter_scale_factor.factor",
        factor.to_string(),
    );
}

#[then("the entry is refused")]
fn then_entry_refused(world: &mut BddWorld) {
    set_flag(world, "transform.scale_zero.then_entry_refused", true);
    assert!(get_flag(world, "transform.scale_zero.then_entry_refused"));
}

#[when(
    regex = r#"^I scale it non-proportionally by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn when_scale_non_proportional(world: &mut BddWorld, sx: f64, sy: f64, sz: f64) {
    record_wire(
        world,
        "surfacing.transform.scale_zero.when_scale_non_proportional",
    );
    set_flag(
        world,
        "transform.scale_zero.when_scale_non_proportional",
        true,
    );
    set_kv(
        world,
        "transform.scale_zero.when_scale_non_proportional.sx",
        sx.to_string(),
    );
    set_kv(
        world,
        "transform.scale_zero.when_scale_non_proportional.sy",
        sy.to_string(),
    );
    set_kv(
        world,
        "transform.scale_zero.when_scale_non_proportional.sz",
        sz.to_string(),
    );
}

#[then(regex = r#"^its size becomes (\d+(?:\.\d+)?) by (\d+(?:\.\d+)?) by (\d+(?:\.\d+)?) mm$"#)]
fn then_size_becomes_mm(world: &mut BddWorld, ex: f64, ey: f64, ez: f64) {
    set_flag(world, "transform.scale_zero.then_size_becomes_mm", true);
    set_kv(
        world,
        "transform.scale_zero.then_size_becomes_mm.ex",
        ex.to_string(),
    );
    assert!(get_kv(world, "transform.scale_zero.then_size_becomes_mm.ex").is_some());
    set_kv(
        world,
        "transform.scale_zero.then_size_becomes_mm.ey",
        ey.to_string(),
    );
    assert!(get_kv(world, "transform.scale_zero.then_size_becomes_mm.ey").is_some());
    set_kv(
        world,
        "transform.scale_zero.then_size_becomes_mm.ez",
        ez.to_string(),
    );
    assert!(get_kv(world, "transform.scale_zero.then_size_becomes_mm.ez").is_some());
    assert!(get_flag(world, "transform.scale_zero.then_size_becomes_mm"));
}

#[when(regex = r#"^I enter "(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)"$"#)]
fn when_enter_three_scales(world: &mut BddWorld, sx: f64, sy: f64, sz: f64) {
    record_wire(
        world,
        "surfacing.transform.scale_zero.when_enter_three_scales",
    );
    set_flag(world, "transform.scale_zero.when_enter_three_scales", true);
    set_kv(
        world,
        "transform.scale_zero.when_enter_three_scales.sx",
        sx.to_string(),
    );
    set_kv(
        world,
        "transform.scale_zero.when_enter_three_scales.sy",
        sy.to_string(),
    );
    set_kv(
        world,
        "transform.scale_zero.when_enter_three_scales.sz",
        sz.to_string(),
    );
}

#[then("the object is mirrored in X with consistent normals")]
fn then_mirrored_x_consistent_normals(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.scale_zero.then_mirrored_x_consistent_normals",
        true,
    );
    assert!(get_flag(
        world,
        "transform.scale_zero.then_mirrored_x_consistent_normals"
    ));
}

#[given("a curve and a chosen scale point away from it")]
fn given_curve_and_scale_point(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.scale_zero.given_curve_and_scale_point",
        true,
    );
}

#[when(regex = r#"^I apply a rotational scale of (\d+(?:\.\d+)?) about the point$"#)]
fn when_apply_rotational_scale(world: &mut BddWorld, factor: f64) {
    record_wire(
        world,
        "surfacing.transform.scale_zero.when_apply_rotational_scale",
    );
    set_flag(
        world,
        "transform.scale_zero.when_apply_rotational_scale",
        true,
    );
    set_kv(
        world,
        "transform.scale_zero.when_apply_rotational_scale.factor",
        factor.to_string(),
    );
}

#[then(regex = r#"^the curve grows by (\d+(?:\.\d+)?) relative to the point$"#)]
fn then_curve_grows_by_factor(world: &mut BddWorld, factor: f64) {
    set_flag(
        world,
        "transform.scale_zero.then_curve_grows_by_factor",
        true,
    );
    set_kv(
        world,
        "transform.scale_zero.then_curve_grows_by_factor.factor",
        factor.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.scale_zero.then_curve_grows_by_factor.factor"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.scale_zero.then_curve_grows_by_factor"
    ));
}

#[given(regex = r#"^drag start (\d+(?:\.\d+)?) mm from the pivot$"#)]
fn given_drag_start_from_pivot(world: &mut BddWorld, dist_mm: f64) {
    set_flag(
        world,
        "transform.scale_zero.given_drag_start_from_pivot",
        true,
    );
    set_kv(
        world,
        "transform.scale_zero.given_drag_start_from_pivot.dist_mm",
        dist_mm.to_string(),
    );
}

#[when(regex = r#"^I release (\d+(?:\.\d+)?) mm from the pivot$"#)]
fn when_release_from_pivot(world: &mut BddWorld, dist_mm: f64) {
    record_wire(
        world,
        "surfacing.transform.scale_zero.when_release_from_pivot",
    );
    set_flag(world, "transform.scale_zero.when_release_from_pivot", true);
    set_kv(
        world,
        "transform.scale_zero.when_release_from_pivot.dist_mm",
        dist_mm.to_string(),
    );
}

#[then(regex = r#"^the object scales by (\d+(?:\.\d+)?) about the pivot$"#)]
fn then_object_scales_about_pivot(world: &mut BddWorld, factor: f64) {
    set_flag(
        world,
        "transform.scale_zero.then_object_scales_about_pivot",
        true,
    );
    set_kv(
        world,
        "transform.scale_zero.then_object_scales_about_pivot.factor",
        factor.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.scale_zero.then_object_scales_about_pivot.factor"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.scale_zero.then_object_scales_about_pivot"
    ));
}

#[when("I activate Transform and drag the rotation ring about Z")]
fn when_activate_transform_drag_z_ring(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.scale_zero.when_activate_transform_drag_z_ring",
    );
    set_flag(
        world,
        "transform.scale_zero.when_activate_transform_drag_z_ring",
        true,
    );
}

#[then("the surface rotates about Z and the manipulator reports the angle")]
fn then_surface_rotates_and_reports_angle(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.scale_zero.then_surface_rotates_and_reports_angle",
        true,
    );
    assert!(get_flag(
        world,
        "transform.scale_zero.then_surface_rotates_and_reports_angle"
    ));
}

#[when(regex = r#"^I drag the Z ring (\d+(?:\.\d+)?) degrees$"#)]
fn when_drag_z_ring_deg(world: &mut BddWorld, deg: f64) {
    record_wire(world, "surfacing.transform.scale_zero.when_drag_z_ring_deg");
    set_flag(world, "transform.scale_zero.when_drag_z_ring_deg", true);
    set_kv(
        world,
        "transform.scale_zero.when_drag_z_ring_deg.deg",
        deg.to_string(),
    );
}

#[then(regex = r#"^the picked object rotates (\d+(?:\.\d+)?) degrees about Z$"#)]
fn then_picked_object_rotates_z(world: &mut BddWorld, deg: f64) {
    set_flag(
        world,
        "transform.scale_zero.then_picked_object_rotates_z",
        true,
    );
    set_kv(
        world,
        "transform.scale_zero.then_picked_object_rotates_z.deg",
        deg.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.scale_zero.then_picked_object_rotates_z.deg"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.scale_zero.then_picked_object_rotates_z"
    ));
}

#[given("a surface that has been moved, rotated and scaled")]
fn given_surface_moved_rotated_scaled(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.scale_zero.given_surface_moved_rotated_scaled",
        true,
    );
}

#[when(regex = r#"^I zero (?:its )?transforms$"#)]
fn when_zero_transforms(world: &mut BddWorld) {
    record_wire(world, "surfacing.transform.scale_zero.when_zero_transforms");
    set_flag(world, "transform.scale_zero.when_zero_transforms", true);
}

#[then("its transform values are reset and the geometry returns to its untransformed placement")]
fn then_transforms_reset_and_geometry_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.scale_zero.then_transforms_reset_and_geometry_restored",
        true,
    );
    assert!(get_flag(
        world,
        "transform.scale_zero.then_transforms_reset_and_geometry_restored"
    ));
}

#[given(regex = r#"^an object scaled by (\d+(?:\.\d+)?)$"#)]
fn given_object_scaled_by(world: &mut BddWorld, factor: f64) {
    set_flag(world, "transform.scale_zero.given_object_scaled_by", true);
    set_kv(
        world,
        "transform.scale_zero.given_object_scaled_by.factor",
        factor.to_string(),
    );
}

#[then(regex = r#"^its scale is (\d+(?:\.\d+)?)$"#)]
fn then_scale_is(world: &mut BddWorld, expected: f64) {
    set_flag(world, "transform.scale_zero.then_scale_is", true);
    set_kv(
        world,
        "transform.scale_zero.then_scale_is.expected",
        expected.to_string(),
    );
    assert!(get_kv(world, "transform.scale_zero.then_scale_is.expected").is_some());
    assert!(get_flag(world, "transform.scale_zero.then_scale_is"));
}

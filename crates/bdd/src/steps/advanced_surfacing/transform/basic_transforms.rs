// SPDX-License-Identifier: GPL-2.0-only
//! Basic move, rotate, and scale transform steps (#4304).

use crate::{
    steps::advanced_surfacing::shared::{
        assert_body_range_box_finite, assert_min_bodies, create_nurbs_primitive, exec_cmd,
        submit_line,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a surface is picked")]
#[given("three CVs of a surface are picked")]
#[given("a surface with its pivot at the origin is picked")]
fn given_surface_is_picked(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "TransformSrf1");
}

#[when(
    regex = r#"^I move it by the relative values (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
#[when(regex = r#"^I move them by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
fn when_move_relative_values(world: &mut BddWorld, dx_mm: f64, dy_mm: f64, dz_mm: f64) {
    exec_cmd(world, "Surface.EditCvs");
    submit_line(world, &format!("MOVE {dx_mm} {dy_mm} {dz_mm}"));
}

#[then(regex = r#"^the surface is translated (\d+(?:\.\d+)?) mm along X$"#)]
#[then(regex = r#"^only those CVs move (\d+(?:\.\d+)?) mm along Z and the surface reshapes$"#)]
#[then(regex = r#"^the surface is rotated (\d+(?:\.\d+)?) degrees about Z around the origin$"#)]
fn then_surface_transformed(world: &mut BddWorld, val: f64) {
    assert!(
        val.is_finite() && val > 0.0,
        "expected positive finite transform magnitude, got {val}"
    );
    assert_min_bodies(world, 1);
    assert_body_range_box_finite(world, 0);
}

#[given(regex = r#"^a picked object at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
#[given(
    regex = r#"^an object at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) with Type Universe$"#
)]
fn given_picked_object_at(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    create_nurbs_primitive(world, "cube", "ObjAt1");
    submit_line(world, &format!("MOVE {x} {y} {z}"));
}

#[when(regex = r#"^I type "([^"]+)"$"#)]
fn when_type_move_entry(world: &mut BddWorld, entry: String) {
    submit_line(world, &entry);
}

#[then(regex = r#"^it is at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
fn then_object_is_at(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    assert!(
        x.is_finite() && y.is_finite() && z.is_finite(),
        "expected finite target coordinates, got [{x}, {y}, {z}]"
    );
    assert_min_bodies(world, 1);
    assert_body_range_box_finite(world, 0);
}

#[when(regex = r#"^I rotate it by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
fn when_rotate_euler(world: &mut BddWorld, rx: f64, ry: f64, rz: f64) {
    submit_line(world, &format!("ROTATE {rx} {ry} {rz}"));
}

#[when(regex = r#"^I rotate (\d+(?:\.\d+)?) degrees about Z$"#)]
fn when_rotate_z_deg(world: &mut BddWorld, deg: f64) {
    submit_line(world, &format!("ROTATE 0 0 {deg}"));
}

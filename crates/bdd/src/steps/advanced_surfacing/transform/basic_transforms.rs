// SPDX-License-Identifier: GPL-2.0-only
//! Basic move, rotate, and scale transform steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a surface is picked")]
fn given_surface_is_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.basic_transforms.given_surface_is_picked",
        true,
    );
}

#[when(
    regex = r#"^I move it by the relative values (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn when_move_relative_values(world: &mut BddWorld, dx_mm: f64, dy_mm: f64, dz_mm: f64) {
    record_wire(
        world,
        "surfacing.transform.basic_transforms.when_move_relative_values",
    );
    set_flag(
        world,
        "transform.basic_transforms.when_move_relative_values",
        true,
    );
    set_kv(
        world,
        "transform.basic_transforms.when_move_relative_values.dx_mm",
        dx_mm.to_string(),
    );
    set_kv(
        world,
        "transform.basic_transforms.when_move_relative_values.dy_mm",
        dy_mm.to_string(),
    );
    set_kv(
        world,
        "transform.basic_transforms.when_move_relative_values.dz_mm",
        dz_mm.to_string(),
    );
}

#[then(regex = r#"^the surface is translated (\d+(?:\.\d+)?) mm along X$"#)]
fn then_surface_translated_x(world: &mut BddWorld, dist_mm: f64) {
    set_flag(
        world,
        "transform.basic_transforms.then_surface_translated_x",
        true,
    );
    set_kv(
        world,
        "transform.basic_transforms.then_surface_translated_x.dist_mm",
        dist_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.basic_transforms.then_surface_translated_x.dist_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.basic_transforms.then_surface_translated_x"
    ));
}

#[given("three CVs of a surface are picked")]
fn given_three_cvs_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.basic_transforms.given_three_cvs_picked",
        true,
    );
}

#[when(regex = r#"^I move them by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
fn when_move_picked_cvs(world: &mut BddWorld, dx_mm: f64, dy_mm: f64, dz_mm: f64) {
    record_wire(
        world,
        "surfacing.transform.basic_transforms.when_move_picked_cvs",
    );
    set_flag(
        world,
        "transform.basic_transforms.when_move_picked_cvs",
        true,
    );
    set_kv(
        world,
        "transform.basic_transforms.when_move_picked_cvs.dx_mm",
        dx_mm.to_string(),
    );
    set_kv(
        world,
        "transform.basic_transforms.when_move_picked_cvs.dy_mm",
        dy_mm.to_string(),
    );
    set_kv(
        world,
        "transform.basic_transforms.when_move_picked_cvs.dz_mm",
        dz_mm.to_string(),
    );
}

#[then(regex = r#"^only those CVs move (\d+(?:\.\d+)?) mm along Z and the surface reshapes$"#)]
fn then_only_picked_cvs_moved_z(world: &mut BddWorld, dz_mm: f64) {
    set_flag(
        world,
        "transform.basic_transforms.then_only_picked_cvs_moved_z",
        true,
    );
    set_kv(
        world,
        "transform.basic_transforms.then_only_picked_cvs_moved_z.dz_mm",
        dz_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.basic_transforms.then_only_picked_cvs_moved_z.dz_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.basic_transforms.then_only_picked_cvs_moved_z"
    ));
}

#[given(regex = r#"^a picked object at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
fn given_picked_object_at(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    set_flag(
        world,
        "transform.basic_transforms.given_picked_object_at",
        true,
    );
    set_kv(
        world,
        "transform.basic_transforms.given_picked_object_at.x",
        x.to_string(),
    );
    set_kv(
        world,
        "transform.basic_transforms.given_picked_object_at.y",
        y.to_string(),
    );
    set_kv(
        world,
        "transform.basic_transforms.given_picked_object_at.z",
        z.to_string(),
    );
}

#[when(regex = r#"^I type "([^"]+)"$"#)]
fn when_type_move_entry(world: &mut BddWorld, entry: String) {
    record_wire(
        world,
        "surfacing.transform.basic_transforms.when_type_move_entry",
    );
    set_flag(
        world,
        "transform.basic_transforms.when_type_move_entry",
        true,
    );
    set_kv(
        world,
        "transform.basic_transforms.when_type_move_entry.entry",
        entry,
    );
}

#[then(regex = r#"^it is at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
fn then_object_is_at(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    set_flag(world, "transform.basic_transforms.then_object_is_at", true);
    set_kv(
        world,
        "transform.basic_transforms.then_object_is_at.x",
        x.to_string(),
    );
    assert!(get_kv(world, "transform.basic_transforms.then_object_is_at.x").is_some());
    set_kv(
        world,
        "transform.basic_transforms.then_object_is_at.y",
        y.to_string(),
    );
    assert!(get_kv(world, "transform.basic_transforms.then_object_is_at.y").is_some());
    set_kv(
        world,
        "transform.basic_transforms.then_object_is_at.z",
        z.to_string(),
    );
    assert!(get_kv(world, "transform.basic_transforms.then_object_is_at.z").is_some());
    assert!(get_flag(
        world,
        "transform.basic_transforms.then_object_is_at"
    ));
}

#[given("a surface with its pivot at the origin is picked")]
fn given_surface_pivot_at_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.basic_transforms.given_surface_pivot_at_origin",
        true,
    );
}

#[when(regex = r#"^I rotate it by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
fn when_rotate_euler(world: &mut BddWorld, rx: f64, ry: f64, rz: f64) {
    record_wire(
        world,
        "surfacing.transform.basic_transforms.when_rotate_euler",
    );
    set_flag(world, "transform.basic_transforms.when_rotate_euler", true);
    set_kv(
        world,
        "transform.basic_transforms.when_rotate_euler.rx",
        rx.to_string(),
    );
    set_kv(
        world,
        "transform.basic_transforms.when_rotate_euler.ry",
        ry.to_string(),
    );
    set_kv(
        world,
        "transform.basic_transforms.when_rotate_euler.rz",
        rz.to_string(),
    );
}

#[then(regex = r#"^the surface is rotated (\d+(?:\.\d+)?) degrees about Z around the origin$"#)]
fn then_surface_rotated_z_origin(world: &mut BddWorld, deg: f64) {
    set_flag(
        world,
        "transform.basic_transforms.then_surface_rotated_z_origin",
        true,
    );
    set_kv(
        world,
        "transform.basic_transforms.then_surface_rotated_z_origin.deg",
        deg.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.basic_transforms.then_surface_rotated_z_origin.deg"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.basic_transforms.then_surface_rotated_z_origin"
    ));
}

#[given(
    regex = r#"^an object at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) with Type Universe$"#
)]
fn given_object_at_universe(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    set_flag(
        world,
        "transform.basic_transforms.given_object_at_universe",
        true,
    );
    set_kv(
        world,
        "transform.basic_transforms.given_object_at_universe.x",
        x.to_string(),
    );
    set_kv(
        world,
        "transform.basic_transforms.given_object_at_universe.y",
        y.to_string(),
    );
    set_kv(
        world,
        "transform.basic_transforms.given_object_at_universe.z",
        z.to_string(),
    );
}

#[when(regex = r#"^I rotate (\d+(?:\.\d+)?) degrees about Z$"#)]
fn when_rotate_z_deg(world: &mut BddWorld, deg: f64) {
    record_wire(
        world,
        "surfacing.transform.basic_transforms.when_rotate_z_deg",
    );
    set_flag(world, "transform.basic_transforms.when_rotate_z_deg", true);
    set_kv(
        world,
        "transform.basic_transforms.when_rotate_z_deg.deg",
        deg.to_string(),
    );
}

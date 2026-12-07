// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `move-transform` and `rotate-transform` (Refs #4249).

use super::TransformSymDeformWorld;
use super::harness::{body_bbox_cm, make_grid_patch, pole_at};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::cv_edit::{CvMoveMode, move_surface_cv};
use oblikovati_model::surfacing::pivot::ObjectPivot;
use oblikovati_model::surfacing::transform::{SurfacingTransform, transform_brep_body};
use oblikovati_model::vec3;

const MM_TO_CM: f64 = 0.1;

pub(super) fn ensure_picked_body(world: &mut TransformSymDeformWorld) {
    if world.active_body.is_none() {
        let body = make_grid_patch(0.0, 0.0, 10.0, 10.0, 4, 4, 0.5).to_brep_body_model();
        world.original_body = Some(body.clone());
        world.active_body = Some(body);
        world.pivot = ObjectPivot::default();
    }
}

#[given("a surface is picked")]
fn given_surface_is_picked(world: &mut TransformSymDeformWorld) {
    let body = make_grid_patch(0.0, 0.0, 10.0, 10.0, 4, 4, 0.6).to_brep_body_model();
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
    world.pivot = ObjectPivot::default();
}

#[when(
    regex = r#"^I move it by the relative values (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn when_move_relative_values(
    world: &mut TransformSymDeformWorld,
    dx_mm: f64,
    dy_mm: f64,
    dz_mm: f64,
) {
    ensure_picked_body(world);
    let delta = [dx_mm * MM_TO_CM, dy_mm * MM_TO_CM, dz_mm * MM_TO_CM];
    let body = world.active_body.as_ref().unwrap();
    let moved = transform_brep_body(body, &world.pivot, SurfacingTransform::Translate { delta })
        .expect("translate surface");
    world.active_body = Some(moved);
}

#[then(regex = r#"^the surface is translated (\d+(?:\.\d+)?) mm along X$"#)]
fn then_surface_translated_x(world: &mut TransformSymDeformWorld, dist_mm: f64) {
    let (b_min, b_max) = body_bbox_cm(world.original_body.as_ref().unwrap());
    let (a_min, a_max) = body_bbox_cm(world.active_body.as_ref().unwrap());
    let expected_cm = dist_mm * MM_TO_CM;
    assert!(((a_min[0] - b_min[0]) - expected_cm).abs() < 1e-9);
    assert!(((a_max[0] - b_max[0]) - expected_cm).abs() < 1e-9);
    assert!((a_min[1] - b_min[1]).abs() < 1e-9);
    assert!((a_min[2] - b_min[2]).abs() < 1e-9);
}

#[given("three CVs of a surface are picked")]
fn given_three_cvs_picked(world: &mut TransformSymDeformWorld) {
    let body = make_grid_patch(0.0, 0.0, 10.0, 10.0, 4, 4, 0.0).to_brep_body_model();
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
    world.picked_cvs = vec![(1, 1), (1, 2), (2, 1)];
}

#[when(regex = r#"^I move them by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
fn when_move_picked_cvs(world: &mut TransformSymDeformWorld, dx_mm: f64, dy_mm: f64, dz_mm: f64) {
    let delta = [dx_mm * MM_TO_CM, dy_mm * MM_TO_CM, dz_mm * MM_TO_CM];
    let mut body = world.active_body.clone().expect("surface body");
    for &(u, v) in &world.picked_cvs {
        body =
            move_surface_cv(&body, 0, u, v, CvMoveMode::Xyz, delta, None).expect("move picked CV");
    }
    world.active_body = Some(body);
}

#[then(regex = r#"^only those CVs move (\d+(?:\.\d+)?) mm along Z and the surface reshapes$"#)]
fn then_only_picked_cvs_moved_z(world: &mut TransformSymDeformWorld, dz_mm: f64) {
    let before = world.original_body.as_ref().unwrap();
    let after = world.active_body.as_ref().unwrap();
    let dz_cm = dz_mm * MM_TO_CM;
    for u in 0..4 {
        for v in 0..4 {
            let p0 = pole_at(before, 0, u, v);
            let p1 = pole_at(after, 0, u, v);
            let d = vec3::sub(p1, p0);
            if world.picked_cvs.contains(&(u, v)) {
                assert!(
                    (d[2] - dz_cm).abs() < 1e-9,
                    "picked CV ({u},{v}) dz={}",
                    d[2]
                );
            } else {
                assert!(vec3::norm(d) < 1e-9, "unpicked CV ({u},{v}) moved");
            }
        }
    }
}

#[given(regex = r#"^a picked object at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
fn given_picked_object_at(world: &mut TransformSymDeformWorld, x: f64, y: f64, z: f64) {
    world.point_pos_mm = [x, y, z];
    world.pivot = ObjectPivot::at([x * MM_TO_CM, y * MM_TO_CM, z * MM_TO_CM]);
}

#[when(regex = r#"^I type "([^"]+)"$"#)]
fn when_type_move_entry(world: &mut TransformSymDeformWorld, entry: String) {
    let tokens: Vec<&str> = entry.split_whitespace().collect();
    if tokens.first().copied() == Some("r") {
        let dx: f64 = tokens[1].parse().unwrap();
        let dy: f64 = tokens[2].parse().unwrap();
        let dz: f64 = tokens[3].parse().unwrap();
        let cur_cm = vec3::scale(world.point_pos_mm, MM_TO_CM);
        let moved_cm = SurfacingTransform::Translate {
            delta: [dx * MM_TO_CM, dy * MM_TO_CM, dz * MM_TO_CM],
        }
        .apply_point(&world.pivot, cur_cm)
        .expect("relative move");
        world.point_pos_mm = vec3::scale(moved_cm, 1.0 / MM_TO_CM);
    } else {
        let tx: f64 = tokens[0].parse().unwrap();
        let ty: f64 = tokens[1].parse().unwrap();
        let tz: f64 = tokens[2].parse().unwrap();
        let cur_cm = vec3::scale(world.point_pos_mm, MM_TO_CM);
        let delta = [
            (tx - world.point_pos_mm[0]) * MM_TO_CM,
            (ty - world.point_pos_mm[1]) * MM_TO_CM,
            (tz - world.point_pos_mm[2]) * MM_TO_CM,
        ];
        let moved_cm = SurfacingTransform::Translate { delta }
            .apply_point(&world.pivot, cur_cm)
            .expect("absolute move");
        world.point_pos_mm = vec3::scale(moved_cm, 1.0 / MM_TO_CM);
    }
}

#[then(regex = r#"^it is at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
fn then_object_is_at(world: &mut TransformSymDeformWorld, x: f64, y: f64, z: f64) {
    assert!(
        vec3::dist(world.point_pos_mm, [x, y, z]) < 1e-6,
        "expected [{x}, {y}, {z}], got {:?}",
        world.point_pos_mm
    );
}

#[given("a surface with its pivot at the origin is picked")]
fn given_surface_pivot_at_origin(world: &mut TransformSymDeformWorld) {
    let body = make_grid_patch(2.0, 0.0, 4.0, 2.0, 3, 3, 0.0).to_brep_body_model();
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
    world.pivot = ObjectPivot::default();
}

#[when(regex = r#"^I rotate it by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
fn when_rotate_euler(world: &mut TransformSymDeformWorld, rx: f64, ry: f64, rz: f64) {
    let mut body = world.active_body.clone().expect("surface body");
    for (axis, deg) in [
        ([1.0, 0.0, 0.0], rx),
        ([0.0, 1.0, 0.0], ry),
        ([0.0, 0.0, 1.0], rz),
    ] {
        if deg.abs() > 1e-12 {
            body = transform_brep_body(
                &body,
                &world.pivot,
                SurfacingTransform::RotateAxis {
                    axis,
                    angle_rad: deg.to_radians(),
                },
            )
            .expect("rotate body");
        }
    }
    world.active_body = Some(body);
}

#[then(regex = r#"^the surface is rotated (\d+(?:\.\d+)?) degrees about Z around the origin$"#)]
pub(super) fn then_surface_rotated_z_origin(world: &mut TransformSymDeformWorld, deg: f64) {
    let p0 = pole_at(world.original_body.as_ref().unwrap(), 0, 2, 0);
    let p1 = pole_at(world.active_body.as_ref().unwrap(), 0, 2, 0);
    let expected = SurfacingTransform::RotateAxis {
        axis: [0.0, 0.0, 1.0],
        angle_rad: deg.to_radians(),
    }
    .apply_point(&ObjectPivot::default(), p0)
    .unwrap();
    assert!(vec3::dist(p1, expected) < 1e-9);
}

#[given(
    regex = r#"^an object at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) with Type Universe$"#
)]
fn given_object_at_universe(world: &mut TransformSymDeformWorld, x: f64, y: f64, z: f64) {
    world.point_pos_mm = [x, y, z];
    world.pivot = ObjectPivot::default();
}

#[when(regex = r#"^I rotate (\d+(?:\.\d+)?) degrees about Z$"#)]
fn when_rotate_z_deg(world: &mut TransformSymDeformWorld, deg: f64) {
    let cur_cm = vec3::scale(world.point_pos_mm, MM_TO_CM);
    let rot_cm = SurfacingTransform::RotateAxis {
        axis: [0.0, 0.0, 1.0],
        angle_rad: deg.to_radians(),
    }
    .apply_point(&world.pivot, cur_cm)
    .expect("universe rotate");
    world.point_pos_mm = vec3::scale(rot_cm, 1.0 / MM_TO_CM);
}

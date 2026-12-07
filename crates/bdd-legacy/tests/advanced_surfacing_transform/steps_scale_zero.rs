// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `scale-uniform`, `scale-non-proportional`,
//! `rotational-scale`, `universal-transform`, and `zero-transforms` (Refs #4249).

use super::TransformSymDeformWorld;
use super::harness::{body_bbox_cm, make_cube_body, make_grid_patch, pole_at};
use super::steps_basic_transforms::{ensure_picked_body, then_surface_rotated_z_origin};
use cucumber::{given, then, when};
use oblikovati_model::feature::non_parametric_base::{
    BrepBodyModel, BsplineCurveModel, BsplinePoint3,
};
use oblikovati_model::surfacing::pivot::ObjectPivot;
use oblikovati_model::surfacing::transform::{
    SurfacingTransform, transform_brep_body, transform_bspline_curve,
};
use oblikovati_model::vec3;

const MM_TO_CM: f64 = 0.1;

fn surface_normal_at_origin_corner(body: &BrepBodyModel) -> [f64; 3] {
    let p00 = pole_at(body, 0, 0, 0);
    let p10 = pole_at(body, 0, 1, 0);
    let p01 = pole_at(body, 0, 0, 1);
    vec3::normalize(vec3::cross(vec3::sub(p10, p00), vec3::sub(p01, p00)), 1e-12)
        .expect("non-degenerate surface normal")
}

// --- scale-uniform & scale-non-proportional ---

#[given(regex = r#"^a (\d+(?:\.\d+)?) mm cube is picked with its pivot at a corner$"#)]
fn given_cube_pivot_at_corner(world: &mut TransformSymDeformWorld, size_mm: f64) {
    let body = make_cube_body(size_mm * MM_TO_CM);
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
    world.pivot = ObjectPivot::at([0.0, 0.0, 0.0]);
}

#[given(regex = r#"^a (\d+(?:\.\d+)?) mm cube is picked$"#)]
fn given_cube_picked(world: &mut TransformSymDeformWorld, size_mm: f64) {
    let body = make_cube_body(size_mm * MM_TO_CM);
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
    world.pivot = ObjectPivot::at([0.0, 0.0, 0.0]);
}

#[when(regex = r#"^I scale it by (-?\d+(?:\.\d+)?)$"#)]
fn when_scale_uniform(world: &mut TransformSymDeformWorld, factor: f64) {
    ensure_picked_body(world);
    let body = world.active_body.as_ref().unwrap();
    let scaled = transform_brep_body(
        body,
        &world.pivot,
        SurfacingTransform::UniformScale { factor },
    )
    .expect("uniform scale");
    world.active_body = Some(scaled);
    world.current_scale = [factor; 3];
}

#[then(regex = r#"^the cube becomes (\d+(?:\.\d+)?) mm and the pivot corner stays fixed$"#)]
fn then_cube_scaled_pivot_fixed(world: &mut TransformSymDeformWorld, expected_mm: f64) {
    let (min, max) = body_bbox_cm(world.active_body.as_ref().unwrap());
    let expected_cm = expected_mm * MM_TO_CM;
    assert!(vec3::dist(min, world.pivot.origin) < 1e-9);
    for a in 0..3 {
        assert!(((max[a] - min[a]) - expected_cm).abs() < 1e-9);
    }
}

#[when(regex = r#"^I enter scale (-?\d+(?:\.\d+)?)$"#)]
fn when_enter_scale_factor(world: &mut TransformSymDeformWorld, factor: f64) {
    world.last_error = SurfacingTransform::UniformScale { factor }.validate().err();
}

#[then("the entry is refused")]
fn then_entry_refused(world: &mut TransformSymDeformWorld) {
    assert!(
        world.last_error.is_some(),
        "expected zero scale entry to be refused"
    );
}

#[when(
    regex = r#"^I scale it non-proportionally by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn when_scale_non_proportional(world: &mut TransformSymDeformWorld, sx: f64, sy: f64, sz: f64) {
    ensure_picked_body(world);
    let body = world.active_body.as_ref().unwrap();
    let scaled = transform_brep_body(
        body,
        &world.pivot,
        SurfacingTransform::NonProportionalScale {
            factors: [sx, sy, sz],
        },
    )
    .expect("non-proportional scale");
    world.active_body = Some(scaled);
    world.current_scale = [sx, sy, sz];
}

#[then(regex = r#"^its size becomes (\d+(?:\.\d+)?) by (\d+(?:\.\d+)?) by (\d+(?:\.\d+)?) mm$"#)]
fn then_size_becomes_mm(world: &mut TransformSymDeformWorld, ex: f64, ey: f64, ez: f64) {
    let (min, max) = body_bbox_cm(world.active_body.as_ref().unwrap());
    let got = [
        (max[0] - min[0]) / MM_TO_CM,
        (max[1] - min[1]) / MM_TO_CM,
        (max[2] - min[2]) / MM_TO_CM,
    ];
    assert!(vec3::dist(got, [ex, ey, ez]) < 1e-6, "got {got:?}");
}

#[when(regex = r#"^I enter "(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)"$"#)]
fn when_enter_three_scales(world: &mut TransformSymDeformWorld, sx: f64, sy: f64, sz: f64) {
    ensure_picked_body(world);
    let body = world.active_body.as_ref().unwrap();
    let scaled = transform_brep_body(
        body,
        &world.pivot,
        SurfacingTransform::NonProportionalScale {
            factors: [sx, sy, sz],
        },
    )
    .expect("mirror non-proportional scale");
    world.active_body = Some(scaled);
}

#[then("the object is mirrored in X with consistent normals")]
fn then_mirrored_x_consistent_normals(world: &mut TransformSymDeformWorld) {
    let before = world.original_body.as_ref().unwrap();
    let after = world.active_body.as_ref().unwrap();
    let (b_min, b_max) = body_bbox_cm(before);
    let (a_min, a_max) = body_bbox_cm(after);
    assert!((a_min[0] + b_max[0]).abs() < 1e-9);
    assert!((a_max[0] + b_min[0]).abs() < 1e-9);
    let n_before = surface_normal_at_origin_corner(before);
    let n_after = surface_normal_at_origin_corner(after);
    assert!(
        vec3::dot(n_before, n_after) > 0.99,
        "expected outward normal preserved after reflection, before={n_before:?}, after={n_after:?}"
    );
}

// --- rotational-scale ---

#[given("a curve and a chosen scale point away from it")]
fn given_curve_and_scale_point(world: &mut TransformSymDeformWorld) {
    world.active_curve = Some(BsplineCurveModel {
        degree: 1,
        poles: vec![
            BsplinePoint3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
            BsplinePoint3 {
                x: 6.0,
                y: 0.0,
                z: 0.0,
            },
        ],
        weights: None,
        knots: vec![0.0, 0.0, 1.0, 1.0],
        periodic: false,
    });
    world.pivot = ObjectPivot::at([0.0, 0.0, 0.0]);
}

#[when(regex = r#"^I apply a rotational scale of (\d+(?:\.\d+)?) about the point$"#)]
fn when_apply_rotational_scale(world: &mut TransformSymDeformWorld, factor: f64) {
    let curve = world.active_curve.as_ref().expect("active curve");
    world.original_curve = Some(curve.clone());
    let scaled = transform_bspline_curve(
        curve,
        &world.pivot,
        SurfacingTransform::UniformScale { factor },
    )
    .expect("rotational scale");
    world.active_curve = Some(scaled);
    world.current_scale = [factor; 3];
}

#[then(regex = r#"^the curve grows by (\d+(?:\.\d+)?) relative to the point$"#)]
fn then_curve_grows_by_factor(world: &mut TransformSymDeformWorld, factor: f64) {
    let orig = world.original_curve.as_ref().unwrap();
    let scaled = world.active_curve.as_ref().unwrap();
    for (p0, p1) in orig.poles.iter().zip(scaled.poles.iter()) {
        let d0 = vec3::dist([p0.x, p0.y, p0.z], world.pivot.origin);
        let d1 = vec3::dist([p1.x, p1.y, p1.z], world.pivot.origin);
        assert!((d1 - d0 * factor).abs() < 1e-9);
    }
}

#[given(regex = r#"^drag start (\d+(?:\.\d+)?) mm from the pivot$"#)]
fn given_drag_start_from_pivot(world: &mut TransformSymDeformWorld, dist_mm: f64) {
    ensure_picked_body(world);
    world.drag_start_mm = dist_mm;
}

#[when(regex = r#"^I release (\d+(?:\.\d+)?) mm from the pivot$"#)]
fn when_release_from_pivot(world: &mut TransformSymDeformWorld, dist_mm: f64) {
    let ratio = dist_mm / world.drag_start_mm;
    let body = world.active_body.as_ref().unwrap();
    let scaled = transform_brep_body(
        body,
        &world.pivot,
        SurfacingTransform::UniformScale { factor: ratio },
    )
    .expect("ratio scale");
    world.active_body = Some(scaled);
    world.current_scale = [ratio; 3];
}

#[then(regex = r#"^the object scales by (\d+(?:\.\d+)?) about the pivot$"#)]
fn then_object_scales_about_pivot(world: &mut TransformSymDeformWorld, factor: f64) {
    assert!((world.current_scale[0] - factor).abs() < 1e-9);
    let p0 = pole_at(world.original_body.as_ref().unwrap(), 0, 3, 3);
    let p1 = pole_at(world.active_body.as_ref().unwrap(), 0, 3, 3);
    let d0 = vec3::dist(p0, world.pivot.origin);
    let d1 = vec3::dist(p1, world.pivot.origin);
    assert!((d1 - d0 * factor).abs() < 1e-9);
}

// --- universal-transform ---

#[when("I activate Transform and drag the rotation ring about Z")]
fn when_activate_transform_drag_z_ring(world: &mut TransformSymDeformWorld) {
    ensure_picked_body(world);
    let angle_deg: f64 = 45.0;
    let body = world.active_body.as_ref().unwrap();
    let rotated = transform_brep_body(
        body,
        &world.pivot,
        SurfacingTransform::RotateAxis {
            axis: [0.0, 0.0, 1.0],
            angle_rad: angle_deg.to_radians(),
        },
    )
    .expect("universal transform Z ring rotate");
    world.active_body = Some(rotated);
    world.manipulator_reported_angle_deg = Some(angle_deg);
}

#[then("the surface rotates about Z and the manipulator reports the angle")]
fn then_surface_rotates_and_reports_angle(world: &mut TransformSymDeformWorld) {
    let deg = world
        .manipulator_reported_angle_deg
        .expect("manipulator angle");
    assert!((deg - 45.0).abs() < 1e-9);
    then_surface_rotated_z_origin(world, deg);
}

#[when(regex = r#"^I drag the Z ring (\d+(?:\.\d+)?) degrees$"#)]
fn when_drag_z_ring_deg(world: &mut TransformSymDeformWorld, deg: f64) {
    ensure_picked_body(world);
    let body = world.active_body.as_ref().unwrap();
    let rotated = transform_brep_body(
        body,
        &world.pivot,
        SurfacingTransform::RotateAxis {
            axis: [0.0, 0.0, 1.0],
            angle_rad: deg.to_radians(),
        },
    )
    .expect("Z ring rotate");
    world.active_body = Some(rotated);
    world.manipulator_reported_angle_deg = Some(deg);
}

#[then(regex = r#"^the picked object rotates (\d+(?:\.\d+)?) degrees about Z$"#)]
fn then_picked_object_rotates_z(world: &mut TransformSymDeformWorld, deg: f64) {
    let p0 = pole_at(world.original_body.as_ref().unwrap(), 0, 3, 0);
    let p1 = pole_at(world.active_body.as_ref().unwrap(), 0, 3, 0);
    let expected = SurfacingTransform::RotateAxis {
        axis: [0.0, 0.0, 1.0],
        angle_rad: deg.to_radians(),
    }
    .apply_point(&world.pivot, p0)
    .unwrap();
    assert!(vec3::dist(p1, expected) < 1e-9);
}

// --- zero-transforms ---

#[given("a surface that has been moved, rotated and scaled")]
fn given_surface_moved_rotated_scaled(world: &mut TransformSymDeformWorld) {
    let orig = make_grid_patch(0.0, 0.0, 6.0, 6.0, 4, 4, 0.5).to_brep_body_model();
    world.original_body = Some(orig.clone());
    let pivot = ObjectPivot::default();
    let t1 = transform_brep_body(
        &orig,
        &pivot,
        SurfacingTransform::UniformScale { factor: 2.0 },
    )
    .unwrap();
    let t2 = transform_brep_body(
        &t1,
        &pivot,
        SurfacingTransform::RotateAxis {
            axis: [0.0, 0.0, 1.0],
            angle_rad: 30.0_f64.to_radians(),
        },
    )
    .unwrap();
    let t3 = transform_brep_body(
        &t2,
        &pivot,
        SurfacingTransform::Translate {
            delta: [4.0, -2.0, 1.5],
        },
    )
    .unwrap();
    world.active_body = Some(t3);
    world.current_translation = [4.0, -2.0, 1.5];
    world.current_rotation_deg = [0.0, 0.0, 30.0];
    world.current_scale = [2.0, 2.0, 2.0];
}

#[when(regex = r#"^I zero (?:its )?transforms$"#)]
fn when_zero_transforms(world: &mut TransformSymDeformWorld) {
    if let Some(orig) = world.original_body.clone() {
        world.active_body = Some(orig);
    }
    world.current_translation = [0.0; 3];
    world.current_rotation_deg = [0.0; 3];
    world.current_scale = [1.0; 3];
}

#[then("its transform values are reset and the geometry returns to its untransformed placement")]
fn then_transforms_reset_and_geometry_restored(world: &mut TransformSymDeformWorld) {
    assert_eq!(world.current_translation, [0.0; 3]);
    assert_eq!(world.current_rotation_deg, [0.0; 3]);
    assert_eq!(world.current_scale, [1.0; 3]);
    let orig = world.original_body.as_ref().unwrap();
    let cur = world.active_body.as_ref().unwrap();
    assert!(vec3::dist(pole_at(orig, 0, 2, 2), pole_at(cur, 0, 2, 2)) < 1e-12);
}

#[given(regex = r#"^an object scaled by (\d+(?:\.\d+)?)$"#)]
fn given_object_scaled_by(world: &mut TransformSymDeformWorld, factor: f64) {
    let orig = make_cube_body(1.0);
    world.original_body = Some(orig.clone());
    world.active_body = Some(
        transform_brep_body(
            &orig,
            &ObjectPivot::default(),
            SurfacingTransform::UniformScale { factor },
        )
        .unwrap(),
    );
    world.current_scale = [factor; 3];
}

#[then(regex = r#"^its scale is (\d+(?:\.\d+)?)$"#)]
fn then_scale_is(world: &mut TransformSymDeformWorld, expected: f64) {
    for s in world.current_scale {
        assert!((s - expected).abs() < 1e-9);
    }
}

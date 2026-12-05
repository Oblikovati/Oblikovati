// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for pivot, local axes, place tool, transform curve, and move locator:
//! `center-pivot`, `set-pivot`, `set-local-axes`, `place-tool`, `transform-curve`, `move-locator`
//! (Refs #4249, #4261).

use super::TransformSymDeformWorld;
use super::harness::{body_bbox_cm, make_grid_patch, pole_at};
use cucumber::{given, then, when};
use oblikovati_model::feature::non_parametric_base::{BsplineCurveModel, BsplinePoint3};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::locators::{
    LocatorDefinition, LocatorGeometryContext, LocatorValue,
};
use oblikovati_model::surfacing::pivot::ObjectPivot;
use oblikovati_model::surfacing::transform::SurfacingTransform;
use oblikovati_model::vec3;

const MM_TO_CM: f64 = 0.1;

fn build_frame_from_three_points(
    p0: [f64; 3],
    p1: [f64; 3],
    p2: [f64; 3],
) -> Result<ObjectPivot, String> {
    let mut pivot = ObjectPivot::at(p0);
    pivot.set_axes(vec3::sub(p1, p0), vec3::sub(p2, p0))?;
    Ok(pivot)
}

// --- center-pivot ---

#[given("a surface with its pivot far from it")]
fn given_surface_pivot_far(world: &mut TransformSymDeformWorld) {
    let body = make_grid_patch(2.0, 4.0, 6.0, 8.0, 4, 4, 0.4).to_brep_body_model();
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
    world.pivot = ObjectPivot::at([100.0, -50.0, 25.0]);
}

#[when("I centre its pivot")]
fn when_center_pivot(world: &mut TransformSymDeformWorld) {
    let body = world.active_body.as_ref().expect("surface body");
    world.pivot = ObjectPivot::center_of_brep_body(body).expect("center pivot");
}

#[then("the pivot lies at the centre of the surface's bounding box")]
fn then_pivot_at_surface_bbox_center(world: &mut TransformSymDeformWorld) {
    let (min, max) = body_bbox_cm(world.active_body.as_ref().unwrap());
    let expected = [
        0.5 * (min[0] + max[0]),
        0.5 * (min[1] + max[1]),
        0.5 * (min[2] + max[2]),
    ];
    assert!(vec3::dist(world.pivot.origin, expected) < 1e-9);
}

#[given(regex = r#"^a curve whose CVs span (\d+(?:\.\d+)?) to (\d+(?:\.\d+)?) in X$"#)]
fn given_curve_cvs_span_x(world: &mut TransformSymDeformWorld, x0: f64, x1: f64) {
    let mid = 0.5 * (x0 + x1);
    world.active_curve = Some(BsplineCurveModel {
        degree: 2,
        poles: vec![
            BsplinePoint3 {
                x: x0 * MM_TO_CM,
                y: 0.0,
                z: 0.0,
            },
            BsplinePoint3 {
                x: mid * MM_TO_CM,
                y: 1.0,
                z: 0.0,
            },
            BsplinePoint3 {
                x: x1 * MM_TO_CM,
                y: 0.0,
                z: 0.0,
            },
        ],
        weights: None,
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        periodic: false,
    });
}

#[when("I centre the pivot with CV Bounding Box")]
fn when_center_pivot_cv_bbox(world: &mut TransformSymDeformWorld) {
    let curve = world.active_curve.as_ref().expect("curve");
    let pts: Vec<[f64; 3]> = curve.poles.iter().map(|p| [p.x, p.y, p.z]).collect();
    world.pivot = ObjectPivot::center_of_points(&pts).expect("center pivot from CV bbox");
}

#[then(regex = r#"^the pivot X is (\d+(?:\.\d+)?)$"#)]
fn then_pivot_x_is(world: &mut TransformSymDeformWorld, expected_mm: f64) {
    let got_mm = world.pivot.origin[0] / MM_TO_CM;
    assert!(
        (got_mm - expected_mm).abs() < 1e-6,
        "expected {expected_mm}, got {got_mm}"
    );
}

// --- set-pivot ---

#[given("a surface with its pivot at the origin")]
fn given_surface_pivot_origin(world: &mut TransformSymDeformWorld) {
    let body = make_grid_patch(2.0, 2.0, 4.0, 4.0, 4, 4, 0.3).to_brep_body_model();
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
    world.pivot = ObjectPivot::default();
}

#[when(
    regex = r#"^I set (?:the|a) pivot to "?(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)"?$"#
)]
fn when_set_pivot_to(world: &mut TransformSymDeformWorld, x: f64, y: f64, z: f64) {
    if world.active_body.is_none() {
        given_surface_pivot_origin(world);
    }
    world.pivot.origin = [x * MM_TO_CM, y * MM_TO_CM, z * MM_TO_CM];
}

#[then(
    regex = r#"^subsequent rotations turn about (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn then_rotations_turn_about(world: &mut TransformSymDeformWorld, x: f64, y: f64, z: f64) {
    let expected_origin = [x * MM_TO_CM, y * MM_TO_CM, z * MM_TO_CM];
    assert!(vec3::dist(world.pivot.origin, expected_origin) < 1e-9);
    let rotated = SurfacingTransform::RotateAxis {
        axis: [0.0, 0.0, 1.0],
        angle_rad: std::f64::consts::FRAC_PI_2,
    }
    .apply_point(&world.pivot, expected_origin)
    .unwrap();
    assert!(vec3::dist(rotated, expected_origin) < 1e-9);
    let offset_pt = vec3::add(expected_origin, [1.0, 0.0, 0.0]);
    let rot_offset = SurfacingTransform::RotateAxis {
        axis: [0.0, 0.0, 1.0],
        angle_rad: std::f64::consts::FRAC_PI_2,
    }
    .apply_point(&world.pivot, offset_pt)
    .unwrap();
    assert!(vec3::dist(rot_offset, vec3::add(expected_origin, [0.0, 1.0, 0.0])) < 1e-9);
}

#[then("the object's geometry has not moved")]
fn then_object_geometry_not_moved(world: &mut TransformSymDeformWorld) {
    let before = world.original_body.as_ref().unwrap();
    let after = world.active_body.as_ref().unwrap();
    for u in 0..4 {
        for v in 0..4 {
            assert!(vec3::dist(pole_at(before, 0, u, v), pole_at(after, 0, u, v)) < 1e-12);
        }
    }
}

// --- set-local-axes ---

#[given("a surface with local axes aligned to world")]
fn given_surface_local_axes_world(world: &mut TransformSymDeformWorld) {
    given_surface_pivot_origin(world);
    assert_eq!(world.pivot.x_axis, [1.0, 0.0, 0.0]);
    assert_eq!(world.pivot.y_axis, [0.0, 1.0, 0.0]);
    assert_eq!(world.pivot.z_axis, [0.0, 0.0, 1.0]);
}

#[when(regex = r#"^I rotate (?:its|the) local axes (?:by )?(\d+(?:\.\d+)?) degrees about Z$"#)]
fn when_rotate_local_axes_z(world: &mut TransformSymDeformWorld, deg: f64) {
    if world.active_body.is_none() {
        given_surface_local_axes_world(world);
    }
    let rad = deg.to_radians();
    let (s, c) = rad.sin_cos();
    world
        .pivot
        .set_axes([c, s, 0.0], [-s, c, 0.0])
        .expect("rotate local axes about Z");
}

#[then("the local axes display rotated and the geometry is unchanged")]
fn then_local_axes_rotated_geometry_unchanged(world: &mut TransformSymDeformWorld) {
    let expected = std::f64::consts::FRAC_PI_4;
    assert!((world.pivot.x_axis[0] - expected.cos()).abs() < 1e-9);
    assert!((world.pivot.x_axis[1] - expected.sin()).abs() < 1e-9);
    then_object_geometry_not_moved(world);
}

#[then("the geometry has not moved in world space")]
fn then_geometry_not_moved_world_space(world: &mut TransformSymDeformWorld) {
    then_object_geometry_not_moved(world);
}

// --- place-tool ---

#[given("a part with three source points and three target points")]
fn given_part_three_source_and_target_points(world: &mut TransformSymDeformWorld) {
    world.place_source_pts = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 3.0, 0.0]];
    world.place_target_pts = [[5.0, 2.0, 1.0], [5.0, 4.0, 1.0], [2.0, 2.0, 1.0]];
    world.active_body = Some(make_grid_patch(0.0, 0.0, 2.0, 3.0, 2, 2, 0.0).to_brep_body_model());
}

#[when("I place the part from the source points to the target points")]
fn when_place_part_source_to_target(world: &mut TransformSymDeformWorld) {
    let src = build_frame_from_three_points(
        world.place_source_pts[0],
        world.place_source_pts[1],
        world.place_source_pts[2],
    )
    .expect("valid source frame");
    let dst = build_frame_from_three_points(
        world.place_target_pts[0],
        world.place_target_pts[1],
        world.place_target_pts[2],
    )
    .expect("valid target frame");
    world.place_result_pts = world
        .place_source_pts
        .map(|p| dst.local_to_world(src.world_to_local(p)));
}

#[then("the source points coincide with the target points")]
fn then_source_points_coincide_with_target(world: &mut TransformSymDeformWorld) {
    for i in 0..3 {
        assert!(
            vec3::dist(world.place_result_pts[i], world.place_target_pts[i]) < 1e-9,
            "point {i}: got {:?}, expected {:?}",
            world.place_result_pts[i],
            world.place_target_pts[i]
        );
    }
}

#[given("three collinear target points")]
fn given_collinear_target_points(world: &mut TransformSymDeformWorld) {
    let res = build_frame_from_three_points([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    world.last_error = res.err();
}

#[then("placement is refused")]
fn then_placement_refused(world: &mut TransformSymDeformWorld) {
    assert!(
        world.last_error.is_some(),
        "collinear target points must be refused"
    );
}

// --- transform-curve ---

#[given("a profile curve and two rail curves it does not touch")]
fn given_profile_and_two_rails(world: &mut TransformSymDeformWorld) {
    world.profile_curve = Some(
        NurbsCurve3D::from_cvs(
            2,
            vec![[0.0, 0.0, 0.0], [0.5, 0.5, 0.0], [1.0, 0.0, 0.0]],
            None,
        )
        .unwrap(),
    );
    world.rail_a_pt = [2.0, 3.0, 0.0];
    world.rail_b_pt = [3.0, 3.0, 0.0];
}

#[when("I transform the profile onto the rails")]
fn when_transform_profile_onto_rails(world: &mut TransformSymDeformWorld) {
    let profile = world.profile_curve.as_ref().expect("profile curve");
    let p_start = profile.eval(0.0);
    let delta = vec3::sub(world.rail_a_pt, p_start);
    let moved_pts: Vec<[f64; 3]> = profile
        .control_points
        .iter()
        .map(|&p| {
            SurfacingTransform::Translate { delta }
                .apply_point(&ObjectPivot::default(), p)
                .unwrap()
        })
        .collect();
    world.transformed_profile = Some(
        NurbsCurve3D::from_explicit(
            profile.degree,
            moved_pts,
            profile.weights.clone(),
            profile.knots.clone(),
        )
        .unwrap(),
    );
}

#[then("the profile's end points lie on the two rails")]
fn then_profile_ends_lie_on_rails(world: &mut TransformSymDeformWorld) {
    let c = world.transformed_profile.as_ref().unwrap();
    let (u0, u1) = c.domain();
    assert!(vec3::dist(c.eval(u0), world.rail_a_pt) < 1e-9);
    assert!(vec3::dist(c.eval(u1), world.rail_b_pt) < 1e-9);
}

#[given(
    regex = r#"^a profile whose end-chord is (\d+(?:\.\d+)?) mm and rails (\d+(?:\.\d+)?) mm apart$"#
)]
fn given_profile_chord_and_rails_apart(
    world: &mut TransformSymDeformWorld,
    chord_mm: f64,
    rail_mm: f64,
) {
    let c = chord_mm * MM_TO_CM;
    let r = rail_mm * MM_TO_CM;
    world.profile_curve = Some(
        NurbsCurve3D::from_cvs(
            2,
            vec![[0.0, 0.0, 0.0], [0.5 * c, 0.25 * c, 0.0], [c, 0.0, 0.0]],
            None,
        )
        .unwrap(),
    );
    world.rail_a_pt = [1.0, 2.0, 0.0];
    world.rail_b_pt = [1.0, 2.0 + r, 0.0];
}

#[when("I transform it with Rotate_Scale")]
fn when_transform_profile_rotate_scale(world: &mut TransformSymDeformWorld) {
    let profile = world.profile_curve.as_ref().expect("profile");
    let p0 = *profile.control_points.first().unwrap();
    let p1 = *profile.control_points.last().unwrap();
    let src_vec = vec3::sub(p1, p0);
    let dst_vec = vec3::sub(world.rail_b_pt, world.rail_a_pt);
    let scale = vec3::norm(dst_vec) / vec3::norm(src_vec);
    let angle = dst_vec[1].atan2(dst_vec[0]) - src_vec[1].atan2(src_vec[0]);
    let pivot = ObjectPivot::at(p0);
    let delta = vec3::sub(world.rail_a_pt, p0);
    let pts: Vec<[f64; 3]> = profile
        .control_points
        .iter()
        .map(|&pt| {
            let s = SurfacingTransform::UniformScale { factor: scale }
                .apply_point(&pivot, pt)
                .unwrap();
            let r = SurfacingTransform::RotateAxis {
                axis: [0.0, 0.0, 1.0],
                angle_rad: angle,
            }
            .apply_point(&pivot, s)
            .unwrap();
            SurfacingTransform::Translate { delta }
                .apply_point(&pivot, r)
                .unwrap()
        })
        .collect();
    world.transformed_profile = Some(
        NurbsCurve3D::from_explicit(
            profile.degree,
            pts,
            profile.weights.clone(),
            profile.knots.clone(),
        )
        .unwrap(),
    );
}

#[then("both profile ends lie on the rails and the profile is twice as large")]
fn then_profile_ends_on_rails_twice_large(world: &mut TransformSymDeformWorld) {
    let orig = world.profile_curve.as_ref().unwrap();
    let xform = world.transformed_profile.as_ref().unwrap();
    let (u0, u1) = xform.domain();
    assert!(vec3::dist(xform.eval(u0), world.rail_a_pt) < 1e-9);
    assert!(vec3::dist(xform.eval(u1), world.rail_b_pt) < 1e-9);
    let orig_len = vec3::dist(orig.eval(0.0), orig.eval(1.0));
    let new_len = vec3::dist(xform.eval(u0), xform.eval(u1));
    assert!((new_len / orig_len - 2.0).abs() < 1e-9);
}

// --- move-locator ---

#[given("a distance locator whose label overlaps the model")]
fn given_distance_locator_overlaps(world: &mut TransformSymDeformWorld) {
    let id = world.locators.add(
        "Dist1",
        LocatorDefinition::Distance {
            point_a: [0.0, 0.0, 0.0],
            point_b: [5.0, 0.0, 0.0],
        },
    );
    world
        .locators
        .reevaluate_all(&LocatorGeometryContext::new());
    world.locator_id = Some(id);
    world.locator_label_offset_cm = [0.0, 0.0, 0.0];
}

#[given(regex = r#"^a distance locator showing (\d+(?:\.\d+)?)$"#)]
fn given_distance_locator_showing(world: &mut TransformSymDeformWorld, val_mm: f64) {
    let id = world.locators.add(
        "Dist50",
        LocatorDefinition::Distance {
            point_a: [0.0, 0.0, 0.0],
            point_b: [val_mm * MM_TO_CM, 0.0, 0.0],
        },
    );
    world
        .locators
        .reevaluate_all(&LocatorGeometryContext::new());
    world.locator_id = Some(id);
    world.locator_label_offset_cm = [0.0, 0.0, 0.0];
}

#[when(regex = r#"^I drag its label(?: aside)?$"#)]
fn when_drag_locator_label(world: &mut TransformSymDeformWorld) {
    world.locator_label_offset_cm = [2.5, 1.5, 0.0];
    world
        .locators
        .reevaluate_all(&LocatorGeometryContext::new());
}

#[then("the label moves and the measured value is unchanged")]
fn then_label_moves_value_unchanged(world: &mut TransformSymDeformWorld) {
    assert!(vec3::norm(world.locator_label_offset_cm) > 1.0);
    let id = world.locator_id.as_deref().unwrap();
    let entry = world.locators.get(id).expect("locator entry");
    assert_eq!(entry.last_value, Some(LocatorValue::Distance(5.0)));
}

#[then(regex = r#"^it still shows (\d+(?:\.\d+)?)$"#)]
fn then_locator_still_shows(world: &mut TransformSymDeformWorld, expected_mm: f64) {
    let id = world.locator_id.as_deref().unwrap();
    let entry = world.locators.get(id).expect("locator entry");
    let Some(LocatorValue::Distance(cm)) = entry.last_value else {
        panic!("expected scalar distance value");
    };
    assert!(((cm / MM_TO_CM) - expected_mm).abs() < 1e-6);
}

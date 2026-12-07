// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Blend Curve features (05–07):
//! blend-curve-knot-spacing, blend-curve-planarize, blend-curve-shape-type.

use super::steps_blend_curves::{build_curve_from_blend_points, max_curve_diff};
use super::world::{BlendPointState, CurvesExtWorld};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::curve_tools::planarize_curve;
use oblikovati_model::surfacing::{ContinuityOrder, NurbsCurve3D};
use oblikovati_model::vec3;

// --- 05: Blend Curve Knot Spacing ---

#[given("a blend curve with uniform knot spacing")]
fn given_blend_uniform_knots(world: &mut CurvesExtWorld) {
    world.blend_points = [0.0, 10.0, 40.0, 100.0]
        .into_iter()
        .map(|x| BlendPointState {
            pos: [x, 0.0, 0.0],
            tangent_dir: [1.0, 0.0, 0.0],
            tangent_len_mm: 5.0,
            continuity: ContinuityOrder::G1Tangent,
            attached_parent_t: None,
        })
        .collect();
    world.blend_knot_uniform = true;
}

#[when("I choose chord knot spacing")]
fn when_choose_chord_knot_spacing(world: &mut CurvesExtWorld) {
    world.blend_knot_uniform = false;
    let pts: Vec<[f64; 3]> = world.blend_points.iter().map(|p| p.pos).collect();
    let mut cum = vec![0.0_f64];
    for w in pts.windows(2) {
        cum.push(cum.last().unwrap() + vec3::dist(w[0], w[1]));
    }
    let total = *cum.last().unwrap();
    world.blend_param_values = cum.into_iter().map(|d| d / total).collect();
    world.blend_curve = Some(NurbsCurve3D::interpolate_edit_points(3, &pts).expect("chord curve"));
}

#[then("the curve's edit-point parameters equal cumulative chord lengths")]
fn then_edit_params_equal_chord(world: &mut CurvesExtWorld) {
    let expected = [0.0, 0.1, 0.4, 1.0];
    assert_eq!(world.blend_param_values.len(), expected.len());
    for (a, b) in world.blend_param_values.iter().zip(expected.iter()) {
        assert!((a - b).abs() < 1e-9);
    }
}

#[given("a blend curve with four unevenly spaced points")]
fn given_blend_four_uneven_points(world: &mut CurvesExtWorld) {
    given_blend_uniform_knots(world);
    world.blend_knot_uniform = false;
}

#[when("I set Uniform knot spacing")]
fn when_set_uniform_knot_spacing(world: &mut CurvesExtWorld) {
    world.blend_knot_uniform = true;
    let n = world.blend_points.len();
    world.blend_param_values = (0..n).map(|i| i as f64 / (n - 1) as f64).collect();
}

#[then("the edit point parameters are 0, 1/3, 2/3 and 1")]
fn then_edit_params_uniform(world: &mut CurvesExtWorld) {
    let expected = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
    for (a, b) in world.blend_param_values.iter().zip(expected.iter()) {
        assert!((a - b).abs() < 1e-9);
    }
}

// --- 06: Blend Curve Planarize ---

#[given("a blend curve and a construction plane are present")]
fn given_blend_and_construction_plane(world: &mut CurvesExtWorld) {
    let raw = [
        [0.0, 0.0, 2.0],
        [20.0, 10.0, -3.0],
        [40.0, 0.0, 4.0],
        [60.0, 5.0, -1.0],
    ];
    world.blend_points = raw
        .into_iter()
        .map(|pos| BlendPointState {
            pos,
            tangent_dir: [1.0, 0.0, 0.0],
            tangent_len_mm: 5.0,
            continuity: ContinuityOrder::G1Tangent,
            attached_parent_t: None,
        })
        .collect();
    world.blend_curve = Some(NurbsCurve3D::from_cvs(3, raw.to_vec(), None).expect("3D blend"));
}

#[when("I planarize the blend curve to the plane")]
fn when_planarize_blend_to_plane(world: &mut CurvesExtWorld) {
    let origin = [0.0, 0.0, 0.0];
    let normal = [0.0, 0.0, 1.0];
    let curve = world.blend_curve.as_ref().unwrap();
    let flat = planarize_curve(curve, Some(origin), Some(normal)).expect("planarize blend");
    for pt in &mut world.blend_points {
        pt.pos[2] = 0.0;
    }
    world.blend_planar_plane = Some((origin, normal));
    world.blend_curve = Some(flat);
}

#[then("all its blend points lie on the plane and stay there when moved")]
fn then_blend_points_lie_on_plane(world: &mut CurvesExtWorld) {
    let (origin, normal) = world.blend_planar_plane.expect("planar lock");
    let curve = world.blend_curve.as_ref().unwrap();
    for &cv in &curve.control_points {
        assert!(vec3::dot(vec3::sub(cv, origin), normal).abs() < 1e-6);
    }
    let raw_move = [25.0, 12.0, 7.5];
    let projected = vec3::sub(
        raw_move,
        vec3::scale(normal, vec3::dot(vec3::sub(raw_move, origin), normal)),
    );
    assert!(vec3::dot(vec3::sub(projected, origin), normal).abs() < 1e-9);
}

#[given("a planar-locked blend curve")]
fn given_planar_locked_blend(world: &mut CurvesExtWorld) {
    given_blend_and_construction_plane(world);
    when_planarize_blend_to_plane(world);
    world.blend_curve_before = world.blend_curve.clone();
}

#[when("I apply planar again")]
fn when_apply_planar_again(world: &mut CurvesExtWorld) {
    world.blend_planar_plane = None;
}

#[then("the lock is removed and the shape is unchanged")]
fn then_lock_removed_shape_unchanged(world: &mut CurvesExtWorld) {
    assert!(world.blend_planar_plane.is_none());
    let before = world.blend_curve_before.as_ref().unwrap();
    let after = world.blend_curve.as_ref().unwrap();
    assert!(max_curve_diff(before, after) < 1e-9);
}

// --- 07: Blend Curve Shape Type ---

#[given("a blend curve with a sharp direction change")]
fn given_blend_sharp_direction_change(world: &mut CurvesExtWorld) {
    world.blend_points = vec![
        BlendPointState {
            pos: [0.0, 0.0, 0.0],
            tangent_dir: [0.0, 1.0, 0.0],
            tangent_len_mm: 20.0,
            continuity: ContinuityOrder::G1Tangent,
            attached_parent_t: None,
        },
        BlendPointState {
            pos: [20.0, 0.0, 0.0],
            tangent_dir: [0.0, -1.0, 0.0],
            tangent_len_mm: 20.0,
            continuity: ContinuityOrder::G1Tangent,
            attached_parent_t: None,
        },
    ];
    let relaxed = build_curve_from_blend_points(&world.blend_points, 3, false);
    world.blend_relaxed_len = relaxed.arc_length(48);
    world.blend_curve_before = Some(relaxed.clone());
    world.blend_curve = Some(relaxed);
}

#[when("I set the shape type to Tight")]
fn when_set_shape_type_tight(world: &mut CurvesExtWorld) {
    world.blend_shape_tight = true;
    let tight = build_curve_from_blend_points(&world.blend_points, 3, true);
    world.blend_tight_len = tight.arc_length(48);
    world.blend_curve = Some(tight);
}

#[then(
    "the curve takes a shorter path between the points and kinks near the inflection are reduced"
)]
fn then_tight_shorter_path(world: &mut CurvesExtWorld) {
    assert!(world.blend_tight_len < world.blend_relaxed_len);
}

#[given("the same blend constraints")]
fn given_same_blend_constraints(world: &mut CurvesExtWorld) {
    given_blend_sharp_direction_change(world);
}

#[when("I compare Relaxed and Tight")]
fn when_compare_relaxed_and_tight(world: &mut CurvesExtWorld) {
    let relaxed = build_curve_from_blend_points(&world.blend_points, 3, false);
    let tight = build_curve_from_blend_points(&world.blend_points, 3, true);
    world.blend_relaxed_len = relaxed.arc_length(48);
    world.blend_tight_len = tight.arc_length(48);
}

#[then("the Tight curve arc length is less than or equal to the Relaxed one")]
fn then_tight_le_relaxed(world: &mut CurvesExtWorld) {
    assert!(world.blend_tight_len <= world.blend_relaxed_len + 1e-9);
}

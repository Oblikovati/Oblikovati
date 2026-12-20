// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3D spatial-sketch constraint solver joint alignment.

use crate::sketch::SketchEntityId;
use crate::spatial_sketch::solve::{align_one_spline_to_line, get_pt, spline_joint_cvs};
use crate::spatial_sketch::{
    SpatialSketchCoincident, SpatialSketchControlVertexSpline, SpatialSketchLine,
    SpatialSketchPoint, SpatialSketchRecipe,
};
use std::collections::BTreeSet;

fn pt(id: u64, position: [f64; 3]) -> SpatialSketchPoint {
    SpatialSketchPoint {
        id: SketchEntityId(id),
        position,
    }
}

fn spline_entity(id: u64, cvs: &[u64]) -> SpatialSketchControlVertexSpline {
    SpatialSketchControlVertexSpline {
        id: SketchEntityId(id),
        control_vertices: cvs.iter().copied().map(SketchEntityId).collect(),
        construction: false,
        polygon_visible: true,
        kind: Default::default(),
    }
}

fn line_entity(id: u64, a: u64, b: u64) -> SpatialSketchLine {
    SpatialSketchLine {
        id: SketchEntityId(id),
        endpoints: [SketchEntityId(a), SketchEntityId(b)],
        construction: false,
    }
}

/// Spline CVs 1..=3 with a line from CV 3 (the spline end) to point 4.
fn end_connected_recipe() -> SpatialSketchRecipe {
    SpatialSketchRecipe {
        points: vec![
            pt(1, [0.0, 3.0, 0.0]),
            pt(2, [1.0, 1.0, 0.0]),
            pt(3, [2.0, 0.0, 0.0]),
            pt(4, [4.0, 0.0, 0.0]),
        ],
        splines: vec![spline_entity(10, &[1, 2, 3])],
        lines: vec![line_entity(20, 3, 4)],
        ..Default::default()
    }
}

#[test]
fn spline_joint_uses_the_end_cv_the_line_shares() {
    let recipe = end_connected_recipe();
    let ends = [SketchEntityId(3), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), ends),
        Some((SketchEntityId(3), SketchEntityId(2)))
    );
    let start_ends = [SketchEntityId(1), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), start_ends),
        Some((SketchEntityId(1), SketchEntityId(2)))
    );
}

/// Regression (PR #4371 review): an end-connected tangent moved the spline's first
/// interior CV and left the joint at the spline end untouched.
#[test]
fn end_connected_tangent_moves_the_cv_next_to_the_shared_end() {
    let mut recipe = end_connected_recipe();
    let fixed = BTreeSet::new();
    let moved =
        align_one_spline_to_line(&mut recipe, &fixed, SketchEntityId(10), SketchEntityId(20));
    assert!(moved > 0.0, "expected the CV next to the joint to move");
    let cv2 = get_pt(&recipe, SketchEntityId(2)).expect("cv 2");
    assert!(
        cv2[1].abs() < 1e-12,
        "CV 2 must lie on the line through the joint, got {cv2:?}"
    );
    assert_eq!(get_pt(&recipe, SketchEntityId(1)), Some([0.0, 3.0, 0.0]));
}

fn distinct_end_connected_recipe() -> SpatialSketchRecipe {
    let mut recipe = end_connected_recipe();
    recipe.points.push(pt(5, [2.0, 0.0, 0.0]));
    recipe.lines = vec![line_entity(20, 5, 4)];
    recipe
}

/// Distinct point IDs at identical coordinates without an explicit topological
/// constraint must not be guessed via coordinate proximity.
#[test]
fn distinct_point_ids_without_constraint_do_not_match_by_proximity() {
    let mut recipe = distinct_end_connected_recipe();
    let ends = [SketchEntityId(5), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), ends),
        None
    );
    let moved = align_one_spline_to_line(
        &mut recipe,
        &BTreeSet::new(),
        SketchEntityId(10),
        SketchEntityId(20),
    );
    assert_eq!(moved, 0.0);
    assert_eq!(get_pt(&recipe, SketchEntityId(2)), Some([1.0, 1.0, 0.0]));
}

/// 2-hop transitive junction (`cv 3 <-> junction 9 <-> line_end 5`) resolves the joint
/// even when coordinates have drifted apart before the coincident pass runs.
#[test]
fn two_hop_coincident_junction_resolves_spline_joint_and_aligns_tangent() {
    let mut recipe = distinct_end_connected_recipe();
    recipe.points.push(pt(9, [2.05, 0.0, 0.0]));
    recipe.constraints.push(coincident(30, 3, 9));
    recipe.constraints.push(coincident(31, 5, 9));
    let ends = [SketchEntityId(5), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), ends),
        Some((SketchEntityId(3), SketchEntityId(2)))
    );
    let moved = align_one_spline_to_line(
        &mut recipe,
        &BTreeSet::new(),
        SketchEntityId(10),
        SketchEntityId(20),
    );
    assert!(
        moved > 0.0,
        "expected end-adjacent CV to align via 2-hop junction"
    );
    let cv2 = get_pt(&recipe, SketchEntityId(2)).expect("cv 2");
    assert!(cv2[1].abs() < 1e-12, "CV 2 must align, got {cv2:?}");
}

/// Point-on-line constraint (`cv 3 -> line 20`) resolves the spline joint directly
/// and through a 2-hop junction, while a constraint onto a different line does not.
#[test]
fn point_on_line_constraint_resolves_spline_joint() {
    let mut recipe = distinct_end_connected_recipe();
    recipe.constraints.push(coincident(30, 3, 20));
    let ends = [SketchEntityId(5), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), ends),
        Some((SketchEntityId(3), SketchEntityId(2)))
    );
    let moved = align_one_spline_to_line(
        &mut recipe,
        &BTreeSet::new(),
        SketchEntityId(10),
        SketchEntityId(20),
    );
    assert!(
        moved > 0.0,
        "expected end-adjacent CV to align via point-on-line"
    );
    let cv2 = get_pt(&recipe, SketchEntityId(2)).expect("cv 2");
    assert!(cv2[1].abs() < 1e-12, "CV 2 must align, got {cv2:?}");
}

#[test]
fn shared_constraint_on_unrelated_line_does_not_falsely_connect_spline() {
    let mut recipe = distinct_end_connected_recipe();
    recipe.points.push(pt(7, [0.0, 0.0, 0.0]));
    recipe.points.push(pt(8, [5.0, 0.0, 0.0]));
    recipe.lines.push(line_entity(21, 7, 8));
    recipe.constraints.push(coincident(30, 3, 21));
    recipe.constraints.push(coincident(31, 5, 21));
    let ends = [SketchEntityId(5), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), ends),
        None
    );
}

#[test]
fn closed_loop_spline_prefers_exact_last_id_over_coincident_first() {
    let recipe = SpatialSketchRecipe {
        points: vec![
            pt(1, [2.0, 0.0, 0.0]),
            pt(2, [1.0, 1.0, 0.0]),
            pt(3, [2.0, 0.0, 0.0]),
            pt(4, [4.0, 0.0, 0.0]),
        ],
        splines: vec![spline_entity(10, &[1, 2, 3])],
        lines: vec![line_entity(20, 3, 4)],
        ..Default::default()
    };
    let ends = [SketchEntityId(3), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), ends),
        Some((SketchEntityId(3), SketchEntityId(2)))
    );
}

#[test]
fn disconnected_spline_returns_none_and_leaves_cvs_unchanged() {
    let mut recipe = end_connected_recipe();
    recipe.points.push(pt(5, [10.0, 0.0, 0.0]));
    recipe.points.push(pt(6, [12.0, 0.0, 0.0]));
    recipe.lines = vec![line_entity(20, 5, 6)];
    let ends = [SketchEntityId(5), SketchEntityId(6)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), ends),
        None
    );
    let moved = align_one_spline_to_line(
        &mut recipe,
        &BTreeSet::new(),
        SketchEntityId(10),
        SketchEntityId(20),
    );
    assert_eq!(moved, 0.0);
    assert_eq!(get_pt(&recipe, SketchEntityId(2)), Some([1.0, 1.0, 0.0]));
}

#[test]
fn exact_first_id_does_not_flip_when_free_end_passes_near_opposite_line_end() {
    let recipe = SpatialSketchRecipe {
        points: vec![
            pt(1, [0.0, 0.0, 0.0]),
            pt(2, [1.0, 2.0, 0.0]),
            pt(3, [4.0, 0.0, 0.0]),
            pt(4, [4.0, 0.0, 0.0]),
        ],
        splines: vec![spline_entity(10, &[1, 2, 3])],
        lines: vec![line_entity(20, 1, 4)],
        ..Default::default()
    };
    let ends = [SketchEntityId(1), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), ends),
        Some((SketchEntityId(1), SketchEntityId(2)))
    );
}

fn coincident(id: u64, point: u64, curve: u64) -> SpatialSketchCoincident {
    SpatialSketchCoincident {
        id: SketchEntityId(id),
        point: SketchEntityId(point),
        curve: SketchEntityId(curve),
        hidden: false,
        external_sketch: None,
    }
}

#[test]
fn wire_closed_loop_spline_resolves_last_joint_via_coincident_constraint() {
    let mut recipe = distinct_end_connected_recipe();
    recipe.points[0].position = [2.0, 0.0, 0.0];
    recipe.constraints.push(coincident(30, 3, 5));
    let ends = [SketchEntityId(5), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), ends),
        Some((SketchEntityId(3), SketchEntityId(2)))
    );
}

#[test]
fn wire_coincident_on_first_overrides_free_end_within_coarse_tol() {
    let recipe = SpatialSketchRecipe {
        points: vec![
            pt(1, [0.0, 0.0, 0.0]),
            pt(2, [1.0, 2.0, 0.0]),
            pt(3, [4.0, 0.0, 0.0]),
            pt(4, [4.0, 0.0, 0.0]),
            pt(5, [5e-6, 0.0, 0.0]),
        ],
        splines: vec![spline_entity(10, &[1, 2, 3])],
        lines: vec![line_entity(20, 5, 4)],
        constraints: vec![coincident(30, 5, 1)],
        ..Default::default()
    };
    let ends = [SketchEntityId(5), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), ends),
        Some((SketchEntityId(1), SketchEntityId(2)))
    );
}

#[test]
fn wire_coincident_resolves_joint_across_multipass_drift_above_1e_5() {
    let mut recipe = distinct_end_connected_recipe();
    recipe.points[4].position = [2.05, 0.0, 0.0];
    recipe.constraints.push(coincident(30, 3, 5));
    let ends = [SketchEntityId(5), SketchEntityId(4)];
    assert_eq!(
        spline_joint_cvs(&recipe, SketchEntityId(10), SketchEntityId(20), ends),
        Some((SketchEntityId(3), SketchEntityId(2)))
    );
}

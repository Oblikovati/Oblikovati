// SPDX-License-Identifier: GPL-2.0-only
//! Each kind of 3D sketch geometry has a copy at a distance (#4405).
use super::{SpatialSketch, place, sketches};
use crate::sketch::SketchEntityId;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const DISTANCE: [f64; 3] = [1.5, -2.0, 0.25];

fn copied(geometry: Value, ids: &[u64]) -> (SpatialSketch, Vec<u64>) {
    let (sketches, mut allocator) = sketches(geometry);
    let ids: BTreeSet<u64> = ids.iter().copied().collect();
    let source = &sketches.spatial_sketches()[0];
    let made = source.with_entities_copied_at(&ids, DISTANCE, &mut allocator);
    made.expect("copied")
}

fn assert_moved(source: &[[f64; 3]], copy: &[[f64; 3]]) {
    assert!(!source.is_empty());
    assert_eq!(source.len(), copy.len());
    for (at, found) in source.iter().zip(copy) {
        let error = (0..3).map(|i| (at[i] + DISTANCE[i] - found[i]).abs());
        let error = error.fold(0.0, f64::max);
        assert!(error < 1e-9, "{at:?} + {DISTANCE:?} is not {found:?}");
    }
}

#[test]
fn a_point_has_a_copy() {
    let (sketch, created) = copied(json!({}), &[5]);
    let copy = place(&sketch, SketchEntityId(created[0]));
    assert_moved(&[place(&sketch, SketchEntityId(5))], &[copy]);
}

#[test]
fn lines_with_a_common_point_have_copies_with_a_common_point() {
    let lines = json!({"lines": [
        {"id": 10, "endpoints": [1, 2]}, {"id": 11, "endpoints": [2, 3]}
    ]});
    let (sketch, created) = copied(lines, &[10, 11]);
    assert_eq!(created.len(), 2);
    let ends = |row: usize| sketch.lines()[row].endpoints.map(|id| place(&sketch, id));
    assert_moved(&ends(0), &ends(2));
    assert_moved(&ends(1), &ends(3));
    assert_eq!(
        sketch.lines()[2].endpoints[1],
        sketch.lines()[3].endpoints[0]
    );
}

#[test]
fn an_arc_has_a_copy() {
    let arc = json!({"arcs": [{
        "id": 10, "center": 4, "start": 2, "end": 3, "normal": [0.0, 0.0, 1.0],
        "radius": 1.0, "sweep_radians": std::f64::consts::FRAC_PI_2
    }]});
    let (sketch, created) = copied(arc, &[10]);
    assert_eq!(created, [sketch.arcs()[1].id.0]);
    let path = |row: usize| {
        let arc = &sketch.arcs()[row];
        let [center, start] = [arc.center, arc.start].map(|id| place(&sketch, id));
        arc.sample_points(center, start, 16)
    };
    assert_moved(&path(0), &path(1));
}

#[test]
fn a_circle_has_a_copy() {
    let circle = json!({"circles": [{"id": 10, "center": [2.0, 1.0, 0.0],
        "normal": [0.0, 0.0, 1.0], "x_axis": [1.0, 0.0, 0.0], "radius": 0.5}]});
    let (sketch, created) = copied(circle, &[10]);
    assert_eq!(created, [sketch.circles()[1].id.0]);
    let path = |row: usize| sketch.circles()[row].sample_points(8);
    assert_moved(&path(0), &path(1));
}

#[test]
fn a_helix_keeps_its_winding_and_its_start_angle() {
    let helix = json!({"helices": [{"id": 11, "axis_start": [1.0, 0.0, 0.0],
        "axis_end": [1.0, 0.0, 4.0], "start_point": [2.0, 0.0, 0.0], "diameter": 2.0,
        "pitch": 1.0, "revolutions": 2.5, "taper_radians": 0.1, "start_angle_radians": 0.7}]});
    let (sketch, created) = copied(helix, &[11]);
    assert_eq!(created, [sketch.helices()[1].id.0]);
    let turns = |row: usize| sketch.helices()[row].sample_points(12).expect("helix");
    assert_moved(&turns(0), &turns(1));
}

#[test]
fn each_kind_of_spline_has_a_copy_with_its_handles() {
    for kind in ["Interpolation", "ControlVertex"] {
        let spline = json!({
            "splines": [{"id": 10, "control_vertices": [1, 3, 5, 2], "kind": kind}]
        });
        let (sketch, created) = copied(spline, &[10]);
        assert_eq!(created, [sketch.splines()[1].id.0]);
        let path = |row: usize| {
            let samples = sketch.sample_spline_points(&sketch.splines()[row], 12);
            samples.expect(kind)
        };
        assert_moved(&path(0), &path(1));
    }
    let handled = json!({
        "splines": [{"id": 10, "control_vertices": [1, 3, 5], "kind": "Interpolation"}],
        "spline_handles": [{"id": 11, "spline": 10, "fit_point_index": 0,
            "tangent": [0.0, 1.0, 0.0], "weight": 1.5}]
    });
    let (sketch, _) = copied(handled, &[10]);
    let handles = sketch.recipe().spline_handles;
    assert_eq!(handles.len(), 2);
    assert_eq!(handles[0].tangent, handles[1].tangent);
}

#[test]
fn an_equation_curve_in_each_coordinate_system_has_a_copy() {
    for system in ["Cartesian", "Cylindrical", "Spherical"] {
        let curve = json!({"equation_curves": [{
            "id": 10, "coordinate_system": system, "expr_1": "10+t", "expr_2": "t/2",
            "expr_3": "3*t", "t_min": 0.0, "t_max": 2.0, "start_point": 1, "end_point": 5
        }]});
        let (sketch, _) = copied(curve, &[10]);
        let path = |row: usize| {
            let samples = sketch.equation_curves()[row].sample_points(9);
            samples.expect(system)
        };
        assert_moved(&path(0), &path(1));
    }
}

/// These copies are free curves, because the model has no edge there.
#[test]
fn each_curve_of_the_model_has_a_copy() {
    let path = [[1.0, 0.0, 0.0], [1.5, 0.5, 0.0], [2.0, 1.0, 0.0]];
    let curves = json!({
        "included_curves": [{"id": 10, "endpoints": [1, 3], "samples": path,
            "source_edge_key": [1, 2]}],
        "intersection_curves": [{"id": 11, "endpoints": [1, 2]}],
        "curves_on_face": [{"id": 12, "ordinal": 1, "face_index": 0, "fit_points": [1, 3, 5]}],
        "silhouette_curves": [{"id": 13, "ordinal": 1, "body_name": "Solid1",
            "direction_label": "Z Axis", "direction": [0.0, 0.0, 1.0],
            "segments": [[[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]]}]
    });
    let (sketch, created) = copied(curves, &[10, 11, 12, 13]);
    let copies = &sketch.included_curves()[1..];
    let ids: Vec<u64> = copies.iter().map(|copy| copy.id.0).collect();
    assert_eq!((created.len(), created), (4, ids));
    assert_moved(&path, &copies[0].samples);
    assert!(copies.iter().all(|copy| copy.source_edge_key.is_empty()));
}

#[test]
fn a_wrong_distance_or_entity_is_refused() {
    let refused = |ids: &[u64], distance| {
        let (sketches, mut allocator) = sketches(json!({}));
        let ids: BTreeSet<u64> = ids.iter().copied().collect();
        let source = &sketches.spatial_sketches()[0];
        let result = source.with_entities_copied_at(&ids, distance, &mut allocator);
        result.expect_err("refused").to_string()
    };
    assert!(refused(&[1, 99], DISTANCE).contains("99"));
    assert!(refused(&[1], [f64::NAN, 0.0, 0.0]).contains("finite"));
}

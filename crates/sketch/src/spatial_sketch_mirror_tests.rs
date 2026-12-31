// SPDX-License-Identifier: GPL-2.0-only
use super::super::{SpatialSketch, SpatialSketchRecipe};
use crate::DocumentSketches;
use oblikovati_foundation::RecipeIdAllocator;
use serde_json::{Value, json};

const YZ: [[f64; 3]; 2] = [[0.0; 3], [1.0, 0.0, 0.0]];
/// No axis of the model is parallel to the normal of this plane.
const OBLIQUE: [[f64; 3]; 2] = [[1.0, 2.0, 0.5], [2.0, -1.0, 3.0]];

/// The open sketch has the points 1 to 5 and the rows of `geometry`.
fn sketches(geometry: Value) -> (DocumentSketches, RecipeIdAllocator) {
    let mut sketch = json!({
        "id": 1, "name": null, "lines": [], "visible": true, "editing": true,
        "points": [
            {"id": 1, "position": [1.0, 0.0, 0.0]}, {"id": 2, "position": [3.0, 0.0, 0.0]},
            {"id": 3, "position": [2.0, 1.0, 0.0]}, {"id": 4, "position": [2.0, 0.0, 0.0]},
            {"id": 5, "position": [4.0, 2.0, 1.0]}
        ]
    });
    let rows = geometry.as_object().expect("rows").clone();
    sketch.as_object_mut().expect("sketch").extend(rows);
    let recipe: SpatialSketchRecipe = serde_json::from_value(sketch).expect("recipe");
    let mut sketches = DocumentSketches::default();
    let sketch = SpatialSketch::from_recipe(&recipe).expect("sketch");
    sketches.add_spatial(sketch).expect("new sketch");
    let mut allocator = RecipeIdAllocator::default();
    while allocator.allocate().expect("free identity") < 100 {}
    (sketches, allocator)
}

fn mirror(geometry: Value, ids: &[u64], plane: [[f64; 3]; 2]) -> (SpatialSketch, Vec<u64>) {
    let (mut sketches, mut allocator) = sketches(geometry);
    let ids = ids.iter().copied().collect();
    let created = sketches.mirror_spatial_entities(&ids, plane, &mut allocator);
    let created = created.expect("mirrored");
    (sketches.spatial_sketches()[0].clone(), created)
}

/// The place on the other side of `plane`, computed with the foot on the plane.
fn opposite(at: [f64; 3], [origin, normal]: [[f64; 3]; 2]) -> [f64; 3] {
    let square: f64 = normal.iter().map(|it| it * it).sum();
    let along: f64 = (0..3).map(|i| (at[i] - origin[i]) * normal[i]).sum();
    std::array::from_fn(|i| at[i] - 2.0 * along / square * normal[i])
}

fn assert_mirrored(source: &[[f64; 3]], copy: &[[f64; 3]], plane: [[f64; 3]; 2]) {
    assert_eq!(source.len(), copy.len());
    for (at, copied) in source.iter().zip(copy) {
        let expected = opposite(*at, plane);
        let error = (0..3).map(|i| (expected[i] - copied[i]).abs());
        let error = error.fold(0.0, f64::max);
        assert!(error < 1e-9, "{at:?}: {expected:?} is not {copied:?}");
    }
}

fn place(sketch: &SpatialSketch, id: crate::sketch::SketchEntityId) -> [f64; 3] {
    sketch.point(id).expect("point").position
}

#[test]
fn lines_with_a_common_point_have_copies_with_a_common_point() {
    let lines = json!({"lines": [
        {"id": 10, "endpoints": [1, 2]}, {"id": 11, "endpoints": [2, 3], "construction": true}
    ]});
    let (sketch, created) = mirror(lines, &[10, 11], YZ);
    let [_, _, first, second] = sketch.lines() else {
        panic!("4 lines expected, got {:?}", sketch.lines());
    };
    assert_eq!(created, [first.id.0, second.id.0]);
    assert_eq!(first.endpoints[1], second.endpoints[0]);
    assert!(!first.construction && second.construction);
    assert_eq!(place(&sketch, first.endpoints[1]), [-3.0, 0.0, 0.0]);
    assert_eq!(sketch.points().len(), 8);
}

#[test]
fn a_point_alone_has_a_copy() {
    let (sketch, created) = mirror(json!({}), &[5], OBLIQUE);
    let copy = crate::sketch::SketchEntityId(created[0]);
    assert_mirrored(&[[4.0, 2.0, 1.0]], &[place(&sketch, copy)], OBLIQUE);
}

#[test]
fn an_arc_goes_through_the_mirrored_places() {
    let arc = json!({"arcs": [{
        "id": 10, "center": 4, "start": 2, "end": 3, "normal": [0.0, 0.0, 1.0],
        "radius": 1.0, "sweep_radians": std::f64::consts::FRAC_PI_2
    }]});
    let (sketch, _) = mirror(arc, &[10], OBLIQUE);
    let path = |row: usize| {
        let arc = &sketch.arcs()[row];
        let [center, start] = [arc.center, arc.start].map(|id| place(&sketch, id));
        arc.sample_points(center, start, 16)
    };
    assert_mirrored(&path(0), &path(1), OBLIQUE);
}

#[test]
fn a_circle_and_a_helix_keep_their_shape() {
    let round = json!({
        "circles": [{"id": 10, "center": [2.0, 1.0, 0.0], "normal": [0.0, 0.0, 1.0],
            "x_axis": [1.0, 0.0, 0.0], "radius": 0.5}],
        "helices": [{"id": 11, "axis_start": [1.0, 0.0, 0.0], "axis_end": [1.0, 0.0, 4.0],
            "start_point": [2.0, 0.0, 0.0], "diameter": 2.0, "pitch": 1.0, "revolutions": 2.5,
            "taper_radians": 0.1, "start_angle_radians": 0.7}]
    });
    let (sketch, _) = mirror(round, &[10, 11], OBLIQUE);
    let turns = |row: usize| sketch.helices()[row].sample_points(12).expect("helix");
    assert_mirrored(&turns(0), &turns(1), OBLIQUE);
    let [source, copy] = sketch.circles() else {
        panic!("2 circles expected, got {:?}", sketch.circles());
    };
    assert_mirrored(&[source.center], &[copy.center], OBLIQUE);
    assert_eq!(source.radius, copy.radius);
    // The seam of the circle is a place on it, thus it shows the plane and the start.
    assert_mirrored(
        &[source.sample_points(8)[0]],
        &[copy.sample_points(8)[0]],
        OBLIQUE,
    );
}

#[test]
fn a_spline_and_its_handle_have_copies() {
    let spline = json!({
        "splines": [{"id": 10, "control_vertices": [1, 3, 5], "kind": "Interpolation"}],
        "spline_handles": [{"id": 11, "spline": 10, "fit_point_index": 0,
            "tangent": [0.0, 1.0, 0.0], "weight": 1.5}]
    });
    let (sketch, _) = mirror(spline, &[10], OBLIQUE);
    let path = |row: usize| {
        let samples = sketch.sample_spline_points(&sketch.splines()[row], 12);
        samples.expect("spline")
    };
    assert_mirrored(&path(0), &path(1), OBLIQUE);
}

#[test]
fn an_equation_curve_in_each_coordinate_system_has_exact_equations() {
    for system in ["Cartesian", "Cylindrical", "Spherical"] {
        let curve = json!({"equation_curves": [{
            "id": 10, "coordinate_system": system, "expr_1": "10+t", "expr_2": "t/2",
            "expr_3": "3*t", "t_min": 0.0, "t_max": 2.0, "start_point": 1, "end_point": 5
        }]});
        let (sketch, _) = mirror(curve, &[10], OBLIQUE);
        let path = |row: usize| {
            sketch.equation_curves()[row]
                .sample_points(9)
                .expect(system)
        };
        assert_mirrored(&path(0), &path(1), OBLIQUE);
    }
}

#[test]
fn a_mirror_across_an_origin_plane_keeps_short_equations() {
    let curve = json!({"equation_curves": [{
        "id": 10, "coordinate_system": "Cartesian", "expr_1": "t", "expr_2": "0",
        "expr_3": "t", "t_min": 0.0, "t_max": 1.0, "start_point": 1, "end_point": 5
    }]});
    let (sketch, _) = mirror(curve, &[10], YZ);
    let copy = &sketch.equation_curves()[1];
    let texts = [&copy.expr_1, &copy.expr_2, &copy.expr_3];
    assert_eq!(texts, ["(-1)*(t)", "(0)", "(t)"]);
}

#[test]
fn the_copy_of_a_curve_of_the_model_does_not_follow_the_model() {
    let path = [[1.0, 0.0, 0.0], [1.5, 0.5, 0.0], [2.0, 1.0, 0.0]];
    let curves = json!({
        "included_curves": [{"id": 10, "endpoints": [1, 3], "samples": path,
            "source_edge_key": [1, 2]}],
        "intersection_curves": [{"id": 11, "endpoints": [1, 2]}],
        "curves_on_face": [{"id": 12, "ordinal": 1, "face_index": 0, "fit_points": [1, 3, 5]}],
        "silhouette_curves": [{"id": 13, "ordinal": 1, "body_name": "Solid1",
            "direction_label": "Z Axis", "direction": [0.0, 0.0, 1.0],
            "segments": [[[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]], [[2.0, 0.0, 0.0], [2.0, 1.0, 0.0]]]}]
    });
    let (sketch, created) = mirror(curves, &[10, 11, 12, 13], OBLIQUE);
    let copies = &sketch.included_curves()[1..];
    assert_eq!(created.len(), 5, "a silhouette of two parts has two copies");
    let is_free = |it: &&super::super::SpatialSketchIncludedCurve| {
        it.link_broken && it.source_edge_key.is_empty()
    };
    assert_eq!(copies.iter().filter(is_free).count(), 5);
    assert_mirrored(&path, &copies[0].samples, OBLIQUE);
    let on_face = &sketch.curves_on_face()[0];
    let on_face = sketch.curve_on_face_samples(on_face).expect("path");
    assert_mirrored(&on_face, &copies[2].samples, OBLIQUE);
}

#[test]
fn a_wrong_plane_or_entity_changes_nothing() {
    let line = json!({"lines": [{"id": 10, "endpoints": [1, 2]}]});
    let refused = |ids: &[u64], plane| {
        let (mut sketches, mut allocator) = sketches(line.clone());
        let before = sketches.spatial_sketches()[0].clone();
        let ids = ids.iter().copied().collect();
        let result = sketches.mirror_spatial_entities(&ids, plane, &mut allocator);
        assert_eq!(sketches.spatial_sketches()[0], before);
        result.expect_err("refused").to_string()
    };
    assert!(refused(&[10, 99], YZ).contains("99"));
    assert!(refused(&[], YZ).contains("expected points or curves"));
    assert!(refused(&[10], [[0.0; 3]; 2]).contains("nonzero normal"));
}

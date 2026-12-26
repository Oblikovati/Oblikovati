// SPDX-License-Identifier: GPL-2.0-only
//! The outline of a body comes from the exact faces and edges, not from the display mesh (#4397).
use super::{EvaluatedPart, surface_pick_tests::part_with};
use crate::{document::PartDocument, kernel::PrismMeshOptions};
use oblikovati_api::wire::ProjectSilhouetteArgs;
use oblikovati_foundation::PlanarCurve;
use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};
use serde_json::{Value, json};
use std::f64::consts::PI;

type Curve = (Option<[[f64; 3]; 2]>, Vec<[f64; 3]>);

fn cylinder() -> Value {
    json!({"kind": "cylinderCone", "bottom": [0, 0, 0], "top": [0, 0, 2],
        "bottomRadius": 1.0, "topRadius": 1.0})
}

fn sphere() -> Value {
    json!({"kind": "sphere", "center": [1, 2, 3], "radius": 1.5})
}

fn outline(part: &EvaluatedPart, direction: [f64; 3]) -> Vec<Curve> {
    let body = part.live_body_slots()[0];
    part.body_outline(body, direction).unwrap()
}

fn gap(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

fn length(path: &[[f64; 3]]) -> f64 {
    path.array_windows().map(|&[a, b]| gap(a, b)).sum()
}

/// Each point of a round curve is on the circle, and the curve has the full length.
fn assert_circle((round, path): &Curve, center: [f64; 3], radius: f64) {
    let [at, _] = round.expect("a round curve");
    assert!(gap(at, center) < 1e-9, "{at:?}, expected {center:?}");
    assert!(
        path.iter()
            .all(|&on| (gap(on, center) - radius).abs() < 1e-9)
    );
    // The chords are a small part shorter than the circle.
    let ratio = length(path) / (2.0 * PI * radius);
    assert!(ratio > 0.99 && ratio < 1.0 + 1e-9, "{ratio}");
}

#[test]
fn a_cylinder_from_each_side_gives_two_lines() {
    let (_, part) = part_with(&cylinder());
    // The seam of the cylinder is at the angle 0, thus it is on the outline for the view along Y.
    for angle in [0.0, 0.3, 0.5 * PI, 2.0, PI, 1.5 * PI] {
        let direction = [f64::cos(angle), f64::sin(angle), 0.0];
        let curves = outline(&part, direction);
        assert_eq!(curves.len(), 2, "{angle}: {curves:?}");
        for (round, path) in &curves {
            assert!(round.is_none() && path.len() == 2, "{path:?}");
            assert!((length(path) - 2.0).abs() < 1e-9, "{path:?}");
            let across = path[0][0].mul_add(direction[0], path[0][1] * direction[1]);
            assert!(
                across.abs() < 1e-6,
                "{path:?}: expected the side of the cylinder"
            );
            assert!(
                (path[0][0].hypot(path[0][1]) - 1.0).abs() < 1e-9,
                "{path:?}"
            );
        }
    }
}

#[test]
fn a_cylinder_along_its_axis_gives_the_circle_of_the_near_end() {
    let (_, part) = part_with(&cylinder());
    for (z, height) in [(1.0, 2.0), (-1.0, 0.0)] {
        let curves = outline(&part, [0.0, 0.0, z]);
        assert_eq!(curves.len(), 1, "{curves:?}");
        assert_circle(&curves[0], [0.0, 0.0, height], 1.0);
    }
}

#[test]
fn an_oblique_cylinder_gives_a_closed_outline_of_lines_and_half_circles() {
    let (_, part) = part_with(&cylinder());
    let curves = outline(&part, [1.0, 0.2, 1.0]);
    let (arcs, lines): (Vec<_>, Vec<_>) = curves.iter().partition(|it| it.0.is_some());
    assert_eq!((arcs.len(), lines.len()), (2, 2), "{curves:?}");
    for (_, arc) in arcs {
        assert!((length(arc) - PI).abs() < 1e-2, "{}", length(arc));
    }
}

#[test]
fn a_sphere_gives_one_circle_from_each_direction() {
    let (_, part) = part_with(&sphere());
    let directions = [
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 2.0, 3.0],
    ];
    for direction in directions {
        let curves = outline(&part, direction);
        assert_eq!(curves.len(), 1, "{direction:?}: {curves:?}");
        assert_circle(&curves[0], [1.0, 2.0, 3.0], 1.5);
    }
}

#[test]
fn a_box_gives_the_border_of_the_side_that_is_seen() {
    let (_, part) = part_with(&json!({"kind": "block", "min": [0, 0, 0], "max": [2, 3, 4]}));
    let top = outline(&part, [0.0, 0.0, 1.0]);
    assert_eq!(top.len(), 4, "{top:?}");
    let mut points = top.iter().flat_map(|(_, path)| path);
    assert!(points.all(|at| (at[2] - 4.0).abs() < 1e-9), "{top:?}");
    let corner = outline(&part, [1.0, 1.0, 1.0]);
    assert_eq!(corner.len(), 6, "{corner:?}");
}

#[test]
fn a_direction_without_length_is_refused() {
    let (_, part) = part_with(&cylinder());
    let body = part.live_body_slots()[0];
    for direction in [[0.0; 3], [f64::NAN, 0.0, 1.0]] {
        let cause = part.body_outline(body, direction).unwrap_err().to_string();
        assert!(cause.contains("not zero"), "{cause}");
    }
}

/// The projection of the body on a sketch in the XZ plane.
fn flat_outline((doc, part): (&PartDocument, &EvaluatedPart)) -> Vec<PlanarCurve> {
    let args = ProjectSilhouetteArgs {
        face_ref: "all".into(),
        ..Default::default()
    };
    part.silhouette_curves(doc, &args).unwrap()
}

fn add_xz_sketch(doc: &mut PartDocument) {
    let options = SketchPlaneOptions::default();
    let plane = SketchPlane::new([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], options);
    let empty = json!({"version": 5, "points": [], "lines": [], "circles": [], "arcs": [],
        "constraints": [], "entity_order": [], "construction_curves": [], "centerlines": [],
        "dimension_placements": []});
    let empty = Sketch2D::from_recipe(&serde_json::from_value(empty).unwrap());
    doc.add_sketch("View", plane.unwrap(), empty.unwrap())
        .unwrap();
}

#[test]
fn the_display_resolution_does_not_change_an_outline() {
    for (shape, count) in [(cylinder(), 2), (sphere(), 1)] {
        let at_resolution = |chord_error: f64, angular_error: f64| {
            let (mut doc, part) = part_with(&shape);
            add_xz_sketch(&mut doc);
            let options = PrismMeshOptions {
                chord_error,
                angular_error,
            };
            let faces = part.tessellate_body(part.live_body_slots()[0], options);
            let facets: usize = faces.unwrap().iter().map(|face| face.triangles.len()).sum();
            let space = outline(&part, [0.0, 1.0, 0.0]);
            (facets, space, flat_outline((&doc, &part)))
        };
        let (coarse, fine) = (at_resolution(0.2, 1.0), at_resolution(0.001, 0.05));
        assert!(coarse.0 < fine.0, "{} and {} facets", coarse.0, fine.0);
        assert_eq!((coarse.1.len(), coarse.2.len()), (count, count));
        assert_eq!(coarse.1, fine.1);
        assert_eq!(format!("{:?}", coarse.2), format!("{:?}", fine.2));
    }
}

#[test]
fn the_numbers_of_edges_and_vertices_give_exact_entities_and_end() {
    let (_, part) = part_with(&json!({"kind": "block", "min": [0, 0, 0], "max": [2, 3, 4]}));
    let edges = (0..).map_while(|number| part.numbered_edge(number).unwrap());
    let mut keys: Vec<_> = edges.collect();
    assert_eq!(keys.len(), 12);
    assert!(
        keys.iter()
            .all(|key| part.edge_path(key).unwrap().1.len() == 2)
    );
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), 12);
    let points = (0..).map_while(|number| part.numbered_vertex(number).unwrap());
    let points: Vec<_> = points.collect();
    assert_eq!(points.len(), 8);
    let is_corner = |at: &[f64; 3]| {
        let sizes = [2.0, 3.0, 4.0];
        at.iter()
            .zip(sizes)
            .all(|(part, size)| part.abs() < 1e-6 || (part - size).abs() < 1e-6)
    };
    assert!(points.iter().all(is_corner), "{points:?}");
    let faces = part.body_face_keys(part.live_body_slots()[0]).unwrap();
    assert_eq!(faces.len(), 6);
}

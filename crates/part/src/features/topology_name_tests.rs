// SPDX-License-Identifier: GPL-2.0-only
//! The names of faces, edges and corners are in the files of the users, thus each byte of them and
//! the entity that it names must stay (#4405). The digests come from the state before the names of
//! large meshes became faster.
use super::{Fixture, fixture};
use crate::{
    eval::EvaluatedPart,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingOperation},
    },
    surfacing::NurbsCurve3D,
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;
use std::fmt::Write;

pub(super) type Triangle = [[f64; 3]; 3];

/// The number of names of all bodies, and the FNV-1a digest of each name with the place of its
/// entity in steps of 0.01 mm.
fn names_of(part: &mut Fixture) -> (usize, u64) {
    let lines = name_lines(&part.eval.evaluate(&mut part.doc).unwrap());
    (lines.len(), digest(&lines))
}

/// Each name with the place of its entity, for all bodies in their order.
pub(super) fn name_lines(part: &EvaluatedPart) -> Vec<String> {
    let (scope, document) = (part.scope(), part.document_guid());
    let mut lines = Vec::new();
    for body in part.evaluation().ordered_bodies() {
        lines.push(format!(
            "{:02x?}",
            body.body_reference_key(scope, document).unwrap()
        ));
        for key in body.face_reference_keys(scope, document).unwrap() {
            let at = body.face_bounds_center(scope, document, &key).unwrap();
            lines.push(format!("{key:02x?} {:?}", steps(at)));
        }
        for key in body.subentity_reference_keys(scope, document).unwrap() {
            let at = body.subentity_point(scope, document, &key).unwrap();
            lines.push(format!("{key:02x?} {:?}", steps(at)));
        }
    }
    lines
}

fn steps(at: [f64; 3]) -> [i64; 3] {
    at.map(|part| (part * 1e3).round() as i64)
}

fn digest(lines: &[String]) -> u64 {
    let bytes = lines.iter().flat_map(|line| line.bytes().chain(*b"\n"));
    bytes.fold(0xcbf2_9ce4_8422_2325, |sum, byte| {
        (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Waves on `cells` x `cells` squares of 1 cm from `x`, without the squares that `is_hole` names.
pub(super) fn sheet(cells: usize, x: f64, is_hole: fn(usize, usize) -> bool) -> Vec<Triangle> {
    let at = |i: usize, j: usize| {
        let x = x + i as f64;
        [x, j as f64, 0.3 * (x * 0.7).sin()]
    };
    let squares = (0..cells * cells).map(|square| (square / cells, square % cells));
    let kept = squares.filter(|(i, j)| !is_hole(*i, *j));
    kept.flat_map(|(i, j)| {
        let [a, b, c, d] = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
        [[a, b, c], [a, c, d]]
    })
    .collect()
}

/// A corner with 24 triangles; its name has a digest of its edges, because they are more than 16.
fn fan(x: f64) -> Vec<Triangle> {
    let rim = |step: u32| {
        let turn = f64::from(step % 24) * std::f64::consts::TAU / 24.0;
        [x + 2.0 * turn.cos(), 2.0 * turn.sin(), 0.0]
    };
    let all = (0..24).map(|step| [[x, 0.0, 1.0], rim(step), rim(step + 1)]);
    all.collect()
}

pub(super) fn mesh_part(triangles: &[Triangle]) -> Fixture {
    let mut text = String::from("solid mesh\n");
    for corners in triangles {
        text.push_str("facet normal 0 0 0\nouter loop\n");
        for [x, y, z] in corners {
            writeln!(text, "vertex {x:.9} {y:.9} {z:.9}").unwrap();
        }
        text.push_str("endloop\nendfacet\n");
    }
    let mut part = fixture();
    part.add(
        "mesh",
        json!({ "path": text + "endsolid mesh\n", "solid": false }),
    );
    part
}

#[test]
fn a_small_mesh_with_two_shells_and_a_hole_keeps_its_names() {
    let mut triangles = sheet(4, 0.0, |i, j| (i, j) == (1, 2));
    triangles.extend(sheet(2, 20.0, |_, _| false));
    assert_eq!(
        names_of(&mut mesh_part(&triangles)),
        (144, 0x0e6c_7e7d_afbc_8dd6)
    );
}

#[test]
fn a_medium_mesh_with_a_corner_of_many_edges_keeps_its_names() {
    let mut triangles = sheet(24, 0.0, |i, j| (9..12).contains(&i) && (4..9).contains(&j));
    triangles.extend(fan(40.0));
    assert_eq!(
        names_of(&mut mesh_part(&triangles)),
        (3576, 0x5d30_f4e0_b052_1c75)
    );
}

#[test]
fn a_box_with_two_fillets_keeps_its_names() {
    let mut part = fixture();
    part.add_box();
    let edge = |x: f64, y: f64| json!({ "midpoint": [x, y, 1.0], "direction": [0.0, 0.0, -1.0] });
    let edges = json!([edge(1.0, 0.0), edge(2.0, 1.0)]);
    part.add("fillet", json!({ "edgesGeom": edges, "radius": "2 mm" }));
    assert_eq!(names_of(&mut part), (39, 0x4d72_a12f_1aca_a7e0));
}

#[test]
fn a_sweep_along_a_path_keeps_its_names() {
    let mut path = Sketch2D::default();
    for (id, at) in (21..).zip([[1.0, 0.0], [1.0, 3.0]]) {
        path.add_point(SketchEntityId(id), at).unwrap();
    }
    let ends = [SketchEntityId(21), SketchEntityId(22)];
    path.add_line(SketchEntityId(23), ends).unwrap();
    let mut part = fixture();
    part.doc
        .add_sketch("Path", SketchPlane::xz(), path)
        .unwrap();
    let args = json!({ "sketchIndex": 0, "profileIndex": 0, "pathSketchIndex": 1, "pathIndex": 0 });
    part.add("sweep", args);
    assert_eq!(names_of(&mut part), (27, 0xd7f9_0d2a_14ce_09fd));
}

#[test]
fn a_pattern_of_bodies_keeps_its_names() {
    let mut part = fixture();
    part.add_box();
    let source = part.doc.features().features()[0].name().to_owned();
    let args = json!({ "sourceFeatures": [source], "countX": 3, "stepX": [1.0, 0.0, 0.0] });
    part.add("patternRectangular", args);
    assert_eq!(names_of(&mut part), (59, 0x82b6_c0a8_4f82_5a68));
}

/// The two ends of a line have the same edge, thus their names have a number.
#[test]
fn a_free_curve_keeps_the_numbered_names_of_its_ends() {
    let curve = NurbsCurve3D::line([0.0; 3], [2.0, 1.0, 0.0]);
    let operation = SurfacingOperation::Curve3D {
        kind: SurfacingCurveKind::CvCurve,
        curve,
    };
    let definition = SurfacingFeatureDefinition::new(operation).unwrap();
    let mut part = fixture();
    let definition = PartFeatureDefinition::Surfacing(Box::new(definition));
    part.doc.append_feature("Line", definition).unwrap();
    assert_eq!(names_of(&mut part), (4, 0x64a2_4fb0_8aee_d15e));
}

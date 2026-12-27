// SPDX-License-Identifier: GPL-2.0-only
//! Positions, lines, and normals between the assembly and a placed component.
use crate::{
    AssemblyDocument, AssemblyEvaluationService, ComponentSnapshotRegistry, EvaluatedOccurrence,
    slices_tests::sample_cube_part,
};
use oblikovati_foundation::{DocumentId, Vec3};

/// A quarter turn about Z with X twice as long, then a move to (10, 0, 0).
const PLACEMENT: [f64; 16] = [
    0.0, -1.0, 0.0, 10.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

fn placed_cube() -> EvaluatedOccurrence {
    let mut document = AssemblyDocument::new(DocumentId::new(70).unwrap(), "Frame");
    let placement = PLACEMENT.to_vec();
    document
        .place_occurrence("Cube:1", "cube.opd", placement)
        .unwrap();
    let mut parts = ComponentSnapshotRegistry::new();
    parts.insert_part("cube.opd", sample_cube_part(71));
    let mut service = AssemblyEvaluationService::new();
    let evaluated = service.evaluate_full(&document, &parts).unwrap();
    evaluated.occurrences()[0].clone()
}

fn assert_near(actual: [f64; 3], expected: [f64; 3]) {
    let distance = Vec3::dist(actual, expected);
    assert!(distance < 1e-12, "{actual:?}, expected {expected:?}");
}

#[test]
fn a_line_of_the_assembly_goes_to_the_frame_of_the_component_and_back() {
    let cube = placed_cube();
    assert_near(cube.point_in_assembly([1.0, 2.0, 3.0]), [8.0, 2.0, 3.0]);
    let ([start, along], stretch) = cube.line_in_component([[8.0, 2.0, 3.0], [0.0, 1.0, 0.0]]);
    assert_near(start, [1.0, 2.0, 3.0]);
    assert_near(along, [1.0, 0.0, 0.0]);
    assert_eq!(stretch, 0.5, "one unit of the assembly is half a unit here");
    let further = Vec3::add(start, Vec3::scale(along, 4.0 * stretch));
    assert_near(cube.point_in_assembly(further), [8.0, 6.0, 3.0]);
}

#[test]
fn a_normal_stays_square_to_its_plane_after_a_scale() {
    let cube = placed_cube();
    let normal = cube.normal_in_assembly([1.0, 1.0, 0.0]);
    assert_near([Vec3::norm(normal), 0.0, 0.0], [1.0, 0.0, 0.0]);
    let origin = cube.point_in_assembly([0.0; 3]);
    let in_plane = Vec3::sub(cube.point_in_assembly([1.0, -1.0, 0.0]), origin);
    assert!(Vec3::dot(normal, in_plane).abs() < 1e-12, "{normal:?}");
}

#[test]
fn the_inverse_of_a_placement_takes_the_component_back_to_its_own_frame() {
    let cube = placed_cube();
    let back = crate::inverse_placement(&PLACEMENT);
    let own = crate::compose_placements(&back, &PLACEMENT);
    let mesh = oblikovati_part::PrismMeshOptions {
        chord_error: 0.01,
        angular_error: 0.1,
    };
    let in_own_frame = cube.triangles_placed_at(&own, mesh).unwrap();
    let shown = cube.triangles_placed_at(&PLACEMENT, mesh).unwrap();
    assert!(!shown.is_empty());
    for (own, world) in in_own_frame.iter().zip(&shown) {
        assert_near(cube.point_in_assembly(own[0]), world[0]);
    }
}

#[test]
fn a_reflected_placement_keeps_outward_triangle_winding() {
    let cube = placed_cube();
    let mirror_x: [f64; 16] = [
        -1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let mesh = oblikovati_part::PrismMeshOptions {
        chord_error: 0.01,
        angular_error: 0.1,
    };
    let tris = cube.triangles_placed_at(&mirror_x, mesh).unwrap();
    let signed_vol6: f64 = tris
        .iter()
        .map(|[a, b, c]| Vec3::dot(*a, Vec3::cross(*b, *c)))
        .sum();
    assert!(
        signed_vol6 > 0.0,
        "reflected mesh must stay outward-wound, got 6*vol={signed_vol6}"
    );
}

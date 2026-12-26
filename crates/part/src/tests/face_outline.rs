// SPDX-License-Identifier: GPL-2.0-only
//! The outline of each type of surface comes from the B-rep, not from facets (#4397).
use crate::kernel::{
    TransientBrepRegistry, body_queries::collect_unique_shapes, edge_projection::project_edge,
    face_outline::face_outline,
};
use martensite_tkg3d::top_abs::ShapeEnum;
use oblikovati_api::wire::CreatePrimitiveArgs;
use oblikovati_foundation::PlanarCurve;

const TOL: f64 = crate::tolerances::CONFUSION_TOL;

/// The outline of all faces along +Y, on the XZ plane.
fn outline(primitive: CreatePrimitiveArgs) -> Vec<PlanarCurve> {
    let mut registry = TransientBrepRegistry::new();
    let handle = registry.create_primitive(&primitive).unwrap().handle;
    let shape = registry.shape(handle).unwrap();
    let mut curves = Vec::new();
    for face in collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape).unwrap() {
        for edge in face_outline(&face, [0.0, 1.0, 0.0]).unwrap().interior {
            curves.push(project_edge(&edge, &|[x, _, z]| Ok([x, z]), 1e-2).unwrap());
        }
    }
    PlanarCurve::join(curves, TOL)
}

fn cone(bottom_radius: f64, top_radius: f64) -> CreatePrimitiveArgs {
    CreatePrimitiveArgs {
        kind: "cylinderCone".into(),
        bottom: Some(vec![0.0; 3]),
        top: Some(vec![0.0, 0.0, 4.0]),
        bottom_radius,
        top_radius,
        ..Default::default()
    }
}

fn segment_xs(curves: &[PlanarCurve]) -> Vec<[f64; 2]> {
    let ends = curves.iter().map(|curve| match curve {
        PlanarCurve::Segment { start, end } if start[1] < end[1] => [start[0], end[0]],
        PlanarCurve::Segment { start, end } => [end[0], start[0]],
        other => panic!("expected a segment, got {other:?}"),
    });
    let mut ends: Vec<_> = ends.collect();
    ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
    ends
}

fn assert_xs(found: &[[f64; 2]], expected: &[[f64; 2]]) {
    assert_eq!(found.len(), expected.len(), "{found:?}");
    for (a, b) in found.iter().flatten().zip(expected.iter().flatten()) {
        assert!((a - b).abs() < TOL, "{found:?}, expected {expected:?}");
    }
}

#[test]
fn a_cylinder_and_a_cone_have_two_lines() {
    let cylinder = outline(cone(1.5, 1.5));
    assert_xs(&segment_xs(&cylinder), &[[-1.5, -1.5], [1.5, 1.5]]);
    let tapered = segment_xs(&outline(cone(2.0, 1.0)));
    assert_xs(&tapered, &[[-2.0, -1.0], [2.0, 1.0]]);
}

#[test]
fn a_sphere_has_one_circle() {
    let curves = outline(CreatePrimitiveArgs {
        kind: "sphere".into(),
        center: Some(vec![1.0, 2.0, 3.0]),
        radius: 2.5,
        ..Default::default()
    });
    let [PlanarCurve::Arc(circle)] = curves.as_slice() else {
        panic!("expected one arc, got {curves:?}");
    };
    assert!(circle.is_circular() && circle.is_closed());
    assert!((circle.radii[0] - 2.5).abs() < TOL);
    assert!((circle.center[0] - 1.0).hypot(circle.center[1] - 3.0) < TOL);
}

#[test]
fn a_torus_from_the_side_has_curves_on_its_outline() {
    let curves = outline(CreatePrimitiveArgs {
        kind: "torus".into(),
        center: Some(vec![0.0; 3]),
        axis: Some(vec![0.0, 0.0, 1.0]),
        major_radius: 5.0,
        minor_radius: 1.0,
        ..Default::default()
    });
    let points: Vec<_> = curves.iter().flat_map(|c| c.display_points(1e-2)).collect();
    let reach = points.iter().fold(0.0_f64, |far, p| far.max(p[0].abs()));
    assert!((reach - 6.0).abs() < 1e-3, "reach {reach}: {curves:?}");
    // Each point is on a tube circle, or on the top line or the bottom line of the torus.
    for [x, z] in points {
        let on_tube = ((x.abs() - 5.0).hypot(z) - 1.0).abs() < 1e-4;
        assert!(on_tube || (z.abs() - 1.0).abs() < 1e-4, "point {x}, {z}");
    }
}

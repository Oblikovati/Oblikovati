// SPDX-License-Identifier: GPL-2.0-only
//! Focused unit tests for Wave 2A Martensite deliverables:
//! G8 tight `precise: true` rangeBox on 0-face NURBS wires & curved surfaces,
//! G8 B-spline edge stroker (> 2 samples on S-curve), G1 NURBS read-back, and G2 curvature.

use super::{
    compute_surface_curvature, curve_curvature_and_normal, range_box, sample_edge_polyline,
    shape_to_brep_model,
};
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::ncollection::{Array1, Array2};
use martensite_tkg3d::geom::{GeomBSplineCurve, GeomBSplineSurface};
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace, BRepBuilderAPIMakeWire,
};

fn make_cubic_s_curve_edge() -> Shape {
    // Cubic Bezier S-curve: P0=(0,0,0), P1=(1,10,0), P2=(2,-10,0), P3=(3,0,0).
    // Control polygon spans y in [-10, 10], but exact curve extremum is |y| = 10*sqrt(3)/6 ≈ 2.88675.
    let pts = [
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, 10.0, 0.0),
        Point3::new(2.0, -10.0, 0.0),
        Point3::new(3.0, 0.0, 0.0),
    ];
    let poles = Array1::from_shared(&pts, 1);
    let knots_slice = [0.0, 1.0];
    let mults_slice = [4, 4];
    let knots = Array1::from_shared(&knots_slice, 1);
    let mults = Array1::from_shared(&mults_slice, 1);
    let curve = GeomBSplineCurve::new(&poles, &knots, &mults, 3, false).expect("bspline curve");
    let handle = martensite_tkernel::standard::Handle::new(curve).cast();
    let edge = BRepBuilderAPIMakeEdge::from_curve(&handle)
        .expect("make edge")
        .edge()
        .expect("edge");
    Shape::from(edge)
}

fn make_domed_nurbs_face() -> Shape {
    // Bicubic Bezier dome: outer border at z=0, interior 4 poles at z=10.
    // Exact center height at (u=0.5, v=0.5) is (3/4)^2 * 10 = 5.625 (NOT 10.0).
    let mut poles = Array2::with_bounds(1, 4, 1, 4).expect("poles array");
    for iu in 1..=4 {
        for iv in 1..=4 {
            let x = (iu - 1) as f64;
            let y = (iv - 1) as f64;
            let z = if (2..=3).contains(&iu) && (2..=3).contains(&iv) {
                10.0
            } else {
                0.0
            };
            poles
                .set_value(iu, iv, Point3::new(x, y, z))
                .expect("set pole");
        }
    }
    let k_slice = [0.0, 1.0];
    let m_slice = [4, 4];
    let uk = Array1::from_shared(&k_slice, 1);
    let vk = Array1::from_shared(&k_slice, 1);
    let um = Array1::from_shared(&m_slice, 1);
    let vm = Array1::from_shared(&m_slice, 1);
    let surf = GeomBSplineSurface::new(&poles, (&uk, &um), (&vk, &vm), (3, 3), (false, false))
        .expect("bspline");
    let handle = martensite_tkernel::standard::Handle::new(surf).cast();
    let face = BRepBuilderAPIMakeFace::from_surface(&handle, 1e-6)
        .expect("make face")
        .face()
        .expect("face");
    Shape::from(face)
}

#[test]
fn g8_precise_bounds_tight_on_zero_face_nurbs_wire() {
    let edge_shape = make_cubic_s_curve_edge();
    let edge = martensite_tkbrep::topods::edge(&edge_shape).expect("edge");
    let wire = BRepBuilderAPIMakeWire::from_edge(&edge)
        .expect("wire")
        .wire()
        .expect("wire shape");
    let wire_shape = Shape::from(wire);

    let [xmin, ymin, zmin, xmax, ymax, zmax] =
        range_box::surface_trimmed_aabb(&wire_shape, true).expect("precise wire aabb");
    let expected_y = 10.0 * 3.0_f64.sqrt() / 6.0;
    assert!((xmin - 0.0).abs() < 1e-4, "xmin={xmin}");
    assert!((xmax - 3.0).abs() < 1e-4, "xmax={xmax}");
    assert!(
        (ymax - expected_y).abs() < 1e-3,
        "expected tight ymax ≈ {expected_y}, got {ymax} (control polygon is 10.0)"
    );
    assert!(
        (ymin + expected_y).abs() < 1e-3,
        "expected tight ymin ≈ {}, got {ymin}",
        -expected_y
    );
    assert!(zmin.abs() < 1e-6 && zmax.abs() < 1e-6);
}

#[test]
fn g8_precise_bounds_tight_on_curved_nurbs_surface() {
    let face_shape = make_domed_nurbs_face();
    let [xmin, ymin, zmin, xmax, ymax, zmax] =
        range_box::surface_trimmed_aabb(&face_shape, true).expect("precise surface aabb");
    assert!((xmin - 0.0).abs() < 1e-3 && (xmax - 3.0).abs() < 1e-3);
    assert!((ymin - 0.0).abs() < 1e-3 && (ymax - 3.0).abs() < 1e-3);
    assert!(zmin.abs() < 1e-3, "zmin={zmin}");
    assert!(
        (zmax - 5.625).abs() < 0.05 && zmax < 6.0,
        "expected tight domed zmax ≈ 5.625 (control polygon is 10.0), got {zmax}"
    );
}

#[test]
fn g8_bspline_edge_stroker_subdivides_curved_s_spline() {
    let edge_shape = make_cubic_s_curve_edge();
    let pts = sample_edge_polyline(&edge_shape, 0.05).expect("strokes");
    assert!(
        pts.len() > 2,
        "curved B-spline must not stop at 2 endpoints, got {} points",
        pts.len()
    );
    let max_y = pts.iter().map(|p| p[1].abs()).fold(0.0_f64, f64::max);
    assert!(
        max_y > 2.5,
        "expected S-curve stroke points to capture lobe amplitude (~2.88), got max |y|={max_y}"
    );
}

#[test]
fn g1_shape_to_brep_model_extracts_nurbs_face_and_edges() {
    let face_shape = make_domed_nurbs_face();
    let def = shape_to_brep_model(&face_shape, false, true).expect("to definition");
    assert!(!def.solid);
    assert_eq!(def.faces.len(), 1);
    assert_eq!(def.faces[0].surface.kind, "bspline");
    let bs = def.faces[0]
        .surface
        .bspline
        .as_ref()
        .expect("bspline payload");
    assert_eq!(bs.degree_u, 3);
    assert_eq!(bs.degree_v, 3);
    assert_eq!(bs.poles_u, 4);
    assert_eq!(bs.poles_v, 4);
    assert_eq!(bs.poles.len(), 16);
    assert!(def.edges.iter().all(|e| e.curve.kind == "bspline"));
}

#[test]
fn g2_differential_curvature_math_matches_circle_and_cylinder() {
    // Circle of radius R=5: d1=(0, 5, 0), d2=(-5, 0, 0) -> kappa = 1/5 = 0.2, normal = (-1, 0, 0).
    let (kappa, normal) = curve_curvature_and_normal([0.0, 5.0, 0.0], [-5.0, 0.0, 0.0]);
    assert!((kappa - 0.2).abs() < 1e-12, "kappa={kappa}");
    assert!((normal[0] + 1.0).abs() < 1e-12 && normal[1].abs() < 1e-12);

    // Cylinder of radius R=4 along Z: S(u,v) = (4 cos u, 4 sin u, v) at u=0.
    // du=(0,4,0), dv=(0,0,1), duu=(-4,0,0), duv=(0,0,0), dvv=(0,0,0), N=(1,0,0).
    let c = compute_surface_curvature(
        [0.0, 4.0, 0.0],
        [0.0, 0.0, 1.0],
        [-4.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    );
    assert!(c.gaussian.abs() < 1e-12, "gaussian={}", c.gaussian);
    assert!((c.mean.abs() - 0.125).abs() < 1e-12, "mean={}", c.mean);
    assert!(
        (c.k1.abs().max(c.k2.abs()) - 0.25).abs() < 1e-12,
        "k1={}, k2={}",
        c.k1,
        c.k2
    );
}

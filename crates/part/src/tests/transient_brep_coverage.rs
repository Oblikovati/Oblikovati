// SPDX-License-Identifier: GPL-2.0-only
//! Behavioral coverage tests for `TransientBrepRegistry`, transient B-Rep ops,
//! geometric congruence, and analytic + NURBS `create_from_definition` builders.

use crate::feature::{FeatureId, non_parametric_base::*};
use crate::identity::{DocumentGuid, RecipeIdAllocator};
use crate::kernel::{
    CertifiedNamedSolidEvaluator, NamedSolid, PrismResolution, PrismResolutionPolicy,
    TransientBrepRegistry,
};
use crate::tests::harness::TestHistory;
use crate::tests::sketch_prism::fixtures::selected_prism_document;
use oblikovati_api::types::{
    BrepBodyDefinition, BrepCurveDef, BrepEdgeDef, BrepLumpDef, BrepVertexDef, BrepWireDef,
};
use oblikovati_api::wire::CreatePrimitiveArgs;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
use std::str::FromStr;

fn approx(a: f64, e: f64, tol: f64) {
    assert!((a - e).abs() <= tol, "expected {e} ± {tol}, got {a}");
}

fn p_box(min: [f64; 3], max: [f64; 3]) -> CreatePrimitiveArgs {
    CreatePrimitiveArgs {
        kind: "block".into(),
        min: Some(min.to_vec()),
        max: Some(max.to_vec()),
        ..Default::default()
    }
}

fn p_cyl(r1: f64, r2: f64, h: f64) -> CreatePrimitiveArgs {
    CreatePrimitiveArgs {
        kind: "cylinderCone".into(),
        bottom: Some(vec![0.; 3]),
        top: Some(vec![0., 0., h]),
        bottom_radius: r1,
        top_radius: r2,
        ..Default::default()
    }
}

fn p_sph(radius: f64) -> CreatePrimitiveArgs {
    CreatePrimitiveArgs {
        kind: "sphere".into(),
        center: Some(vec![0.; 3]),
        radius,
        ..Default::default()
    }
}

fn p_tor(major_radius: f64, minor_radius: f64) -> CreatePrimitiveArgs {
    CreatePrimitiveArgs {
        kind: "torus".into(),
        center: Some(vec![0.; 3]),
        axis: Some(vec![0., 0., 1.]),
        major_radius,
        minor_radius,
        ..Default::default()
    }
}

fn build_named_box() -> (TestHistory, DocumentGuid, NamedSolid) {
    let g = DocumentGuid::from_str("33333333-4444-4555-8666-777777777701").unwrap();
    let snap = selected_prism_document();
    let ids = RecipeIdAllocator::restore(None, snap.parameters.ids()).unwrap();
    let h = TestHistory::new(snap, ids).unwrap();
    let pol = PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-6,
        sew: 1e-5,
        angular: 1e-5,
        display_chordal: 1e-2,
        display_angular: 0.25,
        maximum_tolerance: 1e-3,
    });
    let mut ev = CertifiedNamedSolidEvaluator::with_policy(&h, g, pol);
    let solid = h
        .snapshot()
        .evaluate_part_features(&mut ev)
        .unwrap()
        .into_body(FeatureId(1))
        .unwrap();
    (h, g, solid)
}

fn seg(a: [f64; 3], b: [f64; 3], s: i32, e: i32) -> BrepEdgeModel {
    let pts = Some(vec![a[0], a[1], a[2], b[0], b[1], b[2]]);
    let curve = BrepCurveModel {
        kind: "lineSegment".into(),
        points: pts,
        ..Default::default()
    };
    BrepEdgeModel {
        curve,
        start_vertex: s,
        end_vertex: e,
        associative_id: 0,
    }
}

fn arc(
    c: [f64; 3],
    n: [f64; 3],
    r: [f64; 3],
    radius: f64,
    sweep_angle: f64,
    s: i32,
    e: i32,
) -> BrepEdgeModel {
    let curve = BrepCurveModel {
        kind: "arc".into(),
        center: Some(c.to_vec()),
        normal: Some(n.to_vec()),
        ref_dir: Some(r.to_vec()),
        radius,
        sweep_angle,
        ..Default::default()
    };
    BrepEdgeModel {
        curve,
        start_vertex: s,
        end_vertex: e,
        associative_id: 0,
    }
}

fn surf(k: &str, radius: f64, half_angle: f64, major: f64, minor: f64) -> BrepSurfaceModel {
    BrepSurfaceModel {
        kind: k.into(),
        origin: Some(vec![0.; 3]),
        normal: (k == "plane").then(|| vec![0., 0., 1.]),
        axis: matches!(k, "cylinder" | "cone" | "torus").then(|| vec![0., 0., 1.]),
        radius,
        half_angle,
        major_radius: major,
        minor_radius: minor,
        bspline: None,
    }
}

fn patch(
    pts: &[[f64; 3]],
    edges: Vec<BrepEdgeModel>,
    surface: BrepSurfaceModel,
    uses: &[(i32, bool)],
) -> BrepBodyModel {
    let v = |p: &[f64; 3]| BrepVertexModel {
        position: p.to_vec(),
        associative_id: 0,
    };
    let eu = |&(edge, opposed)| BrepEdgeUseModel {
        edge,
        opposed,
        pcurve: None,
    };
    let lp = BrepLoopModel {
        uses: uses.iter().map(eu).collect(),
    };
    let face = BrepFaceModel {
        surface,
        loops: vec![lp],
        ..Default::default()
    };
    BrepBodyModel {
        vertices: pts.iter().map(v).collect(),
        edges,
        faces: vec![face],
        ..Default::default()
    }
}

fn rev_quad(r0: f64, r1: f64, z1: f64, s: BrepSurfaceModel) -> BrepBodyModel {
    let (z, x) = ([0., 0., 1.], [1., 0., 0.]);
    let pts = [[r0, 0., 0.], [0., r0, 0.], [0., r1, z1], [r1, 0., z1]];
    let es = vec![
        arc([0.; 3], z, x, r0, FRAC_PI_2, 0, 1),
        seg(pts[1], pts[2], 1, 2),
        arc([0., 0., z1], z, x, r1, FRAC_PI_2, 3, 2),
        seg(pts[3], pts[0], 3, 0),
    ];
    patch(
        &pts,
        es,
        s,
        &[(0, false), (1, false), (2, true), (3, false)],
    )
}

fn free_wire_def(z: f64) -> BrepBodyDefinition {
    let v = |x, id| BrepVertexDef {
        position: Some(vec![x, 0., z]),
        associative_id: id,
    };
    let curve = BrepCurveDef {
        kind: "lineSegment".into(),
        points: Some(vec![0., 0., z, 2., 0., z]),
        ..Default::default()
    };
    let e0 = BrepEdgeDef {
        curve,
        start_vertex: 0,
        end_vertex: 1,
        associative_id: 1,
    };
    let lump = BrepLumpDef {
        shells: None,
        wires: Some(vec![BrepWireDef {
            edges: Some(vec![0]),
        }]),
    };
    BrepBodyDefinition {
        solid: false,
        vertices: Some(vec![v(0., 1), v(2., 2)]),
        edges: Some(vec![e0]),
        faces: None,
        lumps: Some(vec![lump]),
    }
}

#[test]
fn primitives_lifecycle_transforms_and_booleans() {
    let mut r = TransientBrepRegistry::new();
    assert!(r.list_handles().is_empty() && r.describe(1).is_err());
    assert!(r.shape_for_handle(1).is_err());

    let blk = r.create_primitive(&p_box([0.; 3], [2.; 3])).unwrap();
    assert!(blk.handle == 1 && blk.stats.solid && blk.stats.faces == 6);
    approx(blk.stats.volume, 8., 1e-4);
    assert!(r.definition_for_handle(blk.handle).is_err() && r.shape_for_handle(blk.handle).is_ok());

    let c1 = r.create_primitive(&p_cyl(1., 1., 4.)).unwrap();
    let c2 = r.create_primitive(&p_cyl(2., 0., 3.)).unwrap();
    let sp = r.create_primitive(&p_sph(1.5)).unwrap();
    let tor = r.create_primitive(&p_tor(3., 1.)).unwrap();
    approx(c1.stats.volume, 4. * PI, 1e-2);
    approx(c2.stats.volume, 4. * PI, 1e-2);
    approx(sp.stats.volume, 4. / 3. * PI * 3.375, 2e-2);
    approx(tor.stats.volume, 2. * PI * PI * 3., 5e-2);
    assert_eq!(r.list_handles(), vec![1, 2, 3, 4, 5]);
    approx(r.describe(1).unwrap().stats.volume, 8., 1e-4);

    let bad_b = CreatePrimitiveArgs {
        min: Some(vec![0., 0.]),
        ..p_box([0.; 3], [1.; 3])
    };
    let bad_k = CreatePrimitiveArgs {
        kind: "pyramid".into(),
        ..Default::default()
    };
    for arg in [
        &bad_k,
        &bad_b,
        &p_cyl(1., 1., 0.),
        &p_cyl(0., 0., 2.),
        &p_sph(-1.),
        &p_tor(0., 1.),
    ] {
        assert!(r.create_primitive(arg).is_err());
    }

    let tool = r.copy_handle(blk.handle).unwrap().handle;
    assert!(r.copy_handle(999).is_err());
    let tm = [
        1., 0., 0., 1., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    let rm = [
        0., -1., 0., 0., 1., 0., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    let sm = [
        2., 0., 0., 0., 0., 2., 0., 0., 0., 0., 2., 0., 0., 0., 0., 1.,
    ];
    approx(r.transform(tool, &tm).unwrap().stats.volume, 8., 1e-4);
    let rc = r.copy_handle(blk.handle).unwrap().handle;
    approx(r.transform(rc, &rm).unwrap().stats.volume, 8., 1e-4);
    approx(r.transform(rc, &sm).unwrap().stats.volume, 64., 1e-3);
    assert!(r.transform(rc, &[1.; 4]).is_err() && r.transform(rc, &[f64::NAN; 16]).is_err());
    assert!(r.transform(rc, &[0.; 16]).is_err() && r.transform(999, &tm).is_err());

    for (op, exp) in [("union", 12.), ("difference", 4.), ("intersect", 4.)] {
        let blank = r.copy_handle(blk.handle).unwrap().handle;
        let out = r.boolean_with_handle(blank, tool, op).unwrap();
        approx(out.stats.volume, exp, 1e-3);
    }
    assert!(r.boolean_with_handle(blk.handle, tool, "xor").is_err());
    assert!(r.boolean_with_handle(999, tool, "union").is_err());
    assert!(r.boolean_with_handle(blk.handle, 999, "union").is_err());

    let (h, g, nbox) = build_named_box();
    let dc = r.copy_named_solid(&nbox, &h, g).unwrap();
    approx(dc.stats.volume, 24., 1e-4);
    let fk = nbox.face_wire_key_at(&h, g, 0).unwrap();
    let del = r.delete_faces(dc.handle, &[fk], false).unwrap();
    assert_eq!(del.stats.faces, 5);
    let blank = r
        .create_primitive(&p_box([2., 0., 0.], [6., 3., 2.]))
        .unwrap()
        .handle;
    let cut = r
        .boolean_with_named_solid(blank, &nbox, &h, g, "difference")
        .unwrap();
    approx(cut.stats.volume, 12., 1e-3);

    r.delete(tor.handle).unwrap();
    assert!(r.delete(tor.handle).is_err() && !r.list_handles().contains(&tor.handle));
}

#[test]
fn ops_section_delete_silhouette_offset_ruled_imprint_and_identical() {
    let mut r = TransientBrepRegistry::new();
    let b1 = r.create_primitive(&p_box([0.; 3], [2.; 3])).unwrap().handle;
    let b2 = r
        .create_primitive(&p_box([1., 0., 0.], [3., 2., 2.]))
        .unwrap()
        .handle;
    let far = r
        .create_primitive(&p_box([10., 0., 0.], [14., 3., 2.]))
        .unwrap()
        .handle;

    let z = [0., 0., 1.];
    let sec = r.section_with_plane(b1, Some(&z), Some(&z)).unwrap();
    for w in sec.wires.as_ref().unwrap() {
        for p in w.points.as_ref().unwrap().as_chunks::<3>().0 {
            approx(p[2], 1., 1e-4);
        }
    }
    let miss = r
        .section_with_plane(b1, Some(&[0., 0., 50.]), Some(&z))
        .unwrap();
    assert!(miss.wires.is_none());
    assert!(r.section_with_plane(b1, Some(&z), Some(&[0.; 3])).is_err());
    assert!(r.section_with_plane(b1, Some(&[0., 0.]), Some(&z)).is_err());

    let dc = r.copy_handle(b1).unwrap().handle;
    let d1 = r.delete_faces(dc, &["face:0".into()], false).unwrap();
    assert!(!d1.stats.solid && d1.stats.faces == 5);
    let d2 = r.delete_faces(dc, &["1".into(), "2".into()], true).unwrap();
    assert_eq!(d2.stats.faces, 2);
    assert!(
        r.delete_faces(dc, &["0".into(), "1".into()], false)
            .is_err()
    );
    assert!(r.delete_faces(dc, &["face:99".into()], false).is_err());

    let cyl = r.create_primitive(&p_cyl(1., 1., 4.)).unwrap().handle;
    let sph = r.create_primitive(&p_sph(1.)).unwrap().handle;
    let x = [1., 0., 0.];
    for (h, dir, bnd) in [
        (cyl, x, true),
        (cyl, x, false),
        (sph, z, false),
        (b1, z, true),
    ] {
        let s = r.silhouette(h, "face:0", Some(&dir), bnd).unwrap();
        assert!(s.wires.is_some());
    }
    assert!(r.silhouette(cyl, "face:0", Some(&[0.; 3]), false).is_err());
    assert!(r.silhouette(cyl, "face:99", Some(&x), false).is_err());

    let f0 = ["face:0".into()];
    let f01 = ["face:0".into(), "face:1".into()];
    assert_eq!(r.offset_faces(b1, &f0, 0.5, false).unwrap().stats.faces, 1);
    assert_eq!(r.offset_faces(b1, &f01, 0.25, true).unwrap().stats.faces, 2);
    assert!(r.offset_faces(b1, &f0, f64::NAN, false).is_err());
    assert!(r.offset_faces(b1, &["face:99".into()], 0.5, false).is_err());

    let w1 = r.create_from_definition(&free_wire_def(0.)).unwrap();
    let w2 = r.create_from_definition(&free_wire_def(2.)).unwrap();
    assert!(w1.issues.is_none() && w2.issues.is_none());
    let ruled = r.ruled_surface(w1.handle, 0, w2.handle, 0).unwrap();
    assert!(ruled.stats.faces >= 1);
    assert!(r.ruled_surface(w1.handle, 9, w2.handle, 0).is_err());
    assert!(r.ruled_surface(999, 0, w2.handle, 0).is_err());

    let imp = r.imprint(b1, b2).unwrap();
    assert!(imp.one_touched_face_keys.is_some() && imp.one_imprinted_edge_keys.is_some());
    assert!(imp.two_touched_face_keys.is_some() && imp.two_imprinted_edge_keys.is_some());
    let disj = r.imprint(b1, far).unwrap();
    assert!(disj.one_touched_face_keys.is_none() && disj.one_imprinted_edge_keys.is_none());
    assert!(r.imprint(999, b2).is_err());

    let id = r
        .identical_bodies(&[b1, b2, far], 1e-4, true, true)
        .unwrap();
    assert_eq!(id.groups.unwrap(), vec![Some(vec![0, 1]), Some(vec![2])]);
    let id0 = r.identical_bodies(&[b1, b2], 0., false, false).unwrap();
    assert_eq!(id0.groups.unwrap(), vec![Some(vec![0, 1])]);
    assert!(r.identical_bodies(&[b1, 999], 1e-4, true, true).is_err());
}

#[test]
fn definition_builds_analytic_and_bspline_surfaces_and_validates() {
    let mut r = TransientBrepRegistry::new();
    let (o, z, x, y) = ([0.; 3], [0., 0., 1.], [1., 0., 0.], [0., 1., 0.]);

    // 1. Planar face with inner hole, polyline edge, param_reversed, associative_id
    let mut pl: BrepBodyModel = serde_json::from_str(
        r#"{"vertices":[{"position":[0,0,0]},{"position":[4,0,0]},{"position":[4,4,0]},{"position":[0,4,0]},{"position":[1,1,0]},{"position":[1,3,0]},{"position":[3,3,0]},{"position":[3,1,0]}],
            "edges":[{"startVertex":0,"endVertex":1,"curve":{"kind":"polyline","points":[0,0,0,2,0,0,4,0,0]}}],
            "faces":[{"surface":{"kind":"plane","origin":[0,0,0],"normal":[0,0,1]},"paramReversed":true,"associativeId":7,"loops":[{"uses":[{"edge":0},{"edge":1},{"edge":2},{"edge":3}]},{"uses":[{"edge":4},{"edge":5},{"edge":6},{"edge":7}]}]}],
            "lumps":[{"shells":[{"faces":[0]}]}]}"#,
    )
    .unwrap();
    let verts = &pl.vertices;
    let p = |i: usize| [verts[i].position[0], verts[i].position[1], 0.];
    let mut extra = Vec::new();
    for (a, b) in [(1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 7), (7, 4)] {
        extra.push(seg(p(a), p(b), a as i32, b as i32));
    }
    pl.edges.extend(extra);
    let r_pl = r.create_from_model_definition(&pl).unwrap();
    assert!(r_pl.issues.is_none() && r_pl.stats.faces == 1);
    assert_eq!(r.definition_for_handle(r_pl.handle).unwrap(), &pl);

    // 2. Full-circle disk, 3. Cylinder, 4. Cone, 5. Sphere, 6. Torus
    let disk = patch(
        &[[2., 0., 0.]],
        vec![arc(o, z, x, 2., TAU, 0, 0)],
        surf("plane", 0., 0., 0., 0.),
        &[(0, false)],
    );
    let cyl = rev_quad(2., 2., 4., surf("cylinder", 2., 0., 0., 0.));
    let cone = rev_quad(2., 4., 2., surf("cone", 2., FRAC_PI_4, 0., 0.));
    let sph_e = vec![
        arc(o, z, x, 3., FRAC_PI_2, 0, 1),
        arc(o, x, y, 3., FRAC_PI_2, 1, 2),
        arc(o, y, z, 3., FRAC_PI_2, 2, 0),
    ];
    let sph = patch(
        &[[3., 0., 0.], [0., 3., 0.], [0., 0., 3.]],
        sph_e,
        surf("sphere", 3., 0., 0., 0.),
        &[(0, false), (1, false), (2, false)],
    );
    let tor_e = vec![
        arc(o, z, x, 5., FRAC_PI_2, 0, 1),
        arc([0., 4., 0.], x, y, 1., FRAC_PI_2, 1, 2),
        arc([0., 0., 1.], z, x, 4., FRAC_PI_2, 3, 2),
        arc([4., 0., 0.], [0., -1., 0.], x, 1., FRAC_PI_2, 0, 3),
    ];
    let tor = patch(
        &[[5., 0., 0.], [0., 5., 0.], [0., 4., 1.], [4., 0., 1.]],
        tor_e,
        surf("torus", 0., 0., 4., 1.),
        &[(0, false), (1, false), (2, true), (3, true)],
    );
    for m in [disk, cyl, cone, sph, tor] {
        let out = r.create_from_model_definition(&m).unwrap();
        assert!(out.issues.is_none() && out.stats.faces == 1);
    }

    // 7. BSpline face + 3D BSpline wire + 2D curve-on-surface
    let bsp: BrepBodyModel = serde_json::from_str(
        r#"{"vertices":[{"position":[0,-1,0]},{"position":[2,-1,0]}],
            "edges":[{"startVertex":0,"endVertex":1,"curve":{"kind":"bspline","bspline":{"degree":1,"poles":[{"x":0,"y":-1,"z":0},{"x":2,"y":-1,"z":0}],"knots":[0,0,1,1]}}}],
            "faces":[{"surface":{"kind":"bspline","bspline":{"degreeU":1,"degreeV":1,"polesU":2,"polesV":2,"poles":[{"x":0,"y":0,"z":0},{"x":0,"y":2,"z":0},{"x":2,"y":0,"z":0},{"x":2,"y":2,"z":1}],"knotsU":[0,0,1,1],"knotsV":[0,0,1,1]}},"curvesOnSurface":[{"degree":1,"poles":[{"x":0.2,"y":0.2},{"x":0.8,"y":0.8}],"knots":[0,0,1,1]}]}],
            "lumps":[{"shells":[{"faces":[0]}],"wires":[{"edges":[0]}]}]}"#,
    )
    .unwrap();
    let rb = r.create_from_model_definition(&bsp).unwrap();
    assert!(rb.issues.is_none() && rb.stats.faces == 1 && rb.stats.wires == 2);

    // 8. Validation refusals across empty, vertex, edge, surface, and lump checks
    let empty = r
        .create_from_model_definition(&BrepBodyModel::default())
        .unwrap();
    assert!(empty.handle == 0 && empty.issues.is_some());
    let bad: BrepBodyModel = serde_json::from_str(
        r#"{"vertices":[{"position":[0,1]}],
            "edges":[{"startVertex":-1,"endVertex":5,"curve":{"kind":"lineSegment"}},{"startVertex":0,"endVertex":0,"curve":{"kind":"arc"}},{"startVertex":0,"endVertex":0,"curve":{"kind":"bspline"}},{"startVertex":0,"endVertex":0,"curve":{"kind":"spiral"}}],
            "faces":[{"surface":{"kind":"plane"},"loops":[{"uses":[]}]},{"surface":{"kind":"cylinder"}},{"surface":{"kind":"cone"}},{"surface":{"kind":"sphere"}},{"surface":{"kind":"torus"}},{"surface":{"kind":"bspline"}},{"surface":{"kind":"klein"},"loops":[{"uses":[{"edge":99}]}]}],
            "lumps":[{"shells":[{"faces":[99]}],"wires":[{"edges":[99]}]}]}"#,
    )
    .unwrap();
    let res = r.create_from_model_definition(&bad).unwrap();
    assert!(res.handle == 0 && res.issues.as_ref().unwrap().len() >= 15);
}

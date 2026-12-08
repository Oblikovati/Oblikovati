// SPDX-License-Identifier: GPL-2.0-only
//! Coverage tests for body queries, differential/NURBS read-back, spatial queries,
//! strokes, work-plane/axis queries, cut edges, base views, and capture/rebind.

use crate::feature::{
    FeatureId,
    fillet::FilletDefinition,
    sketch_prism::{SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection},
    work_axis::WorkAxisLine,
    work_geometry::DatumLength,
};
use crate::identity::{DocumentGuid, RecipeIdAllocator, ReferenceEnvelope};
use crate::kernel::body_queries::{
    EDGE_EVAL_CLOSEST_POINT, EDGE_EVAL_CURVATURE, EDGE_EVAL_POINT, EDGE_EVAL_SECOND_DERIVATIVE,
    EDGE_EVAL_TANGENT, FACE_EVAL_CURVATURE, FACE_EVAL_SECOND_DERIVATIVES,
    compute_surface_curvature, curve_curvature_and_normal, shape_to_brep_model,
};
use crate::kernel::prism::named::base_view::{
    DrawingAuxiliaryFrameSpec, DrawingBaseViewSpec, drawing_base_view_bodies,
    drawing_base_view_solids,
};
use crate::kernel::{
    AnalyticEdgeAxisKind, CertifiedNamedSolidEvaluator, CutEdgeCurve2D, NamedSolid,
    PrismResolution, PrismResolutionPolicy, capture_full_named_candidate,
    validate_full_named_snapshot,
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions};
use crate::tests::harness::{TestHistory, document_snapshot};
use crate::tests::sketch_prism::fixtures::selected_prism_document;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Axis2, Direction3, Point3};
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeCone, BRepPrimAPIMakeOneAxis, BRepPrimAPIMakeSphere, BRepPrimAPIMakeTorus,
};
use oblikovati_api::types::{BASE_VIEW_FRONT, BASE_VIEW_ISO, BaseViewOrientation};
use oblikovati_api::wire::{
    FACE_EVAL_CLOSEST_POINT, FACE_EVAL_NORMAL_AT_PARAM, FACE_EVAL_POINT_AT_PARAM,
    FACE_EVAL_TANGENTS,
};
use oblikovati_sketch::DocumentSketchId;
use std::str::FromStr;

fn guid() -> DocumentGuid {
    DocumentGuid::from_str("11111111-2222-4333-8444-555555555501").unwrap()
}

fn policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-6,
        sew: 1e-5,
        angular: 1e-5,
        display_chordal: 1e-2,
        display_angular: 0.25,
        maximum_tolerance: 1e-3,
    })
}

fn approx(a: f64, e: f64, tol: f64) {
    assert!((a - e).abs() <= tol, "expected {e} ± {tol}, got {a}");
}

fn eval_solid(h: &TestHistory, g: DocumentGuid, fid: FeatureId) -> NamedSolid {
    let mut ev = CertifiedNamedSolidEvaluator::with_policy(h, g, policy());
    let out = h.snapshot().evaluate_part_features(&mut ev).unwrap();
    out.into_body(fid).unwrap()
}

fn build_box() -> (TestHistory, DocumentGuid, NamedSolid) {
    let (g, snap) = (guid(), selected_prism_document());
    let ids = RecipeIdAllocator::restore(None, snap.parameters.ids()).unwrap();
    let h = TestHistory::new(snap, ids).unwrap();
    let s = eval_solid(&h, g, FeatureId(1));
    (h, g, s)
}

fn build_cyl() -> (TestHistory, DocumentGuid, NamedSolid) {
    let (g, mut snap) = (guid(), document_snapshot::empty_snapshot());
    let mut sk = Sketch2D::default();
    let (c, cir, sk_id) = (
        SketchEntityId(101),
        SketchEntityId(102),
        DocumentSketchId(1),
    );
    sk.add_point(c, [0., 0.]).unwrap();
    sk.add_circle(cir, c, 2.).unwrap();
    snap.sketches
        .add(sk_id, "C", SketchPlane::xy(), sk)
        .unwrap();
    snap.sketches = snap
        .solve_document_sketches(Default::default(), || false)
        .candidate;
    let mut h = TestHistory::new(snap, RecipeIdAllocator::default()).unwrap();
    let dc = SketchDirectedCurve {
        curve: cir,
        reversed: false,
    };
    let sel = SketchPrismSelection {
        outer: vec![dc],
        holes: Vec::new(),
    };
    let def =
        SketchPrismDefinition::new(sk_id, sel, [0., 0., 6.].map(DatumLength::Constant)).unwrap();
    let tok = h.begin("Cyl").unwrap();
    let fid = h.create_sketch_prism(&tok, "Cyl", def).unwrap();
    h.commit(&tok, false).unwrap();
    let s = eval_solid(&h, g, fid);
    (h, g, s)
}

fn build_fillet() -> (TestHistory, DocumentGuid, NamedSolid) {
    let (mut h, g, s) = build_box();
    let bk = s.body_reference_key(&h, g).unwrap().to_vec();
    let subs = s.subentity_reference_keys(&h, g).unwrap();
    let ek = subs
        .into_iter()
        .find(|k| ReferenceEnvelope::decode(k).is_ok_and(|e| e.kind == 2));
    let def = FilletDefinition::new(bk, vec![ek.unwrap()], DatumLength::Constant(0.4)).unwrap();
    let tok = h.begin("F").unwrap();
    let fid = h.create_fillet(&tok, "F1", def).unwrap();
    h.commit(&tok, false).unwrap();
    let out = eval_solid(&h, g, fid);
    (h, g, out)
}

fn find_face(s: &NamedSolid, h: &TestHistory, g: DocumentGuid, kind: &str) -> (Vec<u8>, String) {
    for (i, raw) in s.face_reference_keys(h, g).unwrap().into_iter().enumerate() {
        let w = s.face_wire_key_at(h, g, i).unwrap();
        if s.body_face_geometry(h, g, &w, false).unwrap().surface.kind == kind {
            return (raw, w);
        }
    }
    panic!("missing face {kind}");
}

fn find_edge(s: &NamedSolid, h: &TestHistory, g: DocumentGuid, kind: &str) -> (Vec<u8>, String) {
    let mut i = 0;
    for raw in s.subentity_reference_keys(h, g).unwrap() {
        if ReferenceEnvelope::decode(&raw).is_ok_and(|e| e.kind == 2) {
            let w = s.edge_wire_key_at(h, g, i).unwrap();
            if let Ok(o) = s.body_edge_geometry(h, g, &w, false)
                && o.curve.kind == kind
            {
                return (raw, w);
            }
            i += 1;
        }
    }
    panic!("missing edge {kind}");
}

#[test]
fn box_queries_facets_strokes_evaluate_spatial_and_convexity() {
    let (h, g, s) = build_box();
    for p in [false, true] {
        let r = s.body_range_box(&h, g, p, false).unwrap();
        let (mn, mx) = (r.min.unwrap(), r.max.unwrap());
        for i in 0..3 {
            approx(mn[i], 0., 1e-4);
            approx(mx[i], [4., 3., 2.][i], 1e-4);
        }
    }
    let obb = s.body_range_box(&h, g, false, true).unwrap();
    assert_eq!(obb.corner.unwrap().len(), 3);
    assert_eq!(obb.direction_one.unwrap().len(), 3);

    let ins = |sh, pt, tol| s.body_is_point_inside(&h, g, sh, pt, tol);
    assert_eq!(ins(None, [2., 1.5, 1.], 1e-4).unwrap(), "inside");
    assert_eq!(ins(Some(0), [0., 1.5, 1.], 1e-4).unwrap(), "on");
    assert_eq!(ins(None, [9., 9., 9.], -1.).unwrap(), "outside");
    assert!(ins(Some(5), [2., 1.5, 1.], 1e-4).is_err());
    assert!(ins(None, [f64::NAN, 0., 0.], 1e-4).is_err());

    let v1 = s.body_validate(&h, g, 1).unwrap();
    let v2 = s.body_validate(&h, g, 2).unwrap();
    assert!(v1.valid && v1.problems.is_none() && v2.valid && v2.problems.is_none());

    let f = s.body_calculate_facets(&h, g, 0.05, true).unwrap();
    assert!(f.vertex_count >= 24 && f.facet_count >= 12 && f.texture_coordinates.is_some());
    assert_eq!(f.index_count_per_face.unwrap().len(), 6);
    assert!(s.body_calculate_facets(&h, g, 0., false).is_err());
    assert!(s.body_calculate_facets(&h, g, f64::NAN, false).is_err());

    let sh = s.body_shells(&h, g).unwrap().shells.unwrap();
    assert!(sh.len() == 1 && sh[0].closed && !sh[0].void && sh[0].faces == 6 && sh[0].edges == 12);
    approx(sh[0].volume, 24., 1e-4);
    assert!(s.body_wires(&h, g).unwrap().wires.is_none());

    let st = s.body_calculate_strokes(&h, g, 0.05).unwrap();
    assert_eq!((st.polyline_count, st.vertex_count), (12, 24));
    assert!(s.body_calculate_strokes(&h, g, -0.1).is_err());

    let fk = s.face_wire_key_at(&h, g, 0).unwrap();
    assert!(s.face_wire_key_at(&h, g, 99).is_err());
    let ff = s.face_calculate_facets(&h, g, &fk, 0.05).unwrap();
    assert!(ff.facet_count >= 2);
    assert!(s.face_calculate_facets(&h, g, &fk, 0.).is_err());
    assert!(s.face_calculate_facets(&h, g, "deadbeef", 0.05).is_err());
    let fs = s.face_calculate_strokes(&h, g, &fk, 0.05).unwrap();
    assert_eq!(fs.polyline_count, 4);
    assert!(s.face_calculate_strokes(&h, g, &fk, 0.).is_err());

    let fev = |m, i: &[f64]| s.body_face_evaluate(&h, g, &fk, m, i);
    let pr = fev("", &[]).unwrap().param_range.unwrap();
    let uv = [0.5 * (pr[0] + pr[2]), 0.5 * (pr[1] + pr[3])];
    let p3 = fev(FACE_EVAL_POINT_AT_PARAM, &uv).unwrap().points.unwrap();
    let nr = fev(FACE_EVAL_NORMAL_AT_PARAM, &uv).unwrap();
    let n = nr.normals.unwrap();
    approx(n[0].hypot(n[1]).hypot(n[2]), 1., 1e-6);
    let t = fev(FACE_EVAL_TANGENTS, &uv).unwrap();
    assert_eq!(t.u_tangents.unwrap().len(), 3);
    assert_eq!(t.v_tangents.unwrap().len(), 3);
    let cp = fev(FACE_EVAL_CLOSEST_POINT, &p3).unwrap();
    assert_eq!(cp.u_vs.unwrap().len(), 2);
    assert!(fev("bad", &[]).is_err());
    assert!(fev(FACE_EVAL_CLOSEST_POINT, &[f64::NAN, 0., 0.]).is_err());

    let bind = |tk| s.body_bind_transient_key(&h, g, tk).unwrap();
    assert!(!bind(0).found && !bind(999).found && bind(1).key == fk);
    for (tk, exp) in [(1, "face"), (7, "edge"), (19, "vertex"), (27, "shell")] {
        assert_eq!(bind(tk).kind, exp);
    }

    let cv = |k| s.body_convexity_edges(&h, g, k);
    assert_eq!(cv("allConvex").unwrap().edges.unwrap().len(), 12);
    assert!(cv("allConcave").unwrap().edges.is_none());
    assert!(cv("bad").is_err());

    let loc = |p, k, tol| s.body_locate_using_point(&h, g, p, k, tol);
    for (pt, k) in [
        ([0.02, 0., 0.], "vertex"),
        ([2., 0.02, 0.], "edge"),
        ([2., 1.5, 2.02], "face"),
    ] {
        let r = loc(pt, k, 0.2).unwrap();
        assert!(r.found && r.entity.kind == k);
    }
    assert!(loc([2., 1.5, 2.01], "", 0.2).unwrap().found);
    assert!(!loc([50.; 3], "", 0.1).unwrap().found);
    assert!(loc([0.; 3], "solid", 0.1).is_err());
    assert!(loc([0.; 3], "", -1.).is_err());

    let d = [0., 0., -1.];
    let ray = |o, dir, rad, one| s.body_find_using_ray(&h, g, o, dir, rad, one);
    let ra = ray([2., 1.5, 10.], d, 0., false).unwrap().hits.unwrap();
    let r1 = ray([2., 1.5, 10.], d, 0., true).unwrap().hits.unwrap();
    assert_eq!((ra.len(), r1.len()), (2, 1));
    let ch = ray([0., 0., 10.], d, 0.25, false).unwrap().hits.unwrap();
    assert!(ch.iter().any(|x| x.kind == "vertex") && ch.iter().any(|x| x.kind == "edge"));
    assert!(ray([0.; 3], [0.; 3], 0., false).is_err());
    assert!(ray([0.; 3], d, -1., false).is_err());

    let p = [[6., 1.5, 1.]];
    let seg = [[6., 0., 0.], [6., 3., 0.]];
    let dup = [[6., 1.5, 1.], [6., 1.5, 1.]];
    let pt_in = [[2., 1.5, 1.]];
    let md = |pts: &[[f64; 3]], rad| s.body_minimum_distance(&h, g, pts, rad);
    for (pts, rad, exp) in [
        (&p[..], 0., 2.),
        (&p[..], 0.5, 1.5),
        (&p[..], 5., 0.),
        (&seg[..], 0., 2.),
        (&dup[..], 0., 2.),
        (&pt_in[..], 0., 0.),
    ] {
        approx(md(pts, rad).unwrap().distance, exp, 1e-4);
    }
    assert!(md(&[], 0.).is_err());
    assert!(md(&[[6., 0., 0.]], -0.5).is_err());
}

#[test]
fn differential_nurbs_work_plane_cut_edges_and_face_match() {
    let (bh, bg, bs) = build_box();
    let (ch, cg, cs) = build_cyl();
    assert!(bs.edge_wire_key_at(&bh, bg, 999).is_err());
    let (bek_r, bek) = find_edge(&bs, &bh, bg, "lineSegment");
    let (cek_r, cek) = find_edge(&cs, &ch, cg, "arc");
    let (bfk_r, bfk) = find_face(&bs, &bh, bg, "plane");
    let (cfk_r, cfk) = find_face(&cs, &ch, cg, "cylinder");
    let (cap_r, _) = find_face(&cs, &ch, cg, "plane");

    let bev = |m, i: &[f64]| bs.body_edge_evaluate(&bh, bg, &bek, m, i);
    let cev = |m, i: &[f64]| cs.body_edge_evaluate(&ch, cg, &cek, m, i);
    assert_eq!(bev("", &[]).unwrap().points.unwrap().len(), 3);
    let bt = bev(EDGE_EVAL_TANGENT, &[]).unwrap();
    assert_eq!(bt.tangents.unwrap().len(), 3);
    let c2 = cev(EDGE_EVAL_SECOND_DERIVATIVE, &[]).unwrap();
    assert_eq!(c2.second_derivatives.unwrap().len(), 3);
    let cc = cev(EDGE_EVAL_CURVATURE, &[0.5]).unwrap();
    approx(cc.curvatures.unwrap()[0], 0.5, 1e-4);
    let cp = cev(EDGE_EVAL_CLOSEST_POINT, &[4., 0., 0.]).unwrap();
    assert_eq!(cp.params.unwrap().len(), 1);
    assert!(bev("bad", &[]).is_err());
    assert!(bev(EDGE_EVAL_POINT, &[f64::NAN]).is_err());
    assert!(
        bs.body_edge_evaluate(&bh, bg, "bad", EDGE_EVAL_POINT, &[])
            .is_err()
    );

    let bfd = |m| bs.body_face_evaluate_differential(&bh, bg, &bfk, m, &[]);
    let cfd = |m| cs.body_face_evaluate_differential(&ch, cg, &cfk, m, &[]);
    let bgc = bfd(FACE_EVAL_CURVATURE).unwrap().curvature.unwrap();
    approx(bgc[0].gaussian, 0., 1e-9);
    let samp = cfd(FACE_EVAL_CURVATURE)
        .unwrap()
        .curvature
        .unwrap()
        .remove(0);
    approx(samp.gaussian, 0., 1e-5);
    approx(samp.mean.abs(), 0.25, 1e-4);
    let sd = cfd(FACE_EVAL_SECOND_DERIVATIVES).unwrap();
    assert_eq!(sd.second_derivatives.unwrap().len(), 1);
    assert!(cfd("bad").is_err());

    let z3 = [0.; 3];
    assert_eq!(curve_curvature_and_normal(z3, [1., 0., 0.]), (0., z3));
    assert_eq!(curve_curvature_and_normal([2., 0., 0.], z3), (0., z3));
    let deg = compute_surface_curvature(z3, z3, z3, z3, z3, [0., 0., 1.]);
    assert_eq!(deg.k1, 0.);

    let eg = cs.body_edge_geometry(&ch, cg, &cek, true).unwrap();
    assert!(eg.curve.kind == "bspline" && eg.curve.bspline.is_some());
    assert!(cs.body_edge_geometry(&ch, cg, "bad", false).is_err());
    let fg = bs.body_face_geometry(&bh, bg, &bfk, true).unwrap();
    assert!(fg.surface.kind == "bspline" && fg.trimmed && fg.loops.is_some());
    let cfg = cs.body_face_geometry(&ch, cg, &cfk, true).unwrap();
    assert_eq!(cfg.surface.kind, "bspline");

    let bd = bs.body_to_definition(&bh, bg, false).unwrap();
    let cd = cs.body_to_definition(&ch, cg, true).unwrap();
    assert!(bd.solid && bd.faces.len() == 6 && bd.edges.len() == 12);
    assert!(cd.solid && cd.faces.iter().all(|f| f.surface.kind == "bspline"));

    let o = Point3::new(0., 0., 0.);
    let z = Axis2::new(o, Direction3::new(0., 0., 1.).unwrap()).unwrap();
    let mut mk_c = BRepPrimAPIMakeCone::with_axes(z, 2., 0.5, 4.).unwrap();
    let mut mk_s = BRepPrimAPIMakeSphere::at_center(o, 2.).unwrap();
    let mut mk_t = BRepPrimAPIMakeTorus::with_axes(z, 4., 1.).unwrap();
    let cone = Shape::from(mk_c.solid().unwrap());
    let sph = Shape::from(mk_s.solid().unwrap());
    let tor = Shape::from(mk_t.solid().unwrap());
    for (sh, k) in [(&cone, "cone"), (&tor, "torus")] {
        let m = shape_to_brep_model(sh, true, false).unwrap();
        assert!(m.faces.iter().any(|f| f.surface.kind == k));
    }
    assert!(shape_to_brep_model(&sph, true, false).is_err());
    let cn = shape_to_brep_model(&cone, true, true).unwrap();
    assert!(cn.faces.iter().all(|f| f.surface.kind == "bspline"));

    let ray = [[0., 0., 10.], [0., 0., -1.]];
    let vh = bs.named_vertex_hits_on_ray(&bh, bg, ray, 0.1).unwrap();
    let vpt = bs.resolve_topology_point(&bh, bg, &vh[0].key).unwrap();
    approx(vpt[2], 2., 1e-6);
    assert!(bs.named_vertex_hits_on_ray(&bh, bg, ray, 0.).is_err());
    assert!(bs.named_vertex_hits_on_ray(&bh, bg, [z3, z3], 0.1).is_err());
    assert!(bs.resolve_topology_point(&bh, bg, &bfk_r).is_err());
    assert!(bs.face_plane(&bh, bg, &bfk_r).is_ok());
    assert!(bs.resolve_straight_edge(&bh, bg, &bek_r).is_ok());
    assert!(cs.resolve_straight_edge(&ch, cg, &cek_r).is_err());
    let ba = bs.edge_axis(&bh, bg, &bek_r).unwrap().unwrap();
    let ca = cs.edge_axis(&ch, cg, &cek_r).unwrap().unwrap();
    assert_eq!(ba.kind, AnalyticEdgeAxisKind::Straight);
    assert_eq!(ca.kind, AnalyticEdgeAxisKind::CircularOrElliptical);
    assert_eq!(bs.vertex_positions(&bh, bg).unwrap().len(), 8);
    assert!(!bs.vertex_hits_on_ray(&bh, bg, ray, 0.1).unwrap().is_empty());
    let _ = bs.subentity_point(&bh, bg, &vh[0].key).unwrap();
    assert!(cs.revolved_face_axis(&ch, cg, &cfk_r).unwrap().is_some());
    assert!(cs.revolved_face_axis(&ch, cg, &cap_r).unwrap().is_none());
    assert!(cs.resolve_torus_midplane(&ch, cg, &cfk_r).is_err());

    let tpt = |f: &[u8], p| cs.resolve_tangent_plane_through_point(&ch, cg, f, p);
    let p1 = tpt(&cfk_r, [4., 0., 3.]).unwrap();
    let p2 = tpt(&cfk_r, [2., 0., 3.]).unwrap();
    approx(p1.recipe().origin[0], 4., 1e-6);
    approx(p2.normal()[0].abs(), 1., 1e-5);
    assert!(tpt(&cfk_r, [0.5, 0., 3.]).is_err());
    assert!(tpt(&cap_r, [2., 0., 3.]).is_err());

    let zl = WorkAxisLine::new([4., 0., 0.], [0., 0., 1.]).unwrap();
    let xl = WorkAxisLine::new([4., 0., 0.], [1., 0., 0.]).unwrap();
    let tln = |f: &[u8], l| cs.resolve_tangent_plane_through_line(&ch, cg, f, l);
    assert!(tln(&cfk_r, zl).is_ok());
    assert!(tln(&cfk_r, xl).is_err());
    assert!(tln(&cap_r, zl).is_err());

    let tpar = |f: &[u8], p| cs.resolve_tangent_plane_parallel(&ch, cg, f, p);
    let pp = tpar(&cfk_r, SketchPlane::xz()).unwrap();
    approx(pp.recipe().origin[1].abs(), 2., 1e-5);
    assert!(tpar(&cfk_r, SketchPlane::xy()).is_err());
    assert!(tpar(&cap_r, SketchPlane::xz()).is_err());

    let opts = SketchPlaneOptions::default();
    let mid = SketchPlane::from_origin_normal([0., 0., 1.], [0., 0., 1.], opts).unwrap();
    let bc = bs.section_curves_on_plane(&bh, bg, mid).unwrap();
    assert!(bc.len() == 4 && bc.iter().all(|c| matches!(c, CutEdgeCurve2D::Line { .. })));
    let cc = cs.section_curves_on_plane(&ch, cg, mid).unwrap();
    assert!(cc.iter().any(
        |c| matches!(c, CutEdgeCurve2D::Circle { radius, .. } if (*radius - 2.).abs() < 1e-4)
    ));

    let bm = |p, n| {
        bs.match_face_by_point_and_normal(&bh, bg, p, n, 0.1)
            .unwrap()
    };
    assert!(!bm([2., 1.5, 2.], [0., 0., 1.]).unwrap().0);
    assert!(bm([2., 1.5, 2.], [0., 0., -1.]).unwrap().0);
    assert!(bm([99.; 3], [0., 0., 1.]).is_none());
    let cm = cs.match_face_by_point_and_normal(&ch, cg, [2., 0., 3.], [1., 0., 0.], 0.1);
    assert_eq!(cm.unwrap().unwrap().3, cfk_r);
}

#[test]
fn drawing_base_view_and_captured_scope_rebind() {
    let (mut h, g, s) = build_box();
    let spec = DrawingBaseViewSpec {
        center_x_mm: 100.,
        center_y_mm: 80.,
        scale: 1.,
        orientation: BASE_VIEW_ISO,
        rotation_deg: 90.,
        auxiliary_frame: None,
    };
    let proj = |sp: &DrawingBaseViewSpec| drawing_base_view_solids(&h, g, &[&s], sp);
    let view = proj(&spec).unwrap();
    assert!(view.sheet_polyline(true, 0, &h, g, 0.1).unwrap().len() >= 2);
    let r = view.curves.visible[0].parameter_range(&h, g).unwrap();
    let p = view.sheet_point(true, 0, &h, g, r[0]).unwrap();
    assert!(
        p[0].is_finite() && p[1].is_finite() && view.sheet_point(true, 999, &h, g, 0.).is_err()
    );

    let frame = DrawingAuxiliaryFrameSpec {
        normal: [1.; 3],
        x_direction: [1., -1., 0.],
    };
    let aux = DrawingBaseViewSpec {
        orientation: BASE_VIEW_FRONT,
        rotation_deg: 0.,
        auxiliary_frame: Some(frame),
        ..spec
    };
    assert!(!proj(&aux).unwrap().curves.visible.is_empty());
    let (mut s0, mut s1, mut s2) = (spec, spec, spec);
    (s0.scale, s1.rotation_deg, s2.orientation) = (0., f64::NAN, BaseViewOrientation(255));
    for bad in [&s0, &s1, &s2] {
        assert!(proj(bad).is_err());
    }

    let pr = s.as_prism().unwrap();
    let bk = pr.body_reference_key(&h, g).unwrap();
    let vp = pr.drawing_base_view(&h, g, bk, &spec).unwrap();
    let vb = drawing_base_view_bodies(&h, g, &[pr], &spec).unwrap();
    assert!(!vp.curves.visible.is_empty() && !vb.curves.visible.is_empty());

    let _ = s.capture_detached(&h, g).unwrap();
    validate_full_named_snapshot(h.snapshot(), g, Some(policy())).unwrap();
    let _ = capture_full_named_candidate(1, &h, h.snapshot(), g, Some(policy())).unwrap();

    h.refresh(|_| Ok::<_, String>(())).unwrap();
    assert!(s.body_range_box(&h, g, false, false).is_err());
    let g2 = DocumentGuid::from_str("22222222-2222-4333-8444-555555555502").unwrap();
    let empty = document_snapshot::empty_snapshot();
    let h2 = TestHistory::new(empty, RecipeIdAllocator::default()).unwrap();
    assert!(s.rebind_scope(&h, g2).is_err());
    assert!(s.rebind_scope(&h2, g).is_err());
    let rb = s.rebind_scope(&h, g).unwrap();
    assert!(rb.body_range_box(&h, g, false, false).is_ok());

    let (mut fh, fg, fs) = build_fillet();
    let tan = fs.body_convexity_edges(&fh, fg, "tangentiallyConnected");
    assert!(tan.unwrap().edges.is_some_and(|e| e.len() >= 2));
    let _ = fs.capture_detached(&fh, fg).unwrap();
    fh.refresh(|_| Ok::<_, String>(())).unwrap();
    assert!(fs.body_range_box(&fh, fg, false, false).is_err());
    let rbf = fs.rebind_scope(&fh, fg).unwrap();
    assert!(rbf.body_range_box(&fh, fg, false, false).is_ok());
}

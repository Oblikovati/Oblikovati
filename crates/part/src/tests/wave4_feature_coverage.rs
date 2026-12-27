// SPDX-License-Identifier: GPL-2.0-only
//! Wave 4 behavioral coverage: work-plane & circular-pattern evaluation, direct edit, mark,
//! extrude end conditions, sketch coil, and sketch rib.

#[allow(unused_imports)]
use crate::tests::harness::{
    HistoryError, RecipeReservations, TestSnapshotExt as _, document_snapshot,
    oblikovati_martensite::{
        CertifiedNamedSolidEvaluator, EvaluationFailure, NamedSolid, PrismResolution,
        PrismResolutionPolicy,
    },
    oblikovati_model::history::{DocumentEditHistory, DocumentSnapshot},
};
use crate::{
    document_sketch::DocumentSketchId as SkId,
    feature::{
        AuthoredFeature, FeatureEvaluationStatus as FStat, FeatureId as FId, FeatureReadKey as RK,
        chamfer::ChamferDefinition,
        circular_pattern::*,
        direct_edit::*,
        fillet::FilletDefinition,
        mark::*,
        part::{PartFeatureDefinition as PDef, PartFeatureEvaluation},
        sketch_coil::*,
        sketch_prism::*,
        sketch_revolve::RevolveBooleanRecipe,
        sketch_rib::*,
        work_axis::{WorkAxisLine, WorkAxisReference as WAxRef},
        work_geometry::{DatumAngle as Da, DatumLength as Dl},
        work_plane::*,
    },
    identity::{DocumentGuid, RecipeIdAllocator, ReferenceEnvelope, SemanticReferenceName},
    quantity::{Dimension, Quantity},
    sketch::{Sketch2D, SketchEntityId as EId, SketchPlane, SketchPlaneOptions, SketchPlaneRecipe},
    spatial_sketch::SpatialSketch,
};
use oblikovati_api::types::USER_PARAM;
use std::collections::BTreeSet;

const DOC: &str = "11111111-2222-3333-4444-555555555555";
const O: [f64; 3] = [0.0; 3];
const Z: [f64; 3] = [0.0, 0.0, 1.0];
type EvalRes = PartFeatureEvaluation<NamedSolid, EvaluationFailure>;

fn chk<T: Clone>(base: &T, edit: impl FnOnce(&mut T), pred: &impl Fn(T) -> bool) {
    let mut item = base.clone();
    edit(&mut item);
    assert!(pred(item));
}
macro_rules! check_edits {
    ($b:expr, $p:expr; $($e:expr),+ $(,)?) => {{ let p = $p; $(chk(&$b, $e, &p);)+ }};
}
macro_rules! cases { ($($e:expr;)+) => { [$($e),+] }; }
macro_rules! one {
    ($e:expr;) => {
        $e
    };
}

fn eval(h: &DocumentEditHistory, d: DocumentGuid) -> EvalRes {
    let r = one!(PrismResolution { version: 1, weld: 1e-7, sew: 1e-7, angular: 1e-9, display_chordal: 0.01, display_angular: 0.1, maximum_tolerance: 1e-4 };);
    let mut b = CertifiedNamedSolidEvaluator::with_policy(h, d, PrismResolutionPolicy::Fixed(r));
    b.evaluate_private_candidate(h.snapshot()).unwrap()
}

fn add_rect(
    snap: &mut DocumentSnapshot,
    sk: u64,
    [x0, y0, x1, y1]: [f64; 4],
) -> SketchPrismSelection {
    let (b, mut s, mut outer) = (sk * 1000, Sketch2D::default(), Vec::with_capacity(4));
    let pts = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    for i in 0..4 {
        s.add_point(EId(b + i), pts[i as usize]).unwrap();
    }
    for i in 0..4 {
        let curve = EId(b + 10 + i);
        one!(s.add_line(curve, [EId(b + i), EId(b + (i + 1) % 4)]).unwrap(););
        outer.push(one!(SketchDirectedCurve { curve, reversed: false };));
    }
    one!(snap.sketches.add(SkId(sk), &format!("R{sk}"), SketchPlane::xy(), s).unwrap(););
    one!(SketchPrismSelection { outer, holes: vec![] };)
}

fn step<T>(
    h: &mut DocumentEditHistory,
    f: impl FnOnce(&mut DocumentSnapshot, &mut RecipeReservations<'_>) -> Result<T, HistoryError>,
) -> T {
    let t = h.begin("S").unwrap();
    let out = h.edit(&t, f).unwrap();
    h.commit(&t, false).unwrap();
    out
}

fn add_d(h: &mut DocumentEditHistory, n: &str, def: PDef) -> FId {
    step(h, |s, ids| {
        let id = ids.allocate_feature()?;
        let f = AuthoredFeature::datum(id, n, def);
        one!(s.work_geometry.append(f).map_err(|e| HistoryError::Message(e.to_string()))?;);
        Ok(id)
    })
}

fn clone_h(h: &DocumentEditHistory) -> DocumentEditHistory {
    let ids = RecipeIdAllocator::restore(Some(h.feature_high_water()), &[]).unwrap();
    DocumentEditHistory::new(h.snapshot().clone(), ids).unwrap()
}

#[test]
fn work_plane_and_circular_pattern_evaluation_coverage() {
    use {
        CircularPatternAxisRef as CAx, CircularPatternOriginAxis as COrg,
        CircularPatternPointRef as CPt, CircularPatternSpacing as CSp,
        WorkPlaneEdgeReference as WpEdge, WorkPlaneExtendedDefinition as WpExt,
        WorkPlaneReference as WpRef, WorkPlaneVertexReference as WpVert,
    };
    let (c, da) = (Dl::Constant, |r| Da::constant(r).unwrap());
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut snap = document_snapshot::empty_snapshot();
    one!(snap.parameters.insert_value(1, "l", USER_PARAM, Quantity::new(1.0, Dimension::Length)).unwrap(););
    let sel1 = add_rect(&mut snap, 1, [-2.0, -2.0, 2.0, 2.0]);
    let mut s2 = Sketch2D::default();
    one!({ s2.add_point(EId(40), [10.0, 0.0]).unwrap(); s2.add_circle(EId(41), EId(40), 1.0).unwrap(); };);
    let sel2 = one!(SketchPrismSelection { outer: vec![SketchDirectedCurve { curve: EId(41), reversed: false }], holes: vec![] };);
    one!(snap.sketches.add(SkId(2), "Cy", SketchPlane::xy(), s2).unwrap(););
    let sel3 = add_rect(&mut snap, 3, [1.0, -0.25, 1.5, 0.25]);
    let sel4 = add_rect(&mut snap, 4, [9.8, -0.2, 10.2, 0.2]);
    let sp = one!(SpatialSketch::new(SkId(9), Some("3D".into()), vec![], vec![]).unwrap().with_single_helix(EId(90), [O, [0.0, 0.0, 3.0]], [1.0, 0.0, 0.0], 2.0, 0.6, 2.0).unwrap(););
    snap.sketches.add_spatial(sp).unwrap();
    snap.sketches = one!(snap.solve_document_sketches(Default::default(), || false).candidate;);
    let pr = |sk, sel, cut: Option<Vec<u8>>| one!({ let d = SketchPrismDefinition::new(SkId(sk), sel, [c(0.0), c(0.0), c(2.0)]).unwrap(); cut.map_or(d.clone(), |k| d.with_boolean_target(PrismBoolean::Cut, k).unwrap()) };);
    let mut bh = one!(DocumentEditHistory::new(snap, RecipeIdAllocator::restore(Some(100), &[]).unwrap()).unwrap(););
    let (b1, cy) = step(&mut bh, |s, ids| {
        let a = s.create_sketch_prism("B1", pr(1, sel1, None), ids)?;
        Ok((a, s.create_sketch_prism("Cy", pr(2, sel2, None), ids)?))
    });
    let bev = eval(&bh, doc);
    let (bb, cb) = (bev.body(b1).unwrap(), bev.body(cy).unwrap());
    let k1 = bb.body_reference_key(&bh, doc).unwrap().to_vec();
    let k2 = cb.body_reference_key(&bh, doc).unwrap().to_vec();
    let (mut top, mut bot, mut ve, mut vert, mut cf) = (vec![], vec![], vec![], vec![], vec![]);
    one!({
        for k in bb.face_reference_keys(&bh, doc).unwrap() {
            if let Ok(pl) = bb.face_plane(&bh, doc, &k) && pl.normal()[2].abs() > 0.99 {
                *(if pl.recipe().origin[2] > 1.0 { &mut top } else { &mut bot }) = k;
            }
        }
        for k in bb.subentity_reference_keys(&bh, doc).unwrap() {
            if ReferenceEnvelope::decode(&k).is_ok_and(|e| e.kind == 3) { vert = k; }
            else if bb.resolve_straight_edge(&bh, doc, &k).is_ok_and(|l| l.direction()[2].abs() > 0.99) { ve = k; }
        }
        for k in cb.face_reference_keys(&bh, doc).unwrap() {
            if cb.face_cylinder_radius(&bh, doc, &k).ok().flatten().is_some() { cf = k; }
        }
    };);
    let fwp = add_d(&mut bh, "FWP", PDef::Fixed(SketchPlane::xy()));
    let z_ax = add_d(&mut bh, "Z", PDef::Axis(WorkAxisLine::new(O, Z).unwrap()));
    let o_ax_l = WorkAxisLine::new([13.0, 0.0, 0.0], Z).unwrap();
    let o_ax = add_d(&mut bh, "OAx", PDef::Axis(o_ax_l));
    let cpt = add_d(&mut bh, "CPt", PDef::Point([c(0.0); 3]));
    let opt = add_d(&mut bh, "OPt", PDef::Point([c(13.0), c(0.0), c(1.0)]));

    // work_plane_evaluation.rs — all PartWorkPlaneResolver paths + failure isolation
    let mut wh = clone_h(&bh);
    let csurf = one!(WorkPlaneSurfaceReference { face: WorkPlaneFaceReference::new(cf).unwrap() };);
    let bsurf = one!(WorkPlaneSurfaceReference { face: WorkPlaneFaceReference::new(top.clone()).unwrap() };);
    let vr = WpVert::TopologyVertex(WorkPlaneTopologyRef::vertex(vert).unwrap());
    let er = WpEdge::TopologyEdge(WorkPlaneTopologyRef::edge(ve.clone()).unwrap());
    let f1 = WpRef::Face(WorkPlaneFaceReference::new(top).unwrap());
    let f2 = WpRef::Face(WorkPlaneFaceReference::new(bot).unwrap());
    let wp_ok = cases!(
        WpExt::MidplaneTwoPlanes { first: f1, second: f2 };
        WpExt::ParallelThroughPoint { base: WpRef::Feature(fwp), point: vr };
        WpExt::NormalToAxisThroughPoint { axis: WpEdge::WorkAxis(o_ax), point: WpVert::WorkPoint(opt) };
        WpExt::AngleToPlaneAroundEdge { base: WpRef::Origin(WorkPlaneOrigin::XZ), edge: er, angle: da(0.5) };
        WpExt::TangentThroughEdge { surface: csurf.clone(), edge: WpEdge::WorkAxis(o_ax) };
        WpExt::TangentThroughPoint { surface: csurf.clone(), point: WpVert::WorkPoint(opt) };
        WpExt::TangentParallelToPlane { surface: csurf, plane: WpRef::Origin(WorkPlaneOrigin::XZ) };
        WpExt::NormalToCurveAtPoint { sketch: SkId(9), curve: EId(90), at_end: false };
        WpExt::NormalToCurveAtPoint { sketch: SkId(9), curve: EId(90), at_end: true };
    );
    let wp_bad = cases!(
        WpExt::MidplaneOfTorus { surface: bsurf };
        WpExt::NormalToCurveAtPoint { sketch: SkId(1), curve: EId(90), at_end: false };
        WpExt::NormalToCurveAtPoint { sketch: SkId(9), curve: EId(999), at_end: false };
    );
    let mut push = |pfx: &str, ds: Vec<WpExt>| -> Vec<FId> {
        ds.into_iter().enumerate().map(|(i, d)| one!(add_d(&mut wh, &format!("{pfx}{i}"), PDef::WorkPlaneExtended(Box::new(d)));)).collect()
    };
    let (ok_ids, bad_ids) = (push("W", wp_ok.into()), push("E", wp_bad.into()));
    let wdat = eval(&wh, doc).datum_evaluation();
    assert!(ok_ids.iter().all(|&id| wdat.plane(id).is_ok()));
    assert!(bad_ids.iter().all(|&id| wdat.plane(id).is_err()));

    // circular_pattern_evaluation.rs — prisms, chamfer, fillet, axes, points, refusals
    let run = |src: &DocumentEditHistory, r: CircularPatternRecipe| {
        let mut h = clone_h(src);
        let d = CircularPatternDefinition::new(r).unwrap();
        one!(step(&mut h, |s, ids| s.create_circular_feature_pattern("P", d, ids)););
        eval(&h, doc).health().last().unwrap().status.clone()
    };
    let mk = |src, cnt, deg: f64, mid, sp| one!(CircularPatternRecipe::v1(src, cnt, da(deg.to_radians()), O, Z, mid, sp, BTreeSet::new()););
    let mut ph = clone_h(&bh);
    let (c1, c2) = step(&mut ph, |s, ids| {
        let a = s.create_sketch_prism("C1", pr(3, sel3, Some(k1.clone())), ids)?;
        Ok((a, s.create_sketch_prism("C2", pr(4, sel4, Some(k2)), ids)?))
    });
    let cust = one!(CAx::Custom { origin: O, direction: Z };);
    for (ax, sp, mid, cnt, deg) in cases!(
        (None, CSp::Sweep, false, 4, 360.0);
        (Some(CAx::WorkAxis(z_ax)), CSp::Fitted, true, 3, 180.0);
        (Some(cust), CSp::Between, false, 3, 90.0);
    ) {
        let mut r = mk(vec![c1], cnt, deg, mid, sp);
        r.axis_ref = ax;
        assert!(matches!(run(&ph, r), FStat::Healthy));
    }
    let (mut ch, mut fh) = (clone_h(&bh), clone_h(&bh));
    let cd = ChamferDefinition::new(k1.clone(), vec![ve.clone()], c(0.2)).unwrap();
    let fd = FilletDefinition::new(k1, vec![ve], c(0.2)).unwrap();
    let cid = step(&mut ch, |s, ids| s.create_chamfer("Ch", cd, ids));
    let fid = step(&mut fh, |s, ids| s.create_fillet("Fi", fd, ids));
    // Four turns of the square meet its four edges; three turns meet none (#4425).
    for (history, source) in [(&ch, cid), (&fh, fid)] {
        let r = mk(vec![source], 4, 360.0, false, CSp::Sweep);
        assert!(matches!(run(history, r), FStat::Healthy));
        let r = mk(vec![source], 3, 360.0, false, CSp::Sweep);
        assert!(matches!(run(history, r), FStat::Failed(_)));
    }
    let mut crec = mk(vec![c1], 4, 360.0, false, CSp::Sweep);
    crec.axis_ref = Some(CAx::Origin(COrg::Z));
    for bp in [
        None,
        Some(CPt::OriginCenter),
        Some(CPt::WorkPoint(cpt)),
        Some(CPt::Custom(O)),
    ] {
        crec.base_point = bp;
        assert!(matches!(run(&ph, crec.clone()), FStat::Healthy));
    }
    let fail_c = |r: CircularPatternRecipe| matches!(run(&ph, r), FStat::Failed(_));
    check_edits!(crec, fail_c;
        |r| r.axis_ref = Some(CAx::WorkAxis(fwp)), |r| r.base_point = Some(CPt::WorkPoint(fwp)),
        |r| { r.orientation = CircularPatternOrientation::Fixed; r.base_point = None },
        |r| r.angle = Da::parameter(1), |r| r.sources = vec![c1, fwp], |r| r.sources = vec![fwp],
    );
    for srcs in [vec![b1], vec![c1, fwp], vec![c1, c2]] {
        let r = mk(srcs, 3, 360.0, false, CSp::Sweep);
        assert!(matches!(run(&ph, r), FStat::Failed(_)));
    }
}

#[test]
fn model_features_coverage_direct_edit_mark_end_condition_coil_rib() {
    use {
        DirectEditCoordinateMode as Co, DirectEditMode as M, DirectEditOperationKind as K,
        DirectEditScaleMode as Sc, DirectEditSelectionFilter as Fl, ExtrudeEndCondition as Ec,
        WorkPlaneReference as WpRef,
    };
    let (c, p, da) = (Dl::Constant, Dl::Parameter, |r| Da::constant(r).unwrap());
    let sem = |d, f, k| one!(SemanticReferenceName::new(d, f, k, "w4", "e", &[1]).unwrap().encode().unwrap(););
    let (doc, doc2): (DocumentGuid, DocumentGuid) =
        one!((DOC.parse().unwrap(), "22222222-3333-4444-5555-666666666666".parse().unwrap()););
    let (body, face, f_oth) = (sem(doc, 7, 4), sem(doc, 7, 1), sem(doc2, 7, 1));
    let mut snap = document_snapshot::empty_snapshot();
    for (id, n, v) in [(1, "p", 1.5), (10, "z", 0.0)] {
        one!(snap.parameters.insert_value(id, n, USER_PARAM, Quantity::new(v, Dimension::Length)).unwrap(););
    }
    let sel1 = add_rect(&mut snap, 1, [0.0, 0.0, 2.0, 2.0]);
    let mut sk2 = Sketch2D::default();
    one!({
        for (i, pt) in [(20, [3.0, 0.0]), (30, [0.0, 0.0]), (31, [0.0, 2.0]), (32, [0.0, 0.0]), (35, [2.0, 0.0])] { sk2.add_point(EId(i), pt).unwrap(); }
        sk2.add_circle(EId(21), EId(20), 0.25).unwrap();
        sk2.add_line(EId(33), [EId(30), EId(31)]).unwrap();
        sk2.add_line(EId(34), [EId(30), EId(32)]).unwrap();
        sk2.add_arc(EId(36), EId(30), [EId(31), EId(35)], true).unwrap();
        sk2.add_arc(EId(37), EId(30), [EId(35), EId(31)], false).unwrap();
    };);
    let sel2 = one!(SketchPrismSelection { outer: vec![SketchDirectedCurve { curve: EId(21), reversed: false }], holes: vec![] };);
    let pl2 = one!(SketchPlane::from_recipe(SketchPlaneRecipe { origin: [0.0, 0.0, 2.0], x_axis: [1.0, 0.0, 0.0], y_axis: [0.0, 1.0, 0.0] }, SketchPlaneOptions::default()).unwrap(););
    snap.sketches.add(SkId(2), "C", pl2, sk2).unwrap();
    snap.sketches = one!(snap.solve_document_sketches(Default::default(), || false).candidate;);
    let off = one!(PDef::Offset { base: WpRef::Origin(WorkPlaneOrigin::XY), distance: c(3.0) };);
    one!(snap.work_geometry.append(AuthoredFeature::datum(FId(2), "Z3", off)).unwrap(););
    let dat = one!(snap.work_geometry.evaluate_work_geometry(&snap.parameters).unwrap(););

    // 1. direct_edit.rs
    let m_lbl = [M::default(), M::Size, M::Scale, M::Rotate, M::Delete].map(M::label);
    assert_eq!(m_lbl, ["Move", "Size", "Scale", "Rotate", "Delete"]);
    assert!(Fl::default().label() == "Faces" && Fl::Solids.label() == "Solids");
    assert!(Co::default().label() == "Local" && Co::World.label() == "World");
    assert!(Sc::default().label() == "Uniform" && Sc::NonUniform.label() == "Non Uniform");
    let op = |n: &str, kind| one!(DirectEditOperation { name: n.into(), kind };);
    let ops = cases!(
        op("Move1", K::Move { filter: Fl::Faces, faces: vec![face.clone()], translation: [1.0, 0.0, 0.0] });
        op("Size1", K::Size { faces: vec![face.clone()], offset: 0.5 });
        op("Scale1", K::Scale { mode: Sc::NonUniform, uniform: 1.0, factors: [1.5, 2.0, 0.5], base: None });
        op("Rotate1", K::Rotate { filter: Fl::Solids, faces: vec![], coordinate: Co::World, origin: O, axis: Z, angle_deg: 30.0 });
        op("Delete1", K::Delete { faces: vec![face.clone()] });
    );
    let modes: Vec<_> = ops.iter().map(|o| o.kind.mode()).collect();
    assert_eq!(modes, [M::Move, M::Size, M::Scale, M::Rotate, M::Delete]);
    let dn = |o| DirectEditDefinition::new(body.clone(), o);
    let ded = dn(ops.to_vec()).unwrap();
    let dert = DirectEditDefinition::from_recipe(ded.recipe()).unwrap();
    assert!(ded.same_recipe(&dert) && ded.body() == body.as_slice() && ded.body_source() == FId(7));
    assert!(ded.operations().len() == 5 && ded.resolve().operations.len() == 5);
    assert!(ded.reads().keys().contains(&RK::Feature(FId(7))));
    assert!(DirectEditDefinition::next_operation_name(&ops, M::Scale) == "Scale2");
    assert!(DirectEditDefinition::next_operation_name(&[], M::Move) == "Move1");
    let neg_mv = one!(op("Move1", K::Move { filter: Fl::Faces, faces: vec![face.clone()], translation: [1.0, -0.0, 0.0] }););
    let d0 = dn(vec![ops[0].clone()]).unwrap();
    assert!(!d0.same_recipe(&dn(vec![ops[4].clone()]).unwrap()));
    assert!(!d0.same_recipe(&dn(vec![neg_mv]).unwrap()));
    let bad_sc = [0.0, -1.0, f64::NAN, f64::INFINITY];
    assert!(validate_scale_factor(1.25, "U").is_ok());
    one!(assert!(bad_sc.into_iter().all(|v| validate_scale_factor(v, "U").is_err())););
    let bad_de =
        one!(DirectEditRecipe { version: 2, body: body.clone(), operations: ops.to_vec() };);
    assert!(DirectEditDefinition::from_recipe(bad_de).is_err());
    assert!(DirectEditDefinition::new(vec![], ops.to_vec()).is_err() && dn(vec![]).is_err());
    for b in cases!(
        op(" ", ops[4].kind.clone()); op("A\0B", ops[4].kind.clone());
        op("M", K::Move { filter: Fl::Faces, faces: vec![], translation: [f64::NAN, 0.0, 0.0] });
        op("Sz", K::Size { faces: vec![], offset: f64::INFINITY });
        op("Sc", K::Scale { mode: Sc::NonUniform, uniform: 1.0, factors: [1.0, 0.0, 1.0], base: None });
        op("R0", K::Rotate { filter: Fl::Faces, faces: vec![], coordinate: Co::Local, origin: O, axis: O, angle_deg: 10.0 });
        op("Ra", K::Rotate { filter: Fl::Faces, faces: vec![], coordinate: Co::Local, origin: O, axis: Z, angle_deg: f64::NAN });
    ) {
        assert!(dn(vec![b]).is_err());
    }

    // 2. mark.rs
    one!(assert!(MarkType::default().label() == "Mark Surface" && MarkType::MarkThrough.label() == "Mark Through"););
    one!(assert!(MarkMethod::default().label() == "Project to Closest Face" && MarkMethod::WrapToFace.label() == "Wrap to Face"););
    let mrec = one!(MarkRecipe {
        version: 1, body: body.clone(),
        geometry_sets: vec![MarkGeometrySet { sketch: SkId(2), curves: [33, 21, 36, 37].map(EId).to_vec(), mark_type: MarkType::MarkSurface }],
        method: MarkMethod::WrapToFace, faces: vec![face.clone()], automatic_face_chain: true, direction: MarkDirection::Negative,
    };);
    let mf = MarkDefinition::from_recipe;
    let mdef = mf(mrec.clone()).unwrap();
    assert!(
        mdef.recipe() == mrec && mdef.body() == body.as_slice() && mdef.body_source() == FId(7)
    );
    let mrd = mdef.reads(&snap).unwrap();
    one!(assert!(mdef.direction() == MarkDirection::Negative && mrd.keys().contains(&RK::Feature(FId(7)))););
    let mp = &mdef.resolve_for_replay(&snap, &dat).unwrap().geometry_sets[0].polylines_3d;
    assert!(mp.len() == 4 && mp[0][0][2] == 2.0 && mp[1].len() == 33 && mp[2].len() == 21);
    let m_err = |r: MarkRecipe| mf(r).is_err();
    check_edits!(mrec, m_err;
        |r| r.version = 2, |r| r.geometry_sets.clear(), |r| r.geometry_sets[0].sketch = SkId(0),
        |r| r.geometry_sets[0].curves.clear(), |r| r.geometry_sets[0].curves = vec![EId(33), EId(33)],
        |r| r.faces.clear(), |r| r.faces = vec![f_oth.clone()], |r| r.faces = vec![face.clone(), face.clone()],
    );
    let m_res = |r: MarkRecipe| mf(r).unwrap().resolve_for_replay(&snap, &dat).is_err();
    check_edits!(mrec, m_res; |r| r.geometry_sets[0].curves = vec![EId(30)], |r| r.geometry_sets[0].sketch = SkId(99));
    check_edits!(mrec, |r: MarkRecipe| mf(r).unwrap().reads(&snap).is_err(); |r| r.geometry_sets[0].sketch = SkId(99));

    // 3. sketch_prism/end_condition.rs
    let (par, perp) = (WpRef::Feature(FId(2)), WpRef::Origin(WorkPlaneOrigin::XZ));
    let bl = |d| Ec::Blind { distance: d };
    let ofs = |t: &WpRef, o, rev| one!(Ec::OffsetFromSurface { target: t.clone(), offset: o, reverse_offset: rev };);
    let sf = |t: &WpRef| Ec::UpToSurface { target: t.clone() };
    let vx = |z| one!(Ec::UpToVertex { point: [0.0, 0.0, z] };);
    assert!(bl(p(10)).same_recipe(&bl(p(10))) && !bl(c(0.0)).same_recipe(&bl(c(-0.0))));
    assert!(Ec::ThroughAll.same_recipe(&Ec::ThroughAll) && Ec::UpToNext.same_recipe(&Ec::UpToNext));
    assert!(!Ec::ThroughAll.same_recipe(&Ec::UpToNext) && sf(&par).same_recipe(&sf(&par)));
    assert!(ofs(&par, p(11), true).same_recipe(&ofs(&par, p(11), true)));
    assert!(!vx(1.0).same_recipe(&one!(Ec::UpToVertex { point: [-0.0, 0.0, 1.0] };)));
    assert!(Ec::UpToBody { body_key: None }.same_recipe(&Ec::UpToBody { body_key: None }));
    assert!(bl(p(10)).with_length_source(c(4.0)) == bl(c(4.0)));
    assert!(ofs(&par, p(11), true).with_length_source(c(0.5)) == ofs(&par, c(0.5), true));
    assert!(Ec::UpToNext.with_length_source(c(1.0)) == Ec::UpToNext);
    let pdir = SketchPrismDirection::Positive;
    let mkp = |c1, c2| SketchPrismDefinition::directional(SkId(1), sel1.clone(), pdir, c1, c2);
    let pr1 = one!(mkp(ofs(&par, p(11), true), Some(sf(&par))).unwrap().source_reads(););
    let pr2 = mkp(bl(p(10)), Some(Ec::ThroughAll)).unwrap().source_reads();
    assert!(pr1.keys().contains(&RK::Feature(FId(2))) && pr1.keys().contains(&RK::Parameter(11)));
    assert!(pr2.keys().contains(&RK::Parameter(10)));
    for b in cases!(bl(c(0.0)); bl(p(0)); ofs(&par, c(f64::NAN), false); vx(f64::NAN);) {
        assert!(mkp(b, None).is_err());
    }
    let sp = |_: SketchPlane, d: ThroughAllDirection| one!(Ok(if d == ThroughAllDirection::Positive { (0.0, 5.0) } else { (0.0, -4.0) }););
    let rec = |c1, c2| one!(mkp(c1, c2).unwrap().resolve_with_datums(&snap, &dat, &dat, sp).map(|r| r.displacement[2]););
    for (c1, c2, want) in cases!(
        (bl(c(2.0)), Some(Ec::ThroughAll), 6.0); (Ec::ThroughAll, None, 5.0); (vx(4.0), None, 4.0);
        (sf(&par), None, 3.0); (ofs(&par, c(0.5), false), None, 2.5); (ofs(&par, c(0.5), true), None, 3.5);
    ) {
        assert!((rec(c1, c2).unwrap() - want).abs() < 1e-9);
    }
    let esp = |_: SketchPlane, _: ThroughAllDirection| Err("no".into());
    one!(assert!(mkp(Ec::ThroughAll, None).unwrap().resolve_with_datums(&snap, &dat, &dat, esp).is_err()););
    for f in cases!(bl(p(10)); bl(p(999)); sf(&perp); ofs(&perp, c(0.5), false); ofs(&par, p(999), false); Ec::UpToNext; Ec::UpToBody { body_key: None };)
    {
        assert!(rec(f, None).is_err());
    }

    // 4. sketch_coil.rs + sketch_coil/resolve.rs
    let end = one!(CoilEndTreatment { flat_angle: da(0.5), transition_angle: da(0.25) };);
    let cbase = one!(SketchCoilRecipe {
        version: 1, sketch: SkId(2), selection: sel2.clone(), axis: CoilAxisSource::WorkAxis(WAxRef::OriginY),
        axis_reversed: false, method: CoilMethod::PitchAndRevolution, pitch: Some(c(1.5)), revolutions: Some(2.0),
        height: None, taper: da(0.0), handedness: CoilHandedness::Right, start_end: Some(end), end_end: Some(end),
        boolean_target: Some(RevolveBooleanRecipe { operation: PrismBoolean::Join, key: body.clone() }),
    };);
    let cf = SketchCoilDefinition::from_recipe;
    let res_c = |r: &SketchCoilRecipe| one!(cf(r).unwrap().resolve_with_datums(&snap, &dat).map(|x| (x.pitch, x.revolutions, x.spiral, x.axis_direction)););
    let cdef = cf(&cbase).unwrap();
    one!(assert!(cdef.recipe() == cbase && cdef.sketch() == SkId(2) && cdef.selection() == &sel2 && !cdef.axis_reversed() && cdef.axis() == CoilAxisSource::WorkAxis(WAxRef::OriginY)););
    one!(assert!(cdef.method() == CoilMethod::PitchAndRevolution && cdef.pitch() == Some(c(1.5)) && cdef.revolutions() == Some(2.0) && cdef.height().is_none() && cdef.taper() == da(0.0)););
    one!(assert!(cdef.handedness() == CoilHandedness::Right && cdef.start_end() == Some(end) && cdef.end_end() == Some(end) && cdef.boolean_target().is_some() && cdef == cf(&cbase).unwrap()););
    let mut cpr = cbase.clone();
    one!({ cpr.axis = CoilAxisSource::WorkAxis(WAxRef::Feature(FId(5))); cpr.pitch = Some(p(1)); cpr.height = Some(p(2)); cpr.taper = Da::parameter(3); cpr.start_end = Some(CoilEndTreatment { flat_angle: Da::parameter(4), transition_angle: Da::parameter(5) }); cpr.end_end = Some(CoilEndTreatment { flat_angle: Da::parameter(6), transition_angle: Da::parameter(7) }); };);
    let cpdef = cf(&cpr).unwrap();
    let crds = cpdef.reads(&snap).unwrap();
    assert!((1..=7).all(|id| crds.keys().contains(&RK::Parameter(id))));
    assert!(crds.keys().contains(&RK::Feature(FId(5))) && !cdef.same_recipe(&cpdef));
    let (cp, crv, csp, _) = res_c(&cbase).unwrap();
    assert_eq!((cp, crv, csp), (1.5, 2.0, false));
    let chk_c = |edit: fn(&mut SketchCoilRecipe), ok: fn((f64, f64, bool, [f64; 3])) -> bool| {
        let mut r = cbase.clone();
        edit(&mut r);
        assert!(ok(res_c(&r).unwrap()));
    };
    one!(chk_c(|r| { r.method = CoilMethod::RevolutionAndHeight; r.pitch = None; r.revolutions = Some(4.0); r.height = Some(Dl::Constant(6.0)); r.axis_reversed = true; r.start_end = None; r.end_end = None; }, |x| (x.0 - 1.5).abs() < 1e-9 && x.3[1] < -0.99););
    one!(chk_c(|r| { r.method = CoilMethod::PitchAndHeight; r.axis = CoilAxisSource::SketchLine(EId(33)); r.pitch = Some(Dl::Parameter(1)); r.revolutions = None; r.height = Some(Dl::Constant(4.5)); }, |x| (x.1 - 3.0).abs() < 1e-9););
    chk_c(|r| r.method = CoilMethod::Spiral, |x| x.2);
    check_edits!(cbase, |r: SketchCoilRecipe| cf(&r).is_err();
        |r| r.version = 2, |r| r.selection.outer.clear(), |r| r.pitch = Some(c(f64::NAN)), |r| r.height = Some(c(f64::INFINITY)),
        |r| r.revolutions = Some(0.0), |r| r.pitch = None, |r| { r.method = CoilMethod::RevolutionAndHeight; r.height = None; },
        |r| { r.method = CoilMethod::PitchAndHeight; r.height = None; }, |r| r.boolean_target = Some(RevolveBooleanRecipe { operation: PrismBoolean::Cut, key: vec![] }),
    );
    check_edits!(cbase, |r: SketchCoilRecipe| res_c(&r).is_err();
        |r| { r.method = CoilMethod::Spiral; r.taper = da(0.1); }, |r| r.taper = da(std::f64::consts::FRAC_PI_2),
        |r| r.pitch = Some(c(0.0)), |r| r.start_end = Some(CoilEndTreatment { flat_angle: da(-0.1), transition_angle: da(0.0) }),
        |r| r.axis = CoilAxisSource::SketchLine(EId(34)), |r| r.axis = CoilAxisSource::SketchLine(EId(99)),
        |r| r.axis = CoilAxisSource::WorkAxis(WAxRef::Feature(FId(99))), |r| r.sketch = SkId(99),
    );
    check_edits!(cbase, |r: SketchCoilRecipe| cf(&r).unwrap().reads(&snap).is_err(); |r| r.sketch = SkId(99));

    // 5. sketch_rib.rs
    let rbase = one!(SketchRibRecipe {
        version: 1, sketch: SkId(2), profile_curves: vec![EId(33)], thickness: p(1), depth: Some(c(1.2)),
        to_next: false, direction: RibDirection::ParallelToSketchPlane, flip_direction: true,
        thicken_side: RibThickenSide::Side1, extend_profile: false, draft: da(0.1),
        thickness_plane: RibThicknessPlane::AtRoot, target_body: body.clone(),
    };);
    let rf = SketchRibDefinition::from_recipe;
    let res_r = |r: &SketchRibRecipe| one!(rf(r).unwrap().resolve_for_replay(&snap, &dat).map(|x| (x.thickness, x.depth)););
    let rdef = rf(&rbase).unwrap();
    one!(assert!(rdef.recipe() == rbase && rdef.sketch() == SkId(2) && rdef.profile_curves() == [EId(33)] && rdef.thickness() == p(1) && rdef.depth() == Some(c(1.2)) && !rdef.to_next()););
    one!(assert!(rdef.direction() == RibDirection::ParallelToSketchPlane && rdef.flip_direction() && !rdef.extend_profile() && rdef.thicken_side() == RibThickenSide::Side1););
    one!(assert!(rdef.thickness_plane() == RibThicknessPlane::AtRoot && rdef.draft() == da(0.1) && rdef.target_body() == (body.as_slice(), FId(7)) && rdef == rf(&rbase).unwrap()););
    let (rt, rd) = res_r(&rbase).unwrap();
    assert!((rt - 1.5).abs() < 1e-9 && rd == Some(1.2));
    one!(assert!(rdef.reads(&snap).unwrap().keys().contains(&RK::Feature(FId(7)))););
    let mut val = serde_json::to_value(&rbase).unwrap();
    one!({ val.as_object_mut().unwrap().remove("to_next"); val.as_object_mut().unwrap().remove("extend_profile"); };);
    let mut fj: SketchRibRecipe = serde_json::from_value(val).unwrap();
    assert!(fj.to_next && fj.extend_profile);
    (fj.depth, fj.draft) = (Some(p(2)), Da::parameter(3));
    let sr = rf(&fj).unwrap().source_reads();
    assert!(sr.keys().contains(&RK::Parameter(2)) && sr.keys().contains(&RK::Parameter(3)));
    check_edits!(rbase, |r: SketchRibRecipe| res_r(&r).unwrap().1.is_none(); |r| r.depth = None);
    check_edits!(rbase, |r: SketchRibRecipe| rf(&r).is_err(); |r| r.version = 2, |r| r.profile_curves.clear(), |r| r.thickness = c(f64::NAN), |r| r.depth = Some(c(f64::INFINITY)), |r| r.target_body.clear());
    check_edits!(rbase, |r: SketchRibRecipe| res_r(&r).is_err(); |r| r.thickness = c(0.0), |r| r.thickness = p(999), |r| r.depth = Some(c(-1.0)), |r| r.depth = Some(p(999)), |r| r.draft = da(std::f64::consts::FRAC_PI_2), |r| r.draft = Da::parameter(999), |r| r.sketch = SkId(99));
    check_edits!(rbase, |r: SketchRibRecipe| rf(&r).unwrap().reads(&snap).is_err(); |r| r.sketch = SkId(99));
}

// SPDX-License-Identifier: GPL-2.0-only
//! Round-11 regression test for `#4251` closed B-Rep rim edge `boundaryPatch` quarter-arc
//! sub-range G1/G2 continuity alignment and associative replay.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            SquareBoundaryConstraint, SurfacingFeatureDefinition, SurfacingOperation,
        },
    },
    features::wire_surfacing_primary::wire_add_boundary_patch,
    kernel::body_queries::hex_key,
    surfacing::{
        NurbsCurve3D,
        align_rebuild::surface_align::extract_cross_isoparm,
        primary_surfaces::{NurbsSurfacePatch, revolve_nurbs_surface},
        symmetry::SurfaceBoundaryEdge,
    },
    vec3,
};
use oblikovati_foundation::DocumentId;
use serde_json::json;

fn new_doc(name: &str) -> (PartDocument, PartEvaluationService) {
    (
        PartDocument::new(DocumentId::new(943).unwrap(), name),
        PartEvaluationService::new(),
    )
}

fn as_surf(def: &PartFeatureDefinition) -> &SurfacingFeatureDefinition {
    let PartFeatureDefinition::Surfacing(s) = def else {
        panic!("expected Surfacing definition");
    };
    s
}

fn slot_solid(ev: &crate::eval::EvaluatedPart, fid: FeatureId) -> &crate::kernel::NamedSolid {
    ev.evaluation()
        .ordered_body_slots()
        .find(|((id, _), _)| *id == fid)
        .expect("evaluated solid slot")
        .1
}

fn find_top_rim_edge_key(ev: &crate::eval::EvaluatedPart, fid: FeatureId, target_z: f64) -> String {
    let solid = slot_solid(ev, fid);
    let (sc, g) = (ev.scope(), ev.document_guid());
    for raw in solid.edge_reference_keys(sc, g).unwrap() {
        let key = hex_key(&raw);
        let Ok(geom) = solid.body_edge_geometry(sc, g, &key, true) else {
            continue;
        };
        let Some(bs) = geom.curve.bspline.as_ref() else {
            continue;
        };
        if bs.poles.len() >= 4 && bs.poles.iter().all(|p| (p.z - target_z).abs() < 1e-3) {
            return key;
        }
    }
    panic!("top rim edge at z={target_z} not found");
}

fn eval_edge_pt_normal(
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    s: f64,
) -> ([f64; 3], [f64; 3]) {
    match edge {
        SurfaceBoundaryEdge::VMin => (patch.eval(s, 0.0), patch.normal(s, 0.0).unwrap()),
        SurfaceBoundaryEdge::VMax => (patch.eval(s, 1.0), patch.normal(s, 1.0).unwrap()),
        SurfaceBoundaryEdge::UMin => (patch.eval(0.0, s), patch.normal(0.0, s).unwrap()),
        SurfaceBoundaryEdge::UMax => (patch.eval(1.0, s), patch.normal(1.0, s).unwrap()),
    }
}

fn assert_rim_g1_continuity(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    cap: &NurbsSurfacePatch,
    constraints: &[SquareBoundaryConstraint],
    max_angle_deg: f64,
) {
    assert_eq!(constraints.len(), 4);
    for c in constraints {
        let [u0, u1] = c
            .master_param_range
            .expect("quarter-arc master_param_range");
        assert!((u1 - u0 - 0.25).abs() < 1e-9);
        for &s in &[0.3, 0.5, 0.7] {
            let (cap_pt, cap_n) = eval_edge_pt_normal(cap, c.slave_edge, s);
            let (pa, na) = eval_edge_pt_normal(master, master_edge, u0 + s * (u1 - u0));
            let (pb, nb) = eval_edge_pt_normal(master, master_edge, u1 - s * (u1 - u0));
            let (mp, mn) = if vec3::dist(cap_pt, pa) <= vec3::dist(cap_pt, pb) {
                (pa, na)
            } else {
                (pb, nb)
            };
            assert!(
                vec3::dist(cap_pt, mp) < 1e-3,
                "G0 gap on {:?} at s={s}: {}",
                c.slave_edge,
                vec3::dist(cap_pt, mp)
            );
            let ang = vec3::dot(cap_n, mn)
                .abs()
                .clamp(0.0, 1.0)
                .acos()
                .to_degrees();
            let limit = if (s - 0.5).abs() < 1e-6 {
                0.5
            } else {
                max_angle_deg
            };
            assert!(
                ang < limit,
                "G1 angle {ang:.3} deg >= {limit} on {:?} at s={s}",
                c.slave_edge
            );
        }
    }
}

fn cross_iso_curvature(patch: &NurbsSurfacePatch, edge: SurfaceBoundaryEdge, s: f64) -> f64 {
    let iso = extract_cross_isoparm(patch, edge, s).unwrap();
    let (t0, t1) = iso.domain();
    let t = match edge {
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::VMin => t0,
        SurfaceBoundaryEdge::UMax | SurfaceBoundaryEdge::VMax => t1,
    };
    let d = iso.derivatives(t, 2);
    let speed = vec3::norm(d[1]);
    vec3::norm(vec3::cross(d[1], d[2])) / (speed * speed * speed)
}

fn assert_rim_g2_curvature(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    cap: &NurbsSurfacePatch,
    constraints: &[SquareBoundaryConstraint],
) {
    for c in constraints {
        let [u0, u1] = c
            .master_param_range
            .expect("quarter-arc master_param_range");
        let k_master = cross_iso_curvature(master, master_edge, 0.5 * (u0 + u1));
        let k_cap = cross_iso_curvature(cap, c.slave_edge, 0.5);
        let rel = (k_cap - k_master).abs() / k_master.max(1e-3);
        assert!(
            rel < 0.05,
            "G2 curvature mismatch on {:?}: k_master={k_master:.5}, k_cap={k_cap:.5}, rel={rel:.4}",
            c.slave_edge
        );
    }
}

fn revolve_barrel_def(profile: NurbsCurve3D) -> PartFeatureDefinition {
    let op = SurfacingOperation::Revolve {
        profile,
        axis_origin: [0.0; 3],
        axis_dir: [0.0, 0.0, 1.0],
        angle_rad: std::f64::consts::TAU,
        axis_feature: None,
        turn: None,
    };
    let def = SurfacingFeatureDefinition::new(op).unwrap();
    PartFeatureDefinition::Surfacing(Box::new(def))
}

#[test]
fn closed_brep_rim_boundary_patch_aligns_each_quarter_arc_g1_and_g2() {
    let (mut doc, mut eval) = new_doc("closed-rim-g1-g2");
    let profile = NurbsCurve3D::from_cvs(
        3,
        vec![
            [3.0, 0.0, 0.0],
            [3.6, 0.0, 1.3],
            [3.4, 0.0, 2.7],
            [3.0, 0.0, 4.0],
        ],
        None,
    )
    .unwrap();
    let barrel =
        revolve_nurbs_surface(&profile, [0.0; 3], [0.0, 0.0, 1.0], std::f64::consts::TAU).unwrap();
    let barrel_id = doc
        .append_feature("Barrel", revolve_barrel_def(profile.clone()))
        .unwrap();
    let ev = eval.evaluate(&mut doc).unwrap();
    let rim_key = find_top_rim_edge_key(&ev, barrel_id, 4.0);

    for condition in ["tangent", "curvature"] {
        let p = json!({ "edgeLoopRefs": [rim_key], "condition": condition });
        let (bname, bdef) = wire_add_boundary_patch(&mut doc, &mut eval, &p).unwrap();
        let surf_def = as_surf(&bdef);
        let opts = surf_def.boundary_options().expect("rim constraints");
        let cap = surf_def
            .operation()
            .build_patch_with_options(&surf_def.eval_options())
            .expect("rim cap patch");
        assert_rim_g1_continuity(
            &barrel,
            opts.constraints[0].master_edge,
            &cap,
            &opts.constraints,
            3.5,
        );
        let near_rim = cap.eval(0.5, 0.15);
        assert!(
            near_rim[2] > 4.1,
            "{condition} cap should rise upward from z=4 rim, got {near_rim:?}"
        );
        if condition == "curvature" {
            assert_rim_g2_curvature(
                &barrel,
                opts.constraints[0].master_edge,
                &cap,
                &opts.constraints,
            );
        }
        let bp_id = doc.append_feature(&bname, bdef).unwrap();
        let big_profile = NurbsCurve3D::from_cvs(
            3,
            vec![
                [4.5, 0.0, 0.0],
                [5.1, 0.0, 1.3],
                [4.9, 0.0, 2.7],
                [4.5, 0.0, 4.0],
            ],
            None,
        )
        .unwrap();
        doc.replace_feature(barrel_id, revolve_barrel_def(big_profile))
            .unwrap();
        let replayed = as_surf(doc.features().get(bp_id).unwrap().definition())
            .resolve_full_with_snapshot(&doc.to_eval_snapshot(), Some(bp_id))
            .expect("closed rim replay");
        let replayed_cap = replayed
            .operation
            .build_patch_with_options(&replayed.eval_options())
            .expect("replayed rim cap");
        let pt = replayed_cap.eval(0.5, 0.0);
        let rim_r = vec3::norm([pt[0], pt[1], 0.0]);
        assert!(
            (rim_r - 4.5).abs() < 0.05,
            "replayed closed rim cap radius={rim_r}, expected ~4.5"
        );
        doc.replace_feature(barrel_id, revolve_barrel_def(profile.clone()))
            .unwrap();
    }
}

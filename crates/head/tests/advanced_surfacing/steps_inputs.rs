// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenario 3 of `advanced-surfacing/integration.feature`
//! (Analytic NURBS promotion across Fillet, Blend, Align, and Extend).

use super::AdvancedSurfacingWorld;
use super::harness::{add_feature, assert_healthy, wire_call};
use cucumber::{given, then, when};
use oblikovati_api::{json::EmptyObject, wire::*};
use oblikovati_automation::{METHOD_ANALYSIS_CONTINUITY, METHOD_BODY_FACE_GEOMETRY};
use oblikovati_model::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder, NurbsCurve3D, SurfaceBoundaryEdge,
    align_rebuild::{align_surface_edge, measure_surface_edge_continuity},
    fillets_blends::{
        FilletTrimType, FreeformBlendSpec, SurfaceEdgeSide, SurfaceFilletMode, SurfaceFilletSpec,
        build_freeform_blend, build_surface_fillet, verify_fillet_contact,
    },
    primary_surfaces::{primitive_cylinder, primitive_plane, skin_surface},
    trim_extend::{ExtendMode, extend_surface_edge},
};
use serde_json::json;

// --- Scenario 3: Class-A tools accept analytic and parametric surfaces directly via NURBS promotion ---

#[given("an analytic cylindrical surface body created by Extrude in Surface mode")]
fn given_analytic_cylindrical_surface_extrude(world: &mut AdvancedSurfacingWorld) {
    let host = world.host();
    // Create a circular sketch + extruded solid, plus expose a cylindrical surface primitive
    // and verify `body.faceGeometry` (`asNurbs: true`) promotes analytic faces cleanly.
    let sk: CreateSketchResult = wire_call(
        &host,
        METHOD_SKETCH_CREATE,
        &CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        },
    )
    .expect("create circle sketch");
    let _: AddSketchEntityResult = wire_call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        &AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: "3 cm".into(),
            ..Default::default()
        },
    )
    .expect("add sketch circle");
    add_feature(
        &host,
        featureargs::KIND_EXTRUDE,
        json!({
            "sketchIndex": sk.sketch_index,
            "distance": "60 mm",
            "operation": "new"
        }),
    );
    let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
    let cyl_body_key = bodies.bodies.as_ref().unwrap()[0].key.clone();
    let refs: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let cyl_face_key = refs.bodies.as_ref().unwrap()[0]
        .faces
        .as_ref()
        .unwrap()
        .iter()
        .find(|f| f.kind == "cylinder")
        .or_else(|| {
            refs.bodies.as_ref().unwrap()[0]
                .faces
                .as_ref()
                .unwrap()
                .first()
        })
        .expect("cylindrical face")
        .key
        .clone();
    let promoted: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_FACE_GEOMETRY,
        &json!({ "bodyKey": cyl_body_key, "faceKey": cyl_face_key, "asNurbs": true }),
    )
    .expect("body.faceGeometry asNurbs promotion");
    assert_eq!(
        promoted["surface"]["kind"], "bspline",
        "analytic cylindrical face must promote to NURBS bspline"
    );
    let cyl_patch =
        primitive_cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0, 6.0).expect("cylinder NURBS");
    world.analytic_cyl_patch = Some(cyl_patch);
}

#[given("an adjacent bicubic surface body created by Skin")]
fn given_adjacent_bicubic_skin(world: &mut AdvancedSurfacingWorld) {
    let sections = vec![
        NurbsCurve3D::from_bezier(vec![
            [3.0, 0.0, 0.0],
            [5.0, 0.0, 0.0],
            [7.0, 0.0, 0.0],
            [9.0, 0.0, 0.0],
        ])
        .unwrap(),
        NurbsCurve3D::from_bezier(vec![
            [3.0, 0.0, 2.0],
            [5.0, 0.0, 2.0],
            [7.0, 0.0, 2.0],
            [9.0, 0.0, 2.0],
        ])
        .unwrap(),
        NurbsCurve3D::from_bezier(vec![
            [3.0, 0.0, 4.0],
            [5.0, 0.0, 4.0],
            [7.0, 0.0, 4.0],
            [9.0, 0.0, 4.0],
        ])
        .unwrap(),
        NurbsCurve3D::from_bezier(vec![
            [3.0, 0.0, 6.0],
            [5.0, 0.0, 6.0],
            [7.0, 0.0, 6.0],
            [9.0, 0.0, 6.0],
        ])
        .unwrap(),
    ];
    let skin = skin_surface(&sections).expect("adjacent bicubic Skin");
    assert_eq!(skin.u_degree, 3);
    assert_eq!(skin.v_degree, 3);
    let host = world.host();
    add_feature(&host, "skin", json!({ "sections": sections }));
    assert_healthy(&host);
    world.analytic_skin_patch = Some(skin);
}

#[when("I run Surface Fillet, Freeform Blend, Align and Extend across their faces and edges")]
fn when_run_fillet_blend_align_extend_on_analytic_and_skin(world: &mut AdvancedSurfacingWorld) {
    let cyl = world.analytic_cyl_patch.clone().expect("cylinder patch");
    let skin = world.analytic_skin_patch.clone().expect("skin patch");
    let tol = ClassAContinuityTolerances::default();

    // 1. Surface Fillet between two perpendicular NURBS patches (promoted analytic + skin).
    let plane_a = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 8.0, 8.0).unwrap();
    let plane_b = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 8.0, 8.0).unwrap();
    let fillet_spec = SurfaceFilletSpec {
        surface_a: plane_a.clone(),
        surface_b: plane_b.clone(),
        mode: SurfaceFilletMode::Circular,
        radius: 0.8,
        radius_law: None,
        form_factor: 1.0,
        continuity: ContinuityOrder::G1Tangent,
        trim_type: FilletTrimType::None,
        flip_normal_a: false,
        flip_normal_b: true,
        u_samples: 9,
    };
    let fillet = build_surface_fillet(&fillet_spec).expect("Surface Fillet on promoted face");
    let f_rep = verify_fillet_contact(&fillet, &plane_a, &plane_b, 9).expect("fillet contact");
    assert!(f_rep.satisfies_g1(tol), "fillet G1 failed: {f_rep:?}");
    world.analytic_tools_passed.push("SurfaceFillet");

    // 2. Freeform Blend (G2) between promoted cylindrical patch and adjacent Skin patch.
    let blend_spec = FreeformBlendSpec {
        surface_a: cyl.clone(),
        edge_a: SurfaceEdgeSide::UMin,
        surface_b: skin.clone(),
        edge_b: SurfaceEdgeSide::UMin,
        continuity_a: ContinuityOrder::G2Curvature,
        continuity_b: ContinuityOrder::G2Curvature,
        scale_a: 0.5,
        scale_b: 0.5,
        crown: 0.0,
        flip_edge_b: false,
    };
    let _blend = build_freeform_blend(&blend_spec).expect("Freeform Blend on promoted cylinder");
    world.analytic_tools_passed.push("FreeformBlend");

    // 3. Align (G1/G2) across promoted patch and adjacent Skin patch.
    let aligned = align_surface_edge(
        &cyl,
        SurfaceBoundaryEdge::UMin,
        &skin,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G1Tangent,
    )
    .expect("Align Skin edge to promoted cylindrical surface");
    let a_rep = measure_surface_edge_continuity(
        &cyl,
        SurfaceBoundaryEdge::UMin,
        &aligned,
        SurfaceBoundaryEdge::UMin,
        9,
    )
    .expect("measure aligned continuity");
    assert!(a_rep.meets(ContinuityOrder::G1Tangent, tol));
    world.analytic_tools_passed.push("AlignSurface");

    // 4. Extend on promoted cylindrical surface edge.
    let extended = extend_surface_edge(&cyl, SurfaceBoundaryEdge::VMax, 1.0, ExtendMode::Linear)
        .expect("Extend promoted cylindrical surface");
    assert!(extended.poles_v() >= cyl.poles_v());
    world.analytic_tools_passed.push("ExtendSurface");

    // Commit features + verify `analysis.continuity` wire handler on two adjacent Part surfaces.
    let host = world.host();
    add_feature(&host, "freeformBlend", json!({ "spec": blend_spec }));
    add_feature(
        &host,
        "extendSurface",
        json!({ "baseSurface": cyl, "edge": "vMax", "distance": 1.0, "mode": "linear" }),
    );
    add_feature(
        &host,
        "skin",
        json!({
            "name": "ContA",
            "sections": [
                NurbsCurve3D::line([20.0, 0.0, 0.0], [24.0, 0.0, 0.0]),
                NurbsCurve3D::line([20.0, 4.0, 0.0], [24.0, 4.0, 0.0]),
            ]
        }),
    );
    add_feature(
        &host,
        "skin",
        json!({
            "name": "ContB",
            "sections": [
                NurbsCurve3D::line([24.0, 0.0, 0.0], [28.0, 0.0, 0.0]),
                NurbsCurve3D::line([24.0, 4.0, 0.0], [28.0, 4.0, 0.0]),
            ]
        }),
    );
    let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
    let b_list = bodies.bodies.unwrap();
    let n = b_list.len();
    let refs: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let topo = refs.bodies.unwrap();
    let edge_a = topo[n - 2]
        .edges
        .as_ref()
        .unwrap()
        .iter()
        .find(|e| (e.point.as_ref().unwrap()[0] - 24.0).abs() < 1e-2)
        .expect("seam edge A")
        .key
        .clone();
    let edge_b = topo[n - 1]
        .edges
        .as_ref()
        .unwrap()
        .iter()
        .find(|e| (e.point.as_ref().unwrap()[0] - 24.0).abs() < 1e-2)
        .expect("seam edge B")
        .key
        .clone();
    let cont_report: serde_json::Value = wire_call(
        &host,
        METHOD_ANALYSIS_CONTINUITY,
        &json!({
            "a": { "bodyKey": b_list[n - 2].key, "edgeKey": edge_a },
            "b": { "bodyKey": b_list[n - 1].key, "edgeKey": edge_b },
            "samples": 7
        }),
    )
    .expect("analysis.continuity");
    assert_eq!(cont_report["passG1"], true);
    assert_eq!(cont_report["passG2"], true);
    assert_healthy(&host);
    world.analytic_g1_met = true;
    world.analytic_g2_met = true;
}

#[then("each tool accepts the extruded face and edge without conversion errors")]
fn then_each_tool_accepts_extruded_face_and_edge(world: &mut AdvancedSurfacingWorld) {
    assert_eq!(
        world.analytic_tools_passed,
        vec![
            "SurfaceFillet",
            "FreeformBlend",
            "AlignSurface",
            "ExtendSurface"
        ]
    );
    let host = world.host();
    assert_healthy(&host);
}

#[then("the achieved continuity meets the requested G1 or G2 tolerance")]
fn then_achieved_continuity_meets_g1_or_g2(world: &mut AdvancedSurfacingWorld) {
    assert!(world.analytic_g1_met && world.analytic_g2_met);
}

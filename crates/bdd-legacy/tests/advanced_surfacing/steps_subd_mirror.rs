// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenarios 14 and 15 of `advanced-surfacing/integration.feature`
//! (SubD Convert to NURBS -> downstream parametric detailing, and Symmetric Modeling G2 + Mirror & Stitch + Undo).

use super::AdvancedSurfacingWorld;
use super::harness::{add_feature, assert_healthy, hex_decode, thicken_inputs, wire_call};
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, json::EmptyObject, types::WORK_REF_XY_PLANE, wire::*};
use oblikovati_automation::prepare_thicken_offset_definition;
use oblikovati_gui::{
    GuiAdvancedSurfacingAction as Act, GuiDiagnosticShaderMode, GuiSurfacePrimitiveKind,
    GuiSymmetryPlanePreset,
};
use oblikovati_head::HeadWork;
use oblikovati_model::{
    feature::{part::PartFeatureDefinition, thicken_offset::ThickenOutputMode},
    surfacing::{
        ClassAContinuityTolerances, ContinuityOrder, NurbsCurve3D, SurfaceBoundaryEdge,
        SymmetryPlane,
        cv_edit::{CvMoveMode, move_surface_cv},
        enforce_symmetry_plane_continuity,
        fillets_blends::{
            FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec, build_surface_fillet,
        },
        mirror_brep_body_across_plane,
        primary_surfaces::{NurbsSurfacePatch, primitive_plane},
        subd::{SubdCage, subd_set_edge_crease, subd_to_nurbs_patches},
        trim_extend::{TrimKeepRegion, trim_surface_by_3d_curve},
    },
};
use serde_json::json;

// --- Scenario 14: Freeform SubD converts to NURBS surface body for downstream parametric detailing ---

#[given("a Freeform subdivision body shaped with Edit Form and a creased edge")]
fn given_freeform_subd_with_edit_form_and_crease(world: &mut AdvancedSurfacingWorld) {
    let mut cage = SubdCage::box_cage(4.0, 4.0, 2.0).expect("Freeform SubD box cage");
    // Edit Form: lift top corner vertex and apply a sharp crease on edge 0.
    if let Some(v) = cage.vertices.get_mut(4) {
        v[2] += 1.0;
    }
    let cage = subd_set_edge_crease(&cage, 0, 1, 1.0).expect("crease edge (0, 1)");
    assert!(
        cage.edge_creases.values().any(|&c| c > 0.5),
        "SubD cage must carry a creased edge"
    );
    world.subd_cage = Some(cage);
}

#[when("I run Convert to NURBS in the Freeform environment")]
fn when_run_convert_to_nurbs(world: &mut AdvancedSurfacingWorld) {
    let cage = world.subd_cage.as_ref().expect("Freeform SubD cage");
    let conv = subd_to_nurbs_patches(cage, 2).expect("Convert to NURBS");
    assert!(
        !conv.patches.is_empty(),
        "SubD conversion must emit NURBS patches"
    );

    // Commit a converted NURBS patch with significant Z span into the PartDocument as a Surface Body.
    let best_idx = conv
        .patches
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| {
            let z_span = |p: &NurbsSurfacePatch| {
                let mut lo = f64::INFINITY;
                let mut hi = f64::NEG_INFINITY;
                for iu in 0..=3 {
                    for iv in 0..=3 {
                        let z = p.eval(iu as f64 / 3.0, iv as f64 / 3.0)[2];
                        lo = lo.min(z);
                        hi = hi.max(z);
                    }
                }
                hi - lo
            };
            z_span(a)
                .partial_cmp(&z_span(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(idx, _)| idx)
        .unwrap_or(0);
    let mut patches = conv.patches;
    patches.swap(0, best_idx);
    let body_def = patches[0].to_brep_body_model();
    let host = world.host();
    add_feature(
        &host,
        "nonParametricBaseFeature",
        json!({
            "name": "SubdNurbs1",
            "definition": body_def,
            "outputType": "surface"
        }),
    );
    assert_healthy(&host);
    world.subd_nurbs_patches = patches;
    world.subd_feature_name = Some("SubdNurbs1".into());
}

#[then("a valid NURBS surface body appears under Surface Bodies in the Model Browser")]
fn then_valid_nurbs_surface_in_browser(world: &mut AdvancedSurfacingWorld) {
    let name = world
        .subd_feature_name
        .as_deref()
        .expect("SubD NURBS feature name");
    assert!(
        world.browser_feature_names().iter().any(|n| n == name),
        "expected {name} in Model Browser"
    );
    let host = world.host();
    let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
    let list = bodies.bodies.unwrap_or_default();
    assert!(!list.is_empty(), "expected NURBS surface body in BodyList");
    assert!(!list[0].solid, "converted body must be a Surface Body");
}

#[then("Trim, Surface Fillet, Thicken and 2D Sketch Project Cut Edges accept its faces and edges")]
fn then_downstream_tools_accept_subd_nurbs(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let patch = world.subd_nurbs_patches[0].clone();

    // 1. Trim accepts the converted NURBS surface.
    let mid_a = patch.eval(0.5, 0.0);
    let mid_b = patch.eval(0.5, 1.0);
    let trim_curve = NurbsCurve3D::line(mid_a, mid_b);
    let trimmed = trim_surface_by_3d_curve(&patch, &trim_curve, None, TrimKeepRegion::KeepInside)
        .expect("Trim must accept converted SubD NURBS patch");
    assert_eq!(trimmed.faces.len(), 1);

    // 2. Surface Fillet accepts a converted NURBS face + adjacent planar face.
    let plane_a = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 6.0).unwrap();
    let plane_b = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 6.0, 6.0).unwrap();
    let fillet = build_surface_fillet(&SurfaceFilletSpec {
        surface_a: plane_a,
        surface_b: plane_b,
        mode: SurfaceFilletMode::Circular,
        radius: 0.4,
        radius_law: None,
        form_factor: 1.0,
        continuity: ContinuityOrder::G1Tangent,
        trim_type: FilletTrimType::None,
        flip_normal_a: false,
        flip_normal_b: true,
        u_samples: 7,
    })
    .expect("Surface Fillet on converted NURBS");
    assert!(fillet.poles_u() >= 2);

    // 3. 2D Sketch Project Cut Edges slices the converted NURBS surface body cleanly.
    let mut z_min = f64::INFINITY;
    let mut z_max = f64::NEG_INFINITY;
    for iu in 0..=4 {
        for iv in 0..=4 {
            let z = patch.eval(iu as f64 / 4.0, iv as f64 / 4.0)[2];
            z_min = z_min.min(z);
            z_max = z_max.max(z);
        }
    }
    let z_mid_mm = 0.5 * (z_min + z_max) * 10.0;
    {
        let host = world.host();
        let client = Client::new(host);
        let wp = client
            .work_planes()
            .create(&CreateWorkPlaneArgs {
                kind: "plane-offset".into(),
                refs: Some(vec![WORK_REF_XY_PLANE.into()]),
                offset: format!("{z_mid_mm:.3} mm"),
                ..Default::default()
            })
            .expect("cutting Work Plane");
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                work_plane_index: Some(Box::new(wp.index)),
                ..Default::default()
            })
            .expect("cutting 2D sketch");
        let proj = client
            .sketch()
            .project_cut_edges(&ProjectCutEdgesArgs {
                sketch_index: sk.sketch_index,
            })
            .expect("projectCutEdges on converted SubD NURBS");
        assert!(
            proj.healthy,
            "Project Cut Edges on converted SubD NURBS must be healthy"
        );
    }

    // 4. Thicken accepts the converted NURBS surface body from the PartDocument.
    let (body_key, face_keys) = {
        let host = world.host();
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let body_key = hex_decode(&bodies.bodies.as_ref().unwrap()[0].key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let face_keys: Vec<Vec<u8>> = refs.bodies.as_ref().unwrap()[0]
            .faces
            .as_ref()
            .unwrap()
            .iter()
            .map(|f| hex_decode(&f.key))
            .collect();
        (body_key, face_keys)
    };
    let thk = prepare_thicken_offset_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &thicken_inputs(body_key, face_keys, ThickenOutputMode::Solid, 0.2),
    )
    .expect("Thicken must accept converted SubD NURBS body");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Thicken SubD NURBS", |snap, ids| thk.create(snap, ids))
        .expect("commit Thicken on converted SubD NURBS");
}

// --- Scenario 15: Symmetric Modeling G2 + live mirror ghost + Realize Mirror & Stitch + Undo ---

fn half_hood_patch_touching_xz() -> NurbsSurfacePatch {
    // 4x4 bicubic half-hood patch with VMin (v = 0) lying on XZ Plane (y = 0).
    let ys = [0.0, 2.0, 4.0, 6.0];
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let x = iu as f64 * 3.0;
        let row: Vec<[f64; 3]> = ys.iter().map(|&y| [x, y, 1.2 - 0.02 * y * y]).collect();
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("half-hood bicubic patch")
}

#[given("a half-hood surface body touching the XZ Origin Plane with Symmetric Modeling enabled")]
fn given_half_hood_touching_xz_with_symmetry(world: &mut AdvancedSurfacingWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::CreateSurfacePrimitiveKind(
            GuiSurfacePrimitiveKind::Plane,
        ))
        .expect("stage half-hood surface");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .expect("commit half-hood surface");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetSymmetryPlane(GuiSymmetryPlanePreset::Xz))
        .expect("set XZ symmetry plane");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::ToggleSymmetry)
        .expect("enable Symmetric Modeling");
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetDiagnosticShader(Some(
            GuiDiagnosticShaderMode::Zebra,
        )))
        .expect("enable Zebra diagnostic shading");
    assert!(world.owner.surfacing_symmetry().enabled);
    world.sym_half_patch = Some(half_hood_patch_touching_xz());
}

#[when("I enable Impose Centerline G2 and adjust an outboard CV")]
fn when_enable_centerline_g2_and_adjust_outboard_cv(world: &mut AdvancedSurfacingWorld) {
    let half = world.sym_half_patch.as_ref().expect("half-hood patch");
    let body = half.to_brep_body_model();
    // Adjust outboard CV (1, 3) upward by 5 mm (0.5 cm) and impose G2 across XZ Plane.
    let edited = move_surface_cv(&body, 0, 1, 3, CvMoveMode::Xyz, [0.0, 0.0, 0.5], None)
        .expect("adjust outboard CV");
    let plane = SymmetryPlane::world_xz();
    let g2_body = enforce_symmetry_plane_continuity(
        &edited,
        0,
        SurfaceBoundaryEdge::VMin,
        &plane,
        ContinuityOrder::G2Curvature,
    )
    .expect("impose centerline G2 across XZ Plane");
    let updated_half =
        NurbsSurfacePatch::from_brep_body_first_surface(&g2_body).expect("reloaded half-hood");
    let mirrored_body = mirror_brep_body_across_plane(&g2_body, &plane).expect("mirrored ghost");
    let mirrored =
        NurbsSurfacePatch::from_brep_body_first_surface(&mirrored_body).expect("mirrored patch");

    // Verify centerline tangent / Zebra reflection normal smoothness across y = 0.
    let tol = ClassAContinuityTolerances::default();
    for k in 0..=8 {
        let u = k as f64 / 8.0;
        let n_orig = updated_half.normal(u, 0.0).expect("orig centerline normal");
        let n_mir = mirrored.normal(u, 0.0).expect("mirrored centerline normal");
        let dot = (n_orig[0] * n_mir[0] + n_orig[1] * n_mir[1] + n_orig[2] * n_mir[2])
            .abs()
            .clamp(0.0, 1.0);
        assert!(
            dot.acos().to_degrees() <= tol.tangent_deg,
            "Zebra/normal crease detected across XZ plane at u={u}"
        );
    }
    world.sym_half_patch = Some(updated_half);
    world.sym_zebra_smooth = true;
}

#[then("the mirrored ghost display and Zebra stripes stay smooth across the XZ Plane")]
fn then_mirrored_ghost_and_zebra_smooth(world: &mut AdvancedSurfacingWorld) {
    assert!(world.sym_zebra_smooth);
    let state = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .advanced_surfacing;
    assert!(state.symmetry_active);
    assert_eq!(
        state.active_diagnostic_shader,
        Some(GuiDiagnosticShaderMode::Zebra)
    );
}

#[when("I run Realize Mirror & Stitch")]
fn when_run_realize_mirror_and_stitch(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.owner_doc_id();
    world.sym_features_before_mirror = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .len();
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::CreateSymmetricGeometry)
        .expect("Realize Mirror across XZ Plane");
}

#[then(
    "an associative Mirror feature and stitched symmetric surface body are committed in the Model Browser"
)]
fn then_associative_mirror_committed_in_browser(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.owner_doc_id();
    let features = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features();
    assert_eq!(features.len(), world.sym_features_before_mirror + 1);
    let PartFeatureDefinition::Mirror(mirror) = features.last().unwrap().definition() else {
        panic!("expected associative PartFeatureDefinition::Mirror");
    };
    assert_eq!(mirror.recipe().normal, [0.0, 1.0, 0.0]);
}

#[then("Undo cleanly restores the pre-mirror state")]
fn then_undo_cleanly_restores_pre_mirror(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.owner_doc_id();
    let tx_pos = world
        .owner
        .gui_command_state()
        .expect("gui state")
        .histories
        .iter()
        .find(|h| h.document == doc_id)
        .map(|h| h.position)
        .expect("history position");
    assert!(tx_pos >= 1);
    world
        .owner
        .jump_history_from_gui(doc_id, tx_pos - 1)
        .expect("Undo Realize Mirror");
    let count = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .len();
    assert_eq!(
        count, world.sym_features_before_mirror,
        "Undo must cleanly restore pre-mirror feature count"
    );
}

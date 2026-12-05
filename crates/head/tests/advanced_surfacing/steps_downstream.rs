// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenario 16 of `advanced-surfacing/integration.feature`
//! (Downstream trim, thicken, fillet, mirror, pattern, combine, measure, assembly constraint,
//! 2D drawing views, and save/reopen preservation).

use super::AdvancedSurfacingWorld;
use super::harness::{
    add_feature, approx, assert_healthy, create_doc, extrude_centered_box, hex_decode,
    identity_matrix, thicken_inputs, translated_matrix, wire_call,
};
use cucumber::{then, when};
use oblikovati_api::{json::EmptyObject, types::BASE_VIEW_ISO, wire::*};
use oblikovati_automation::{
    FilletEdgeSetInput, FilletV2Inputs, MirrorInputs, PartUpdateAccess, RectangularPatternInputs,
    SculptFeatureInputs, prepare_fillet_v2, prepare_mirror_definition,
    prepare_rectangular_pattern_definition, prepare_sculpt_definition,
    prepare_thicken_offset_definition,
};
use oblikovati_martensite::{TransientBrepRegistry, drawing_base_view_solids};
use oblikovati_model::{
    drawing::DrawingBaseViewDefinition,
    feature::{
        fillet_options::{FilletAdvancedOptions, FilletContinuity, FilletMode},
        mirror::{MirrorComputeMethod, MirrorMode, MirrorSolidOperation},
        rectangular_pattern::{
            PatternCreationMethod, PatternOrientation, PatternTargetMode, RectangularDistribution,
        },
        sculpt::{SculptOperation, SculptSurfaceSelection, SculptSurfaceSide},
        thicken_offset::ThickenOutputMode,
    },
    surfacing::{
        NurbsCurve3D,
        primary_surfaces::primitive_plane,
        trim_extend::{TrimKeepRegion, trim_surface_by_3d_curve},
    },
};
use serde_json::json;
use std::collections::BTreeSet;

#[when(
    "I trim, thicken, fillet, mirror, pattern, combine, measure, constrain in an assembly and place 2D drawing views of it"
)]
fn when_run_all_downstream_solid_assembly_drawing_tools(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();

    // 1. Trim a planar NURBS surface with a 3D curve and verify certification + area.
    let patch = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0).unwrap();
    let trim_curve = NurbsCurve3D::line([4.0, 0.0, 2.0], [4.0, 4.0, 2.0]);
    let trimmed = trim_surface_by_3d_curve(
        &patch,
        &trim_curve,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::KeepInside,
    )
    .expect("trim surface");
    let mut reg = TransientBrepRegistry::new();
    let built = reg.create_from_model_definition(&trimmed).unwrap();
    reg.certify_handle(built.handle).unwrap();
    approx(
        reg.surfacing_metrics(built.handle).unwrap().surface_area,
        16.0,
        1e-2,
    );
    world.downstream_completed.push("trim");

    // 2. Add Skin2 + Skin3 sharing an edge, Stitch -> Thicken -> Fillet -> Measure.
    let (stitched_key, stitched_faces) = {
        let host = world.host();
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([10.0, 0.0, 0.0], [15.0, 0.0, 0.0]),
                    NurbsCurve3D::line([10.0, 4.0, 0.0], [15.0, 4.0, 0.0]),
                ]
            }),
        );
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([15.0, 0.0, 0.0], [15.0, 0.0, 4.0]),
                    NurbsCurve3D::line([15.0, 4.0, 0.0], [15.0, 4.0, 4.0]),
                ]
            }),
        );
        add_feature(
            &host,
            featureargs::KIND_STITCH,
            json!({
                "surfaceRefs": ["Skin2", "Skin3"],
                "tolerance": "0.01 mm",
                "maintainAsSurface": true
            }),
        );
        let bodies2: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let stitched_key = hex_decode(&bodies2.bodies.as_ref().unwrap().last().unwrap().key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let face_keys: Vec<Vec<u8>> = refs
            .bodies
            .as_ref()
            .unwrap()
            .last()
            .unwrap()
            .faces
            .as_ref()
            .unwrap()
            .iter()
            .map(|f| hex_decode(&f.key))
            .collect();
        (stitched_key, face_keys)
    };

    // 3. Thicken stitched L-shell into a solid.
    let thk = prepare_thicken_offset_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &thicken_inputs(stitched_key, stitched_faces, ThickenOutputMode::Solid, 0.5),
    )
    .expect("prepare thicken");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Thicken", |snap, ids| thk.create(snap, ids))
        .expect("commit thicken");
    world.downstream_completed.push("thicken");

    // 4. Fillet shared edge of thickened solid.
    let (thick_key, edge_key) = {
        let host = world.host();
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let thick_key = hex_decode(&bodies.bodies.as_ref().unwrap().last().unwrap().key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let thick_body = refs.bodies.as_ref().unwrap().last().unwrap();
        let edge = thick_body
            .edges
            .as_ref()
            .unwrap()
            .iter()
            .find(|e| {
                let p = e.point.as_ref().unwrap();
                (p[0] - 15.0).abs() < 0.1 && (p[1] - 2.0).abs() < 0.6 && p[2].abs() < 0.1
            })
            .expect("shared edge for fillet");
        (thick_key, hex_decode(&edge.key))
    };
    let fil = prepare_fillet_v2(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &FilletV2Inputs {
            body: thick_key,
            mode: FilletMode::default(),
            continuity: FilletContinuity::Tangent,
            smooth_radius_transition: false,
            edge_sets: vec![FilletEdgeSetInput {
                edges: vec![edge_key],
                radius: "1.0 mm".into(),
            }],
            variable_points: Vec::new(),
            corner_setback: None,
            advanced: FilletAdvancedOptions::default(),
        },
    )
    .expect("prepare fillet");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Fillet", |snap, ids| fil.create(snap, ids))
        .expect("commit fillet");
    world.downstream_completed.push("fillet");

    // 5. Mirror the unconsumed Class-A surface body (Skin1).
    let (skin1_key, skin1_id) = {
        let host = world.host();
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let key = hex_decode(&bodies.bodies.as_ref().unwrap()[0].key);
        drop(host);
        let fid = world
            .files
            .workspace()
            .session(doc_id)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .find(|f| f.name() == "Skin1")
            .expect("Skin1")
            .id();
        (key, fid)
    };
    let mir = prepare_mirror_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &MirrorInputs {
            mode: MirrorMode::Solid,
            sources: Vec::new(),
            target_body: Some(skin1_key),
            origin: [0.0; 3],
            normal: [1.0, 0.0, 0.0],
            plane_ref: None,
            remove_original: false,
            solid_operation: MirrorSolidOperation::NewSolid,
            compute_method: MirrorComputeMethod::Identical,
            included_surfaces: Vec::new(),
        },
    )
    .expect("prepare mirror");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Mirror", |snap, ids| mir.create(snap, ids))
        .expect("commit mirror");
    world.downstream_completed.push("mirror");

    // 6. Rectangular pattern the unconsumed Class-A surface body (Skin1).
    let pat = prepare_rectangular_pattern_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &RectangularPatternInputs {
            mode: PatternTargetMode::Solid,
            sources: vec![skin1_id],
            direction_axes: [None, None],
            direction_vectors: [Some([0.0, 1.0, 0.0]), None],
            direction_reversed: [false, false],
            counts: [2, 1],
            distances: ["50 mm".into(), "0 mm".into()],
            distribution: [
                RectangularDistribution::Spacing,
                RectangularDistribution::Spacing,
            ],
            mid_plane: [false, false],
            irregular: [Vec::new(), Vec::new()],
            creation_method: PatternCreationMethod::Identical,
            orientation: PatternOrientation::Identical,
            boundary: None,
            suppressed: BTreeSet::new(),
        },
    )
    .expect("prepare pattern");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Pattern", |snap, ids| pat.create(snap, ids))
        .expect("commit pattern");
    world.downstream_completed.push("pattern");

    // 7. Combine / Sculpt: cut an extruded solid with a Skin surface.
    let (solid_key, cut_surf_key) = {
        let host = world.host();
        extrude_centered_box(&host, "40 mm", "40 mm", "30 mm");
        let b1: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let solid_key = hex_decode(&b1.bodies.as_ref().unwrap().last().unwrap().key);
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([-5.0, -5.0, 1.5], [10.0, -5.0, 1.5]),
                    NurbsCurve3D::line([-5.0, 10.0, 1.5], [10.0, 10.0, 1.5]),
                ]
            }),
        );
        let b2: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let surf_key = hex_decode(&b2.bodies.as_ref().unwrap().last().unwrap().key);
        (solid_key, surf_key)
    };
    let sculpt = prepare_sculpt_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &SculptFeatureInputs {
            operation: SculptOperation::Remove,
            surfaces: vec![SculptSurfaceSelection {
                body: cut_surf_key,
                side: SculptSurfaceSide::Direction1,
            }],
            target_solid: Some(solid_key),
        },
    )
    .expect("prepare sculpt");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Sculpt", |snap, ids| sculpt.create(snap, ids))
        .expect("commit sculpt");
    world.downstream_completed.push("combine");

    // 8. Measure physical properties + 2D Drawing HLR view projection.
    world.replay.ensure_part(&mut world.files, doc_id).unwrap();
    let eval = world.replay.current_part(&world.files, doc_id).unwrap();
    let session = world.files.workspace().session(doc_id).unwrap();
    let guid = world
        .files
        .workspace()
        .identity(doc_id)
        .unwrap()
        .internal_name;
    let solid = eval
        .ordered_body_outputs()
        .find(|(_, b)| !b.is_surface())
        .expect("solid for measure")
        .1;
    let key = solid.body_reference_key(session.history(), guid).unwrap();
    let props = solid
        .physical_properties(session.history(), guid, key)
        .expect("measure physical properties");
    assert!(props.geometry.volume > 0.0);
    world.downstream_completed.push("measure");

    let bodies: Vec<_> = eval.ordered_bodies().collect();
    let view = DrawingBaseViewDefinition::new("Iso", BASE_VIEW_ISO, 1.0, [100.0, 100.0])
        .expect("base view def");
    let projection =
        drawing_base_view_solids(session.history(), guid, &bodies, &view).expect("HLR projection");
    world.drawing_visible_curves = projection.curves.visible.len();
    world.downstream_completed.push("drawing");

    // Record feature names before saving & placing in assembly.
    world.saved_feature_names = world.browser_feature_names();

    // 9. Assembly face mate constraint against a solid part.
    let host = world.host();
    let refs_a: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let surf_face_key = refs_a.bodies.as_ref().unwrap()[0].faces.as_ref().unwrap()[0]
        .key
        .clone();
    let _: serde_json::Value = wire_call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        &SaveDocumentAsArgs {
            document: doc_id,
            new_full_document_name: "/virtual/m49-s16-surface.opd".into(),
        },
    )
    .expect("save surface part");

    let part_b = create_doc(&host, "part", "m49-s16-solid");
    extrude_centered_box(&host, "40 mm", "40 mm", "20 mm");
    let refs_b: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let solid_face_key = refs_b.bodies.as_ref().unwrap()[0].faces.as_ref().unwrap()[0]
        .key
        .clone();
    let _: serde_json::Value = wire_call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        &SaveDocumentAsArgs {
            document: part_b,
            new_full_document_name: "/virtual/m49-s16-solid.opd".into(),
        },
    )
    .expect("save solid part");

    let asm_id = create_doc(&host, "assembly", "m49-s16-assembly");
    let occ_a: OccurrenceResult = wire_call(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: doc_id,
            name: "SurfacePart:1".into(),
            transform: identity_matrix(),
        },
    )
    .expect("place surface part");
    let occ_b: OccurrenceResult = wire_call(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: part_b,
            name: "SolidPart:1".into(),
            transform: translated_matrix(0.0, 0.0, 10.0),
        },
    )
    .expect("place solid part");

    let mate: ConstraintResult = wire_call(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
        &AddMateArgs {
            a: ConstraintGeomRef {
                occurrence: occ_a.occurrence.id,
                entity: surf_face_key,
            },
            b: ConstraintGeomRef {
                occurrence: occ_b.occurrence.id,
                entity: solid_face_key,
            },
            offset: 0.0,
            solution: "opposed".into(),
        },
    )
    .expect("add mate constraint on Class-A surface face");
    assert_eq!(mate.constraint.type_, "mate");

    let listed: ConstraintsResult =
        wire_call(&host, METHOD_ASSEMBLY_CONSTRAINTS_LIST, &EmptyObject {}).unwrap();
    world.assembly_constraint_count = listed.constraints.unwrap_or_default().len();
    world.assembly_doc_id = Some(asm_id);
    world.downstream_completed.push("assembly");
}

#[then("every downstream command completes using standard B-Rep references")]
fn then_every_downstream_command_completes(world: &mut AdvancedSurfacingWorld) {
    assert_eq!(
        world.downstream_completed.len(),
        9,
        "expected all 9 downstream tools to complete: {:?}",
        world.downstream_completed
    );
    assert!(
        world.drawing_visible_curves >= 4,
        "expected >= 4 visible 2D drawing curves, got {}",
        world.drawing_visible_curves
    );
    assert_eq!(world.assembly_constraint_count, 1);
}

#[then("save and reopen preserves every feature, parameter link and topological reference intact")]
fn then_save_and_reopen_preserves_everything(world: &mut AdvancedSurfacingWorld) {
    let part_id = world.doc_id();
    let asm_id = world.assembly_doc_id;
    let path = "/virtual/m49-s16-surface.opd";
    let reopened_id = {
        let host = world.host();
        if let Some(asm) = asm_id {
            let _: serde_json::Value = wire_call(
                &host,
                METHOD_DOCUMENTS_CLOSE,
                &CloseDocumentArgs {
                    id: asm,
                    force: true,
                },
            )
            .expect("close dependent assembly before closing part");
        }
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_DOCUMENTS_CLOSE,
            &CloseDocumentArgs {
                id: part_id,
                force: true,
            },
        )
        .expect("close part");
        let reopened: DocumentInfo = wire_call(
            &host,
            METHOD_DOCUMENTS_OPEN,
            &OpenDocumentArgs {
                full_document_name: path.into(),
                visible: true,
                ..Default::default()
            },
        )
        .expect("reopen part");
        reopened.id
    };
    world.doc_id = Some(reopened_id);
    assert_eq!(world.browser_feature_names(), world.saved_feature_names);
    let host = world.host();
    assert_healthy(&host);
}

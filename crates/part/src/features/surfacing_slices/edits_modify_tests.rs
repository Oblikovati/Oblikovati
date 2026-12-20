// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `stitch_edit`, `hydrate_trim`, and `hydrate_mesh` (#4304).

use super::{edits_modify::stitch_edit, freeform_mesh::MESH_SPEC, modify::TRIM_SPEC};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        stitch::{StitchDefinition, StitchRecipe},
        surfacing_feature::{
            MeshFeatureOptions, SurfaceTrimTool, SurfacingFeatureDefinition, SurfacingInputRefs,
            SurfacingMeshKind, SurfacingOperation,
        },
    },
    identity::{DocumentGuid, SemanticReferenceName},
    kernel::body_queries::hex_key,
    surfacing::{
        mesh::TriangleMesh, primary_surfaces::primitive_plane, trim_extend::TrimKeepRegion,
    },
};
use oblikovati_api::{json::JsonValue, wire::EditFeatureArgs};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use serde_json::json;

fn body_key(feature: u64) -> Vec<u8> {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    SemanticReferenceName::new(doc, feature, 4, "thicken-offset", "body", &[1])
        .unwrap()
        .encode()
        .unwrap()
}

fn sample_stitch_def() -> PartFeatureDefinition {
    let recipe = StitchRecipe {
        version: 1,
        surfaces: vec![body_key(1), body_key(2)],
        maintain_as_surface: true,
        maximum_tolerance_mm: 0.25,
        show_edge_conditions: false,
        show_near_tangent: false,
    };
    PartFeatureDefinition::Stitch(Box::new(StitchDefinition::from_recipe(recipe).unwrap()))
}

#[test]
fn stitch_edit_allows_args_only_and_updates_maintain_and_surfaces() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "StitchArgs");
    let mut eval = PartEvaluationService::new();
    let (k3, k4) = (body_key(3), body_key(4));
    let req = EditFeatureArgs {
        id: 1,
        scalars: None,
        args: JsonValue(Some(json!({
            "maintainAsSurface": false,
            "surfaces": [hex_key(&k3), hex_key(&k4)]
        }))),
        ..EditFeatureArgs::default()
    };
    let updated = stitch_edit(&mut doc, &mut eval, &sample_stitch_def(), &req).unwrap();
    let PartFeatureDefinition::Stitch(s) = updated else {
        panic!("expected Stitch");
    };
    assert!(!s.maintain_as_surface());
    assert!((s.maximum_tolerance_mm() - 0.25).abs() < 1e-9);
    assert_eq!(s.surfaces(), &[k3, k4]);
}

#[test]
fn stitch_edit_rejects_non_boolean_maintain_as_surface_quoting_value() {
    let mut doc = PartDocument::new(DocumentId::new(2).unwrap(), "StitchBadBool");
    let mut eval = PartEvaluationService::new();
    let req = EditFeatureArgs {
        id: 1,
        scalars: None,
        args: JsonValue(Some(json!({ "maintainAsSurface": "not-a-bool" }))),
        ..EditFeatureArgs::default()
    };
    let err = stitch_edit(&mut doc, &mut eval, &sample_stitch_def(), &req)
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("not-a-bool") && err.contains("boolean"),
        "{err}"
    );
}

#[test]
fn hydrate_trim_preserves_keep_outside() {
    let doc = PartDocument::new(DocumentId::new(3).unwrap(), "TrimHydrate");
    let op = SurfacingOperation::TrimSurface {
        base_surface: primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0)
            .unwrap(),
        base_body: None,
        tool: SurfaceTrimTool::UvLoop {
            uv_loop: vec![[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
        },
        keep: TrimKeepRegion::KeepOutside,
    };
    let def =
        PartFeatureDefinition::Surfacing(Box::new(SurfacingFeatureDefinition::new(op).unwrap()));
    let values = (TRIM_SPEC.hydrate_edit)(&def, doc.parameters());
    assert_eq!(
        values.get("trimMode"),
        Some(&PanelValue::Choice("KeepOutside".into()))
    );
}

#[test]
fn hydrate_mesh_preserves_solid_true() {
    let doc = PartDocument::new(DocumentId::new(4).unwrap(), "MeshHydrate");
    let mesh = TriangleMesh::new(
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ],
        vec![[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
    )
    .unwrap();
    let op = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::NurbsToMesh,
        mesh,
        iterations: 0,
        factor: 0.0,
    };
    let opts = Some(MeshFeatureOptions {
        solid: true,
        target_spans: None,
    });
    let def = PartFeatureDefinition::Surfacing(Box::new(
        SurfacingFeatureDefinition::new_with_mesh_options(op, SurfacingInputRefs::default(), opts)
            .unwrap(),
    ));
    let values = (MESH_SPEC.hydrate_edit)(&def, doc.parameters());
    assert_eq!(values.get("solid"), Some(&PanelValue::Toggle(true)));
}

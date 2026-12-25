// SPDX-License-Identifier: GPL-2.0-only
//! Browser outline and display tessellation helpers for [`crate::Workspace`].

use crate::{
    session::OpenDocument,
    types::WorkspaceError,
    workspace_face_mesh::{WorkspaceBrowserItem, WorkspaceFaceMesh},
};
use oblikovati_assembly::AssemblyDocument;
use oblikovati_drawing::DrawingDocument;
use oblikovati_foundation::FeatureId;
use oblikovati_part::{
    EvaluatedPart, FeatureEvaluationStatus, PartDocument, PartFeatureKind, PartFeatureSlice,
    PrismMeshOptions,
};

const DISPLAY_CHORD_ERROR: f64 = 0.05; // tol:tessellation display linear chord deflection
const DISPLAY_ANGULAR_ERROR: f64 = 0.25; // tol:tessellation display angular deflection in radians

pub(crate) fn display_mesh_options() -> PrismMeshOptions {
    PrismMeshOptions {
        chord_error: DISPLAY_CHORD_ERROR,
        angular_error: DISPLAY_ANGULAR_ERROR,
    }
}

pub(super) fn non_part_browser_items(doc: Option<&OpenDocument>) -> Vec<WorkspaceBrowserItem> {
    match doc {
        Some(OpenDocument::Assembly(session)) => assembly_browser_items(session.document()),
        Some(OpenDocument::Drawing(session)) => drawing_browser_items(session.document()),
        _ => Vec::new(),
    }
}

pub(super) fn assembly_browser_items(doc: &AssemblyDocument) -> Vec<WorkspaceBrowserItem> {
    doc.occurrences()
        .iter()
        .enumerate()
        .filter_map(|(idx, occ)| {
            let id = FeatureId::new((idx + 1) as u64).ok()?;
            Some(WorkspaceBrowserItem {
                id,
                name: occ.name.clone(),
                kind: "Occurrence",
                editable: false,
                suppressed: occ.suppressed,
                healthy: true,
                health_summary: String::new(),
                extended_name: None,
            })
        })
        .collect()
}

pub(super) fn drawing_browser_items(doc: &DrawingDocument) -> Vec<WorkspaceBrowserItem> {
    doc.sheets()
        .iter()
        .enumerate()
        .filter_map(|(idx, sheet)| {
            let id = FeatureId::new((idx + 1) as u64).ok()?;
            Some(WorkspaceBrowserItem {
                id,
                name: sheet.name.clone(),
                kind: "Sheet",
                editable: false,
                suppressed: false,
                healthy: true,
                health_summary: String::new(),
                extended_name: None,
            })
        })
        .collect()
}

pub(crate) fn collect_part_face_meshes(
    part: &PartDocument,
    evaluated: &EvaluatedPart,
) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
    let mut out = Vec::new();
    for body in evaluated.shown_body_slots(part) {
        let Ok(feature_id) = FeatureId::new(body.0.0) else {
            continue;
        };
        let meshes = evaluated.display_body(body, display_mesh_options())?;
        out.extend(meshes.into_iter().map(|(mesh, color)| WorkspaceFaceMesh {
            feature_id,
            color,
            is_overlay: mesh.key.is_empty(),
            face_key: mesh.key,
            triangles: mesh.triangles,
            normals: mesh.normals,
        }));
    }
    Ok(out)
}

pub(super) fn collect_part_browser_items(
    part: &PartDocument,
    evaluated: &EvaluatedPart,
) -> Vec<WorkspaceBrowserItem> {
    part.features()
        .features()
        .iter()
        .filter_map(|feat| {
            let kind = PartFeatureKind::from_definition(feat.definition())
                .map_or("Feature", PartFeatureKind::label);
            // A model state can suppress a feature that its definition does not.
            let suppressed = part
                .feature_suppressed(feat.id())
                .unwrap_or(feat.suppressed());
            let item = part_browser_item(feat.id().0, feat.name(), kind, suppressed, evaluated)?;
            Some(WorkspaceBrowserItem {
                extended_name: PartFeatureSlice::extended_name(part, feat.id()),
                ..item
            })
        })
        .collect()
}

fn part_browser_item(
    raw_id: u64,
    name: &str,
    kind: &'static str,
    suppressed: bool,
    evaluated: &EvaluatedPart,
) -> Option<WorkspaceBrowserItem> {
    let id = FeatureId::new(raw_id).ok()?;
    let (healthy, health_summary) = feature_health(evaluated, raw_id);
    Some(WorkspaceBrowserItem {
        id,
        name: name.to_owned(),
        kind,
        editable: true,
        suppressed,
        healthy,
        health_summary,
        extended_name: None,
    })
}

fn feature_health(evaluated: &EvaluatedPart, raw_id: u64) -> (bool, String) {
    let Some(rec) = evaluated.health().iter().find(|r| r.feature.0 == raw_id) else {
        return (true, String::new());
    };
    match &rec.status {
        FeatureEvaluationStatus::Healthy | FeatureEvaluationStatus::Suppressed => {
            (true, String::new())
        }
        FeatureEvaluationStatus::Failed(err) => (false, err.to_string()),
        FeatureEvaluationStatus::ConditionFailed(err) => (false, err.to_string()),
        FeatureEvaluationStatus::Blocked { drivers } => (false, format!("blocked by {drivers:?}")),
    }
}

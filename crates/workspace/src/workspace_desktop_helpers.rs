// SPDX-License-Identifier: GPL-2.0-only
//! Browser outline and display tessellation helpers for [`crate::Workspace`].

use crate::{
    component_colors::ColorTriangles,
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
    collect_part_face_meshes_with_assets(part, evaluated, None)
}

pub(crate) type AssetLibs<'a> = (
    &'a oblikovati_assets::ProjectAssetLibrary,
    &'a oblikovati_assets::BuiltinAssetCatalog,
);

pub(crate) fn collect_part_face_meshes_with_assets(
    part: &PartDocument,
    evaluated: &EvaluatedPart,
    libraries: Option<AssetLibs<'_>>,
) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
    let (keys, slots) = (evaluated.live_body_keys()?, evaluated.live_body_slots());
    let mut out = Vec::new();
    for body in evaluated.shown_body_slots(part) {
        let Ok(fid) = FeatureId::new(body.0.0) else {
            continue;
        };
        let bref = slots
            .iter()
            .position(|&s| s == body)
            .and_then(|i| assignment_ref(&keys[i]));
        let meshes = evaluated.display_body(body, display_mesh_options())?;
        push_body_faces((part, libraries), (fid, bref.as_ref()), meshes, &mut out);
    }
    Ok(out)
}

/// The faces of all bodies with their colors. Without a document there is only the color that a
/// Finish feature gives. The part window has a mesh for each face to select it; an assembly needs
/// only the triangles of each color.
pub(crate) fn body_color_triangles(
    source: Option<(&PartDocument, AssetLibs<'_>)>,
    evaluated: &EvaluatedPart,
    options: PrismMeshOptions,
) -> Result<ColorTriangles, WorkspaceError> {
    let (keys, slots) = (evaluated.live_body_keys()?, evaluated.live_body_slots());
    let mut out = ColorTriangles::new();
    for (slot, key) in slots.into_iter().zip(&keys) {
        let body = assignment_ref(key);
        let faces = evaluated.display_body(slot, options)?.into_iter();
        // The lines of threads and marks have no key; an assembly does not show them.
        for (mesh, own) in faces.filter(|(mesh, _)| !mesh.key.is_empty()) {
            let assigned =
                |(part, libs)| face_display_color(part, Some(libs), body.as_ref(), &mesh.key, own);
            out.push((source.map_or(own, assigned), mesh.triangles));
        }
    }
    Ok(out)
}

fn push_body_faces(
    (part, libs): (&PartDocument, Option<AssetLibs<'_>>),
    (feature_id, body_ref): (FeatureId, Option<&oblikovati_assets::AssignmentReference>),
    meshes: impl IntoIterator<Item = (oblikovati_part::NamedFaceMesh, Option<[f32; 4]>)>,
    out: &mut Vec<WorkspaceFaceMesh>,
) {
    for (mesh, color) in meshes {
        let color = face_display_color(part, libs, body_ref, &mesh.key, color);
        let is_overlay = mesh.key.is_empty();
        out.push(WorkspaceFaceMesh {
            feature_id,
            color,
            is_overlay,
            face_key: mesh.key,
            triangles: mesh.triangles,
            normals: mesh.normals,
        });
    }
}

fn face_display_color(
    part: &PartDocument,
    libraries: Option<AssetLibs<'_>>,
    body_ref: Option<&oblikovati_assets::AssignmentReference>,
    face_key: &[u8],
    existing: Option<[f32; 4]>,
) -> Option<[f32; 4]> {
    existing.or_else(|| {
        (!face_key.is_empty())
            .then(|| resolve_face_color(part, libraries?, body_ref?, face_key))
            .flatten()
    })
}

fn assignment_ref(raw_key: &[u8]) -> Option<oblikovati_assets::AssignmentReference> {
    let canonical = oblikovati_foundation::ReferenceEnvelope::decode(raw_key)
        .and_then(|env| env.encode_current())
        .ok()?;
    let hex: String = canonical.iter().map(|b| format!("{b:02x}")).collect();
    oblikovati_assets::AssignmentReference::new(&hex, Vec::new()).ok()
}

fn resolve_face_color(
    part: &PartDocument,
    (project, catalog): (
        &oblikovati_assets::ProjectAssetLibrary,
        &oblikovati_assets::BuiltinAssetCatalog,
    ),
    body_ref: &oblikovati_assets::AssignmentReference,
    face_key: &[u8],
) -> Option<[f32; 4]> {
    let face_ref = assignment_ref(face_key);
    let asset = part
        .assets()
        .resolve_entity_appearance(project, catalog, body_ref, face_ref.as_ref())
        .ok()?;
    if asset.info().id == "default" {
        return None;
    }
    Some(crate::design_view_display::shown_color(asset))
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

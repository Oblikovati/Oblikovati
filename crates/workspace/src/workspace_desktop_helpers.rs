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
    collect_part_face_meshes_with_assets(part, evaluated, None)
}

type AssetLibs<'a> = (
    &'a oblikovati_assets::ProjectAssetLibrary,
    &'a oblikovati_assets::BuiltinAssetCatalog,
);

pub(crate) fn collect_part_face_meshes_with_assets(
    part: &PartDocument,
    evaluated: &EvaluatedPart,
    libraries: Option<AssetLibs<'_>>,
) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
    let (keys, slots) = (evaluated.live_body_keys()?, evaluated.live_body_slots());
    let (mut out, mut ranges) = (Vec::new(), Vec::new());
    for body in evaluated.shown_body_slots(part) {
        if let Some(entry) = collect_one_body(
            (part, evaluated, libraries),
            (&slots, &keys),
            body,
            &mut out,
        )? {
            ranges.push(entry);
        }
    }
    crate::symmetry_display::append_symmetry_mirrors(part, evaluated, &ranges, &mut out);
    Ok(out)
}

type BodyRange = (Option<String>, std::ops::Range<usize>);

fn collect_one_body(
    (part, evaluated, libs): (&PartDocument, &EvaluatedPart, Option<AssetLibs<'_>>),
    (slots, keys): (&[(oblikovati_foundation::DatumFeatureId, u32)], &[Vec<u8>]),
    body: (oblikovati_foundation::DatumFeatureId, u32),
    out: &mut Vec<WorkspaceFaceMesh>,
) -> Result<Option<BodyRange>, WorkspaceError> {
    let Ok(fid) = FeatureId::new(body.0.0) else {
        return Ok(None);
    };
    let (hex, bref, col) = body_color_lookup(part, slots, keys, body);
    let start = out.len();
    let meshes = evaluated.display_body(body, display_mesh_options())?;
    push_body_faces((part, libs), (fid, bref.as_ref(), col), meshes, out);
    Ok(Some((hex, start..out.len())))
}

fn body_color_lookup(
    part: &PartDocument,
    slots: &[(oblikovati_foundation::DatumFeatureId, u32)],
    keys: &[Vec<u8>],
    body: (oblikovati_foundation::DatumFeatureId, u32),
) -> (
    Option<String>,
    Option<oblikovati_assets::AssignmentReference>,
    Option<[f32; 4]>,
) {
    let raw = slots.iter().position(|&s| s == body).map(|i| &keys[i]);
    let hex = raw.map(|k| hex_bytes(k));
    let bref = raw.and_then(|k| assignment_ref(k));
    let col = hex
        .as_deref()
        .and_then(|h| part.collection_color_for_body(h));
    (hex, bref, col)
}

fn hex_bytes(raw: &[u8]) -> String {
    raw.iter().map(|b| format!("{b:02x}")).collect()
}

/// Resolve a body's uniform display color when the part has no per-face appearance overrides.
fn uniform_body_color(
    part: &PartDocument,
    libs: Option<AssetLibs<'_>>,
    body_ref: Option<&oblikovati_assets::AssignmentReference>,
) -> Option<Option<[f32; 4]>> {
    let has_face_overrides = part
        .assets()
        .assignments
        .face_appearances()
        .next()
        .is_some();
    (!has_face_overrides).then(|| resolve_face_color(part, libs?, body_ref?, None))
}

type BodyColorContext<'a> = (
    FeatureId,
    Option<&'a oblikovati_assets::AssignmentReference>,
    Option<[f32; 4]>,
);

fn push_body_faces(
    (part, libs): (&PartDocument, Option<AssetLibs<'_>>),
    (feature_id, body_ref, col_color): BodyColorContext<'_>,
    meshes: impl IntoIterator<Item = (oblikovati_part::NamedFaceMesh, Option<[f32; 4]>)>,
    out: &mut Vec<WorkspaceFaceMesh>,
) {
    let uniform = uniform_body_color(part, libs, body_ref);
    for (mesh, color) in meshes {
        let is_overlay = mesh.key.is_empty();
        let fallback = (!is_overlay).then_some(col_color).flatten();
        let color = match uniform {
            Some(body) => color.or(body.filter(|_| !is_overlay)).or(fallback),
            None => face_display_color(part, libs, body_ref, &mesh.key, color).or(fallback),
        };
        out.push(workspace_face_mesh(feature_id, color, is_overlay, mesh));
    }
}

fn workspace_face_mesh(
    feature_id: FeatureId,
    color: Option<[f32; 4]>,
    is_overlay: bool,
    mesh: oblikovati_part::NamedFaceMesh,
) -> WorkspaceFaceMesh {
    WorkspaceFaceMesh {
        feature_id,
        color,
        is_overlay,
        face_key: mesh.key,
        triangles: mesh.triangles,
        normals: mesh.normals,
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
            .then(|| resolve_face_color(part, libraries?, body_ref?, Some(face_key)))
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
    face_key: Option<&[u8]>,
) -> Option<[f32; 4]> {
    let face_ref = face_key.and_then(assignment_ref);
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
    let features = part.features().features();
    // The row of the coordinate system already has a row for each of its items (#4432).
    (0..features.len())
        .filter(|index| !features[*index].definition().is_ucs_item())
        .filter_map(|index| browser_item_for_feature(part, index, evaluated))
        .collect()
}

fn browser_item_for_feature(
    part: &PartDocument,
    index: usize,
    evaluated: &EvaluatedPart,
) -> Option<WorkspaceBrowserItem> {
    let feat = &part.features().features()[index];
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

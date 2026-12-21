// SPDX-License-Identifier: GPL-2.0-only
//! Browser outline, display tessellation, and `.opj` parsing helpers for [`crate::Workspace`].

use crate::{
    project::DesignProject,
    session::OpenDocument,
    types::WorkspaceError,
    workspace_desktop::{WorkspaceBrowserItem, WorkspaceFaceMesh},
};
use oblikovati_assembly::AssemblyDocument;
use oblikovati_drawing::DrawingDocument;
use oblikovati_foundation::FeatureId;
use oblikovati_part::{
    EvaluatedPart, FeatureEvaluationStatus, PartDocument, PartFeatureKind, PrismMeshOptions,
};
use std::path::Path;

const DISPLAY_CHORD_ERROR: f64 = 0.05; // tol:tessellation display linear chord deflection
const DISPLAY_ANGULAR_ERROR: f64 = 0.25; // tol:tessellation display angular deflection in radians

pub(super) fn display_mesh_options() -> PrismMeshOptions {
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
                kind: "Occurrence".into(),
                editable: false,
                suppressed: occ.suppressed,
                healthy: true,
                health_summary: String::new(),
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
                kind: "Sheet".into(),
                editable: false,
                suppressed: false,
                healthy: true,
                health_summary: String::new(),
            })
        })
        .collect()
}

pub(super) fn wrap_assembly_triangles(triangles: Vec<[[f64; 3]; 3]>) -> Vec<WorkspaceFaceMesh> {
    if triangles.is_empty() {
        return Vec::new();
    }
    let Ok(feature_id) = FeatureId::new(1) else {
        return Vec::new();
    };
    vec![WorkspaceFaceMesh {
        feature_id,
        face_key: Vec::new(),
        triangles,
        normals: Vec::new(),
    }]
}

pub(super) fn collect_part_face_meshes(
    evaluated: &EvaluatedPart,
) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
    let mut out = Vec::new();
    let mut seen_features = Vec::new();
    for (part_feat_id, _slot) in evaluated.live_body_slots() {
        if seen_features.contains(&part_feat_id) {
            continue;
        }
        seen_features.push(part_feat_id);
        append_feature_face_meshes(evaluated, part_feat_id, &mut out)?;
    }
    Ok(out)
}

pub(super) fn collect_part_sketch3d_polylines(part: &PartDocument) -> Vec<Vec<[f64; 3]>> {
    let mut out = Vec::new();
    for sketch in part
        .sketches()
        .spatial_sketches()
        .iter()
        .filter(|s| s.visible())
    {
        append_sketch3d_polylines(sketch, &mut out);
    }
    out
}

fn append_sketch3d_polylines(sketch: &oblikovati_sketch::Sketch3D, out: &mut Vec<Vec<[f64; 3]>>) {
    let lines = sketch
        .lines()
        .iter()
        .filter_map(|l| sketch.line_endpoints(l));
    out.extend(lines.map(|(a, b)| vec![a, b]));
    out.extend(sketch.circles().iter().map(|c| c.sample_points(32)));
    let arcs = sketch.arcs().iter().filter_map(|a| sketch.arc_points(a));
    out.extend(arcs.map(|(c, s, e)| vec![s, c, e]));
}

fn append_feature_face_meshes(
    evaluated: &EvaluatedPart,
    part_feat_id: oblikovati_foundation::DatumFeatureId,
    out: &mut Vec<WorkspaceFaceMesh>,
) -> Result<(), WorkspaceError> {
    let Ok(fid) = FeatureId::new(part_feat_id.0) else {
        return Ok(());
    };
    let meshes = evaluated.tessellate_body(part_feat_id, display_mesh_options())?;
    for mesh in meshes {
        out.push(WorkspaceFaceMesh {
            feature_id: fid,
            face_key: mesh.key,
            triangles: mesh.triangles,
            normals: mesh.normals,
        });
    }
    Ok(())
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
            part_browser_item(feat.id().0, feat.name(), kind, feat.suppressed(), evaluated)
        })
        .collect()
}

fn part_browser_item(
    raw_id: u64,
    name: &str,
    kind: &str,
    suppressed: bool,
    evaluated: &EvaluatedPart,
) -> Option<WorkspaceBrowserItem> {
    let id = FeatureId::new(raw_id).ok()?;
    let (healthy, health_summary) = feature_health(evaluated, raw_id);
    Some(WorkspaceBrowserItem {
        id,
        name: name.to_owned(),
        kind: kind.to_owned(),
        editable: true,
        suppressed,
        healthy,
        health_summary,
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
        FeatureEvaluationStatus::Failed(err) => (false, format!("{err:?}")),
        FeatureEvaluationStatus::ConditionFailed(err) => (false, err.to_string()),
        FeatureEvaluationStatus::Blocked { drivers } => (false, format!("blocked by {drivers:?}")),
    }
}

pub(super) fn parse_project_bytes(
    path: &Path,
    bytes: &[u8],
) -> Result<DesignProject, WorkspaceError> {
    if let Ok(project) = serde_yaml_ng::from_slice::<DesignProject>(bytes) {
        return Ok(project);
    }
    let text = std::str::from_utf8(bytes).map_err(|e| {
        WorkspaceError::Codec(format!("project {}: invalid UTF-8: {e}", path.display()))
    })?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Project");
    let root = path.parent().unwrap_or_else(|| Path::new("."));
    let name = extract_yaml_name(text).unwrap_or(stem);
    Ok(DesignProject::new(name, root.to_path_buf()))
}

fn extract_yaml_name(text: &str) -> Option<&str> {
    text.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("name:")?;
        let clean = rest.trim().trim_matches('"').trim_matches('\'');
        (!clean.is_empty()).then_some(clean)
    })
}

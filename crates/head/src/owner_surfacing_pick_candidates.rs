// SPDX-License-Identifier: GPL-2.0-only
//! Document geometry pick-candidate enumeration, candidate parsing, and GUI pick-state snapshots
//! for interactive Class-A surfacing tool sessions (M49; #4248, #4250-#4253, #4261).

use super::{PickedSurfacingInput, SurfacingCandidateKind, SurfacingToolSession};
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_model::{
    feature::{
        surfacing_feature::{SurfacingGeometryRef, SurfacingMeshKind, SurfacingOperation},
        work_geometry::WorkGeometryDefinition,
    },
    history::DocumentSnapshot,
};

/// Snapshot of pick-session metadata exposed on `GuiAdvancedSurfacingState`.
pub(crate) struct SurfacingPickUiSnapshot {
    pub pick_mode: bool,
    pub picked_labels: Vec<String>,
    pub required_picks: usize,
    pub max_picks: Option<usize>,
    pub required_label: String,
    pub can_accept: bool,
    pub candidates: Vec<(String, String)>,
}

/// Classify a `SurfacingOperation` into `Curve`, `Surface`, or `Mesh`.
pub(crate) fn classify_surfacing_operation(op: &SurfacingOperation) -> SurfacingCandidateKind {
    match op {
        SurfacingOperation::Curve3D { .. } => SurfacingCandidateKind::Curve,
        SurfacingOperation::MeshSurface { kind, .. }
            if *kind != SurfacingMeshKind::FitNurbsFromMesh =>
        {
            SurfacingCandidateKind::Mesh
        }
        _ => SurfacingCandidateKind::Surface,
    }
}

/// Classify a named feature in `snapshot` into its surfacing candidate kind.
pub(crate) fn classify_feature_name(
    snapshot: &DocumentSnapshot,
    name: &str,
) -> Option<SurfacingCandidateKind> {
    let feature = snapshot
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == name)?;
    match feature.definition() {
        WorkGeometryDefinition::Surfacing(def) => {
            Some(classify_surfacing_operation(def.operation()))
        }
        WorkGeometryDefinition::Fixed(_) => Some(SurfacingCandidateKind::WorkPlane),
        _ => None,
    }
}

/// Classify a `PickedSurfacingInput` reference against `snapshot`.
pub(crate) fn classify_pick_input(
    snapshot: &DocumentSnapshot,
    input: &PickedSurfacingInput,
) -> Option<SurfacingCandidateKind> {
    match input {
        SurfacingGeometryRef::SketchCurve { sketch, .. } => snapshot
            .sketches
            .sketches()
            .iter()
            .any(|s| s.name() == sketch)
            .then_some(SurfacingCandidateKind::Curve),
        SurfacingGeometryRef::ModelEdge { feature, .. } => {
            classify_feature_name(snapshot, feature).map(|_| SurfacingCandidateKind::Curve)
        }
        SurfacingGeometryRef::SurfaceBody { feature, .. } => {
            classify_feature_name(snapshot, feature)
        }
        SurfacingGeometryRef::WorkPlane { .. } => Some(SurfacingCandidateKind::WorkPlane),
    }
}

/// Enumerate pickable existing document geometry filtered by `allowed` candidate kinds.
pub(crate) fn available_pick_candidates(
    snapshot: &DocumentSnapshot,
    allowed: Option<&[SurfacingCandidateKind]>,
) -> Vec<(String, String)> {
    let accepts = |kind: SurfacingCandidateKind| allowed.is_none_or(|list| list.contains(&kind));
    let mut out = Vec::new();
    if accepts(SurfacingCandidateKind::Curve) {
        for sketch in snapshot.sketches.sketches() {
            let name = sketch.name();
            out.push((format!("sketch:{name}"), format!("Sketch: {name}")));
        }
    }
    for feature in snapshot.work_geometry.features() {
        let WorkGeometryDefinition::Surfacing(def) = feature.definition() else {
            continue;
        };
        let kind = classify_surfacing_operation(def.operation());
        if !accepts(kind) {
            continue;
        }
        let name = feature.name();
        let entry = match kind {
            SurfacingCandidateKind::Curve => (format!("curve:{name}"), format!("Curve: {name}")),
            SurfacingCandidateKind::Mesh => (format!("mesh:{name}"), format!("Mesh: {name}")),
            SurfacingCandidateKind::Surface => {
                (format!("surface:{name}"), format!("Surface: {name}"))
            }
            SurfacingCandidateKind::WorkPlane => {
                (format!("workplane:{name}"), format!("Plane: {name}"))
            }
        };
        out.push(entry);
    }
    out
}

/// Parse a candidate key (`sketch:`, `curve:`, `surface:`, `mesh:`, `workplane:`)
/// and validate that the referenced geometry exists in `snapshot`.
pub(super) fn parse_pick_candidate(
    snapshot: &DocumentSnapshot,
    key: &str,
) -> Result<PickedSurfacingInput, String> {
    if let Some(rest) = key.strip_prefix("sketch:") {
        let (name, entity_index) = split_indexed_key(rest);
        let Some(sk) = snapshot
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == name)
        else {
            return Err(format!(
                "add surfacing pick: sketch {name:?} not found in active document"
            ));
        };
        return Ok(SurfacingGeometryRef::SketchCurve {
            sketch: name.to_string(),
            sketch_id: Some(sk.id()),
            entity_index: Some(entity_index),
            reference_key: None,
        });
    }
    if let Some(rest) = key.strip_prefix("curve:") {
        let (name, edge_index) = split_indexed_key(rest);
        if classify_feature_name(snapshot, name) != Some(SurfacingCandidateKind::Curve) {
            return Err(format!(
                "add surfacing pick: curve feature {name:?} not found in active document"
            ));
        }
        let feature_id = snapshot
            .work_geometry
            .features()
            .iter()
            .find(|f| f.name() == name)
            .map(|f| f.id());
        return Ok(SurfacingGeometryRef::ModelEdge {
            feature: name.to_string(),
            feature_id,
            edge_index,
            reference_key: None,
        });
    }
    if let Some(rest) = key.strip_prefix("mesh:") {
        let (name, face_index) = split_indexed_key(rest);
        if classify_feature_name(snapshot, name) != Some(SurfacingCandidateKind::Mesh) {
            return Err(format!(
                "add surfacing pick: mesh feature {name:?} not found in active document"
            ));
        }
        let feature_id = snapshot
            .work_geometry
            .features()
            .iter()
            .find(|f| f.name() == name)
            .map(|f| f.id());
        return Ok(SurfacingGeometryRef::SurfaceBody {
            feature: name.to_string(),
            feature_id,
            face_index,
            reference_key: None,
        });
    }
    if let Some(rest) = key.strip_prefix("surface:") {
        let (name, face_index) = split_indexed_key(rest);
        let Some(record) = snapshot.work_geometry.features().iter().find(|f| {
            f.name() == name
                && classify_feature_name(snapshot, name) == Some(SurfacingCandidateKind::Surface)
        }) else {
            return Err(format!(
                "add surfacing pick: surface feature {name:?} not found in active document"
            ));
        };
        return Ok(SurfacingGeometryRef::SurfaceBody {
            feature: name.to_string(),
            feature_id: Some(record.id()),
            face_index,
            reference_key: None,
        });
    }
    if let Some(plane) = key.strip_prefix("workplane:") {
        let feature_id = snapshot
            .work_geometry
            .features()
            .iter()
            .find(|f| f.name() == plane)
            .map(|f| f.id());
        return Ok(SurfacingGeometryRef::WorkPlane {
            plane: plane.to_string(),
            feature_id,
        });
    }
    Err(format!("add surfacing pick: unknown candidate key {key:?}"))
}

fn split_indexed_key(rest: &str) -> (&str, usize) {
    if let Some((name, idx_str)) = rest.rsplit_once(':')
        && let Ok(idx) = idx_str.parse::<usize>()
    {
        return (name, idx);
    }
    (rest, 0)
}

fn format_pick_label(snapshot: Option<&DocumentSnapshot>, input: &PickedSurfacingInput) -> String {
    match input {
        SurfacingGeometryRef::SketchCurve {
            sketch,
            entity_index,
            ..
        } => match entity_index {
            Some(idx) if *idx > 0 => format!("Sketch: {sketch}#{idx}"),
            _ => format!("Sketch: {sketch}"),
        },
        SurfacingGeometryRef::SurfaceBody {
            feature,
            face_index,
            ..
        } => {
            let prefix = match snapshot.and_then(|s| classify_feature_name(s, feature)) {
                Some(SurfacingCandidateKind::Mesh) => "Mesh",
                Some(SurfacingCandidateKind::Curve) => "Curve",
                _ => "Surface",
            };
            if *face_index > 0 {
                format!("{prefix}: {feature}[{face_index}]")
            } else {
                format!("{prefix}: {feature}")
            }
        }
        SurfacingGeometryRef::ModelEdge {
            feature,
            edge_index,
            ..
        } => {
            if *edge_index == 0
                && snapshot.and_then(|s| classify_feature_name(s, feature))
                    == Some(SurfacingCandidateKind::Curve)
            {
                format!("Curve: {feature}")
            } else {
                format!("Edge: {feature}[{edge_index}]")
            }
        }
        SurfacingGeometryRef::WorkPlane { plane, .. } => format!("Plane: {plane}"),
    }
}

/// Build the GUI pick-session snapshot for the active surfacing tool and document.
pub(crate) fn pick_ui_snapshot(
    session: Option<&SurfacingToolSession>,
    snapshot: Option<&DocumentSnapshot>,
) -> SurfacingPickUiSnapshot {
    let Some(session) = session else {
        let candidates = snapshot
            .map(|s| available_pick_candidates(s, None))
            .unwrap_or_default();
        return SurfacingPickUiSnapshot {
            pick_mode: false,
            picked_labels: Vec::new(),
            required_picks: 0,
            max_picks: None,
            required_label: String::new(),
            can_accept: true,
            candidates,
        };
    };
    let allowed = session.accepted_next_kinds();
    let candidates = snapshot
        .map(|s| available_pick_candidates(s, Some(allowed)))
        .unwrap_or_default();
    let (required_picks, required_label) = session.required_picks();
    let picked_labels = if session.is_point_placement_curve_tool() {
        session
            .placed_points
            .iter()
            .enumerate()
            .map(|(idx, p)| format!("Point {}: ({:.2}, {:.2}, {:.2})", idx + 1, p[0], p[1], p[2]))
            .collect()
    } else {
        session
            .picked_inputs
            .iter()
            .map(|input| format_pick_label(snapshot, input))
            .collect()
    };
    SurfacingPickUiSnapshot {
        pick_mode: session.pick_mode,
        picked_labels,
        required_picks,
        max_picks: session.max_picks(),
        required_label: required_label.to_string(),
        can_accept: session.can_accept(),
        candidates,
    }
}

/// Apply `SetSurfacingPickMode`, `AddSurfacingPickCandidate`, or `ClearSurfacingPicks`.
pub(crate) fn apply_pick_action(
    session: Option<&mut SurfacingToolSession>,
    snapshot: Option<&DocumentSnapshot>,
    action: &GuiAdvancedSurfacingAction,
) -> Result<bool, String> {
    let session = session
        .ok_or_else(|| "surfacing pick action: no active surfacing tool session".to_string())?;
    match action {
        GuiAdvancedSurfacingAction::SetSurfacingPickMode(enabled) => {
            if session.pick_mode == *enabled {
                return Ok(false);
            }
            session.pick_mode = *enabled;
            Ok(true)
        }
        GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(key) => {
            let snap = snapshot
                .ok_or_else(|| "add surfacing pick: no active part document".to_string())?;
            let input = parse_pick_candidate(snap, key)?;
            session.try_add_pick(snap, input)?;
            Ok(true)
        }
        GuiAdvancedSurfacingAction::ClearSurfacingPicks => {
            if session.picked_inputs.is_empty() && session.placed_points.is_empty() {
                return Ok(false);
            }
            session.clear_picks();
            Ok(true)
        }
        _ => Ok(false),
    }
}

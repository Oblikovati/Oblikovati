// SPDX-License-Identifier: GPL-2.0-only
//! Document geometry pick-candidate enumeration, candidate parsing, and GUI pick-state snapshots
//! for interactive Class-A surfacing tool sessions (M49 Product Fix 6; #4251-#4253, #4261).

use super::{PickedSurfacingInput, SurfacingToolSession};
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_model::{
    feature::{surfacing_feature::SurfacingGeometryRef, work_geometry::WorkGeometryDefinition},
    history::DocumentSnapshot,
};

/// Snapshot of pick-session metadata exposed on `GuiAdvancedSurfacingState`.
pub(crate) struct SurfacingPickUiSnapshot {
    pub pick_mode: bool,
    pub picked_labels: Vec<String>,
    pub required_picks: usize,
    pub required_label: String,
    pub can_accept: bool,
    pub candidates: Vec<(String, String)>,
}

/// Enumerate pickable existing sketches and surfacing features in `snapshot`.
pub(crate) fn available_pick_candidates(snapshot: &DocumentSnapshot) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for sketch in snapshot.sketches.sketches() {
        let name = sketch.name();
        out.push((format!("sketch:{name}"), format!("Sketch: {name}")));
    }
    for feature in snapshot.work_geometry.features() {
        if matches!(feature.definition(), WorkGeometryDefinition::Surfacing(_)) {
            let name = feature.name();
            out.push((format!("surface:{name}"), format!("Surface: {name}")));
        }
    }
    out
}

/// Parse a candidate key (`sketch:<name>[:<idx>]`, `surface:<name>[:<face>]`, `workplane:<name>`)
/// and validate that the referenced geometry exists in `snapshot`.
pub(super) fn parse_pick_candidate(
    snapshot: &DocumentSnapshot,
    key: &str,
) -> Result<PickedSurfacingInput, String> {
    if let Some(rest) = key.strip_prefix("sketch:") {
        let (name, entity_index) = split_indexed_key(rest);
        if !snapshot
            .sketches
            .sketches()
            .iter()
            .any(|s| s.name() == name)
        {
            return Err(format!(
                "add surfacing pick: sketch {name:?} not found in active document"
            ));
        }
        return Ok(SurfacingGeometryRef::SketchCurve {
            sketch: name.to_string(),
            entity_index: Some(entity_index),
        });
    }
    if let Some(rest) = key.strip_prefix("surface:") {
        let (name, face_index) = split_indexed_key(rest);
        let exists = snapshot.work_geometry.features().iter().any(|f| {
            f.name() == name && matches!(f.definition(), WorkGeometryDefinition::Surfacing(_))
        });
        if !exists {
            return Err(format!(
                "add surfacing pick: surface feature {name:?} not found in active document"
            ));
        }
        return Ok(SurfacingGeometryRef::SurfaceBody {
            feature: name.to_string(),
            face_index,
        });
    }
    if let Some(plane) = key.strip_prefix("workplane:") {
        return Ok(SurfacingGeometryRef::WorkPlane {
            plane: plane.to_string(),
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

fn format_pick_label(input: &PickedSurfacingInput) -> String {
    match input {
        SurfacingGeometryRef::SketchCurve {
            sketch,
            entity_index,
        } => match entity_index {
            Some(idx) if *idx > 0 => format!("Sketch: {sketch}#{idx}"),
            _ => format!("Sketch: {sketch}"),
        },
        SurfacingGeometryRef::SurfaceBody {
            feature,
            face_index,
        } => {
            if *face_index > 0 {
                format!("Surface: {feature}[{face_index}]")
            } else {
                format!("Surface: {feature}")
            }
        }
        SurfacingGeometryRef::ModelEdge {
            feature,
            edge_index,
        } => format!("Edge: {feature}[{edge_index}]"),
        SurfacingGeometryRef::WorkPlane { plane } => format!("Plane: {plane}"),
    }
}

/// Build the GUI pick-session snapshot for the active surfacing tool and document.
pub(crate) fn pick_ui_snapshot(
    session: Option<&SurfacingToolSession>,
    snapshot: Option<&DocumentSnapshot>,
) -> SurfacingPickUiSnapshot {
    let candidates = snapshot.map(available_pick_candidates).unwrap_or_default();
    let Some(session) = session else {
        return SurfacingPickUiSnapshot {
            pick_mode: false,
            picked_labels: Vec::new(),
            required_picks: 0,
            required_label: String::new(),
            can_accept: true,
            candidates,
        };
    };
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
            .map(format_pick_label)
            .collect()
    };
    SurfacingPickUiSnapshot {
        pick_mode: session.pick_mode,
        picked_labels,
        required_picks,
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
            session.add_pick(input);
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

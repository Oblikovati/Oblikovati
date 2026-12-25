// SPDX-License-Identifier: GPL-2.0-only
//! Atomic 3D Sketch REPL tool commit and batch panel commit helpers on [`Workspace`].

use crate::{
    host::sketch3d::commit_sketch3d_batch, types::WorkspaceError, workspace::Workspace,
    workspace_sketch_commit::sketch_error, workspace_state::WorkspaceState,
};
use oblikovati_api::{
    types::{
        SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_CIRCLE, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE,
        SKETCH3_D_ENTITY_LINE, SKETCH3_D_ENTITY_POINT, SKETCH3_D_ENTITY_SPLINE,
    },
    wire::{AddSketch3DEntityArgs, METHOD_SKETCH3_D_ADD_ENTITY},
};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;
use std::collections::{BTreeMap, BTreeSet};

// tol:numerical — minimum positive radius accepted for REPL 3D Circle creation.
const CIRCLE_RADIUS_MIN_TOL: f64 = 1e-9;

impl<F: DocumentFiles> Workspace<F> {
    /// Atomically ensure an active 3D sketch and execute one or more `sketch3d.*` wire commands
    /// in a single `edit_part` transaction (one Undo entry on success, zero mutations on failure).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let _ = ws.commit_sketch3d_batch("3D Sketch Commit", false, |_| Ok(Vec::new()));
    /// ```
    pub fn commit_sketch3d_batch<B>(
        &mut self,
        label: &str,
        needs_host_context: bool,
        build_commands: B,
    ) -> Result<Vec<Vec<u8>>, WorkspaceError>
    where
        B: FnOnce(i64) -> Result<Vec<(String, Vec<u8>)>, WorkspaceError>,
    {
        let doc_id = self.state.active_document_id().ok_or_else(|| {
            WorkspaceError::Invalid(format!("{label}: no active document (expected a Part)"))
        })?;
        commit_sketch3d_batch(
            &mut self.state,
            doc_id,
            label,
            needs_host_context,
            build_commands,
        )
    }

    /// Remove relations of the open 3D sketch by identity, as one Undo entry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.remove_spatial_relations(&[7].into()).is_err());
    /// ```
    pub fn remove_spatial_relations(
        &mut self,
        relations: &BTreeSet<u64>,
    ) -> Result<usize, WorkspaceError> {
        let document = self.state.active_document_id().ok_or_else(|| {
            let refused = format!("relations {relations:?}: expected an active part document");
            WorkspaceError::Invalid(refused)
        })?;
        let label = "Delete 3D Sketch Constraints";
        let edited = self.state.edit_part(document, label, |part| {
            part.edit_sketches(|sketches, allocator, _| {
                let removed = sketches.remove_spatial_relations(relations, allocator);
                removed.map_err(sketch_error)
            })
        });
        Ok(edited?.0)
    }
}

pub(crate) fn resolve_enabled_command_id(
    state: &WorkspaceState,
    command_id: &str,
) -> Result<String, WorkspaceError> {
    let Some(desc) = state.catalog().resolve_id_or_alias(command_id) else {
        return Ok(command_id.to_owned());
    };
    let blocked =
        desc.id.starts_with("Sketch3D.") && !desc.is_enabled_for(&state.catalog().catalog_state());
    if blocked {
        return Err(WorkspaceError::Invalid(format!(
            "command {} is disabled in the current document/environment",
            desc.id
        )));
    }
    Ok(desc.id.clone())
}

pub(crate) fn commit_sketch3d_repl_tool(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    command_id: &str,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let points = parse_repl_points(command_id, values)?;
    let flags = repl_entity_flags(values);
    let label = format!("Create {}", spec.title);
    if command_id == "Sketch3D.Circle" {
        let radius_expr = parse_repl_radius_expr(command_id, values)?;
        let axis = points
            .get(1)
            .map(|n| n.to_vec())
            .or_else(|| repl_plane_axis(values));
        commit_circle3d_repl(state, doc_id, &label, points[0], axis, radius_expr, flags.0)?;
        return Ok(format!("Committed {}", spec.title));
    }
    let entity_kind = entity_kind_for_sketch3d_command(command_id)?;
    let _ = commit_sketch3d_batch(state, doc_id, &label, false, |sid| {
        encode_entity_cmd(sid, entity_kind, points, None, String::new(), flags)
    })?;
    Ok(format!("Committed {}", spec.title))
}

fn commit_circle3d_repl(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    label: &str,
    center: [f64; 3],
    axis: Option<Vec<f64>>,
    radius_expr: String,
    construction: bool,
) -> Result<(), WorkspaceError> {
    let kind = SKETCH3_D_ENTITY_CIRCLE.0.as_ref();
    let _ = commit_sketch3d_batch(state, doc_id, label, false, |sid| {
        encode_entity_cmd(
            sid,
            kind,
            vec![center],
            axis,
            radius_expr,
            (construction, false),
        )
    })?;
    Ok(())
}

fn encode_entity_cmd(
    sid: i64,
    entity_kind: &str,
    points: Vec<[f64; 3]>,
    axis: Option<Vec<f64>>,
    radius: String,
    (construction, closed): (bool, bool),
) -> Result<Vec<(String, Vec<u8>)>, WorkspaceError> {
    let args = AddSketch3DEntityArgs {
        sketch_index: sid,
        kind: entity_kind.into(),
        points: Some(points.into_iter().map(|p| Some(p.to_vec())).collect()),
        radius,
        axis,
        construction,
        closed,
        ..Default::default()
    };
    let payload = serde_json::to_vec(&args).map_err(|e| WorkspaceError::Codec(e.to_string()))?;
    Ok(vec![(METHOD_SKETCH3_D_ADD_ENTITY.to_owned(), payload)])
}

fn repl_entity_flags(values: &BTreeMap<String, PanelValue>) -> (bool, bool) {
    let construction = matches!(values.get("construction"), Some(PanelValue::Toggle(true)));
    let closed = matches!(values.get("closed"), Some(PanelValue::Toggle(true)));
    (construction, closed)
}

fn repl_plane_axis(values: &BTreeMap<String, PanelValue>) -> Option<Vec<f64>> {
    let raw = match values.get("plane") {
        Some(PanelValue::Choice(s) | PanelValue::Text(s)) => s.trim(),
        _ => return None,
    };
    match raw.to_ascii_uppercase().as_str() {
        "YZ" => Some(vec![1.0, 0.0, 0.0]),
        "XZ" => Some(vec![0.0, 1.0, 0.0]),
        "XY" => Some(vec![0.0, 0.0, 1.0]),
        _ => None,
    }
}

fn parse_repl_radius_expr(
    command_id: &str,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let raw = match values.get("radius") {
        Some(PanelValue::Expression(s) | PanelValue::Text(s)) => s.trim(),
        other => {
            let msg = format!("{command_id}: missing radius {other:?} (expected positive length)");
            return Err(WorkspaceError::Invalid(msg));
        }
    };
    if raw.is_empty() {
        return Err(WorkspaceError::Invalid(format!(
            "{command_id}: empty radius {raw:?} (expected finite > 0)"
        )));
    }
    if let Ok(val) = raw.parse::<f64>() {
        if !val.is_finite() || val <= CIRCLE_RADIUS_MIN_TOL {
            return Err(WorkspaceError::Invalid(format!(
                "{command_id}: invalid radius {raw:?} (expected finite > 0)"
            )));
        }
        return Ok(format!("{val} cm"));
    }
    Ok(raw.to_owned())
}

fn entity_kind_for_sketch3d_command(command_id: &str) -> Result<&'static str, WorkspaceError> {
    match command_id {
        "Sketch3D.Point" => Ok(SKETCH3_D_ENTITY_POINT.0.as_ref()),
        "Sketch3D.Line" => Ok(SKETCH3_D_ENTITY_LINE.0.as_ref()),
        "Sketch3D.Arc" => Ok(SKETCH3_D_ENTITY_ARC.0.as_ref()),
        "Sketch3D.Spline" => Ok(SKETCH3_D_ENTITY_SPLINE.0.as_ref()),
        "Sketch3D.ControlPointSpline" => Ok(SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref()),
        other => Err(WorkspaceError::Invalid(format!(
            "3D Sketch REPL commit: command {other:?} is not a point-based entity command \
             (expected Sketch3D.Point|Line|Arc|Spline|ControlPointSpline)"
        ))),
    }
}

fn parse_repl_points(
    command_id: &str,
    values: &BTreeMap<String, PanelValue>,
) -> Result<Vec<[f64; 3]>, WorkspaceError> {
    let raw = match values.get("points") {
        Some(PanelValue::Text(text)) => text.trim(),
        other => {
            return Err(WorkspaceError::Invalid(format!(
                "{command_id}: invalid points payload {other:?} (expected semicolon-delimited x,y,z)"
            )));
        }
    };
    if raw.is_empty() {
        return Err(WorkspaceError::Invalid(format!(
            "{command_id}: empty points payload {raw:?} (expected >= 1 x,y,z point)"
        )));
    }
    raw.split(';')
        .map(|entry| parse_repl_point(command_id, entry))
        .collect()
}

fn parse_repl_point(command_id: &str, entry: &str) -> Result<[f64; 3], WorkspaceError> {
    let parts: Vec<&str> = entry.split(',').map(str::trim).collect();
    if parts.len() != 3 {
        return Err(WorkspaceError::Invalid(format!(
            "{command_id}: invalid 3D point {entry:?} (expected x,y,z)"
        )));
    }
    let mut coords = [0.0_f64; 3];
    for (idx, part) in parts.iter().enumerate() {
        let err = || {
            WorkspaceError::Invalid(format!(
                "{command_id}: invalid coordinate {part:?} in {entry:?} (expected finite number)"
            ))
        };
        let val = part.parse::<f64>().map_err(|_| err())?;
        if !val.is_finite() {
            return Err(err());
        }
        coords[idx] = val;
    }
    Ok(coords)
}

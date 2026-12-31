// SPDX-License-Identifier: GPL-2.0-only
//! Atomic 3D Sketch REPL tool commit and batch panel commit helpers on [`Workspace`].

use crate::{
    host::sketch3d::commit_sketch3d_batch, types::WorkspaceError, workspace::Workspace,
    workspace_sketch_commit::sketch_error, workspace_state::WorkspaceState,
};
use oblikovati_api::{
    types::{
        SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_CIRCLE, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE,
        SKETCH3_D_ENTITY_LINE, SKETCH3_D_ENTITY_POINT, SKETCH3_D_ENTITY_SPLINE, SketchEntityFormat,
    },
    wire::{AddSketch3DEntityArgs, METHOD_SKETCH3_D_ADD_ENTITY},
};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_sketch::{DocumentSketches, SketchEntityId, SketchError};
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

    /// Delete points, curves, and dimensions of the open 3D sketch, as one Undo entry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.delete_spatial_entities(&[7].into()).is_err());
    /// ```
    pub fn delete_spatial_entities(&mut self, ids: &BTreeSet<u64>) -> Result<(), WorkspaceError> {
        let document = self.state.active_document_id().ok_or_else(|| {
            let refused = format!("entities {ids:?}: expected an active part document");
            WorkspaceError::Invalid(refused)
        })?;
        let edited = self
            .state
            .edit_part(document, "Delete 3D Sketch Entities", |part| {
                part.edit_sketches(|sketches, _, _| {
                    sketches.delete_spatial_entities(ids).map_err(sketch_error)
                })
            });
        edited.map(|_| ())
    }

    /// Free a curve of the open 3D sketch from its source, as one Undo entry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.break_spatial_link(7).is_err(), "no part is open");
    /// ```
    pub fn break_spatial_link(&mut self, id: u64) -> Result<(), WorkspaceError> {
        self.edit_spatial("Break Link", |sketches| sketches.break_spatial_link(id))
    }

    /// Close a curve on a face to a ring, or open a ring, as one Undo entry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.switch_spatial_ring(7).is_err(), "no part is open");
    /// ```
    pub fn switch_spatial_ring(&mut self, id: u64) -> Result<(), WorkspaceError> {
        self.edit_spatial("Close Spline", |sketches| sketches.switch_spatial_ring(id))
    }

    /// The format of each of these curves of the open 3D sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.spatial_curve_formats(&[7]).is_empty(), "no part is open");
    /// ```
    pub fn spatial_curve_formats(&self, curves: &[u64]) -> Vec<SketchEntityFormat> {
        let part = self.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches().spatial_sketches());
        let open = sketches.and_then(|all| all.iter().find(|it| it.editing()));
        let Some(open) = open else {
            return Vec::new();
        };
        let format = |id: &u64| open.curve_format(SketchEntityId(*id)).cloned();
        curves
            .iter()
            .map(|id| format(id).unwrap_or_default())
            .collect()
    }

    /// Change the format of curves of the open 3D sketch, as one Undo entry.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let thick = ws.format_spatial_curves(&[7], |format| format.line_weight = 0.5);
    /// assert!(thick.is_err(), "no part is open");
    /// ```
    pub fn format_spatial_curves(
        &mut self,
        curves: &[u64],
        change: impl Fn(&mut SketchEntityFormat),
    ) -> Result<(), WorkspaceError> {
        self.edit_spatial("Geometry Properties", |sketches| {
            sketches.format_spatial_curves(curves, change)
        })
    }

    fn edit_spatial(
        &mut self,
        label: &str,
        change: impl FnOnce(&mut DocumentSketches) -> Result<(), SketchError>,
    ) -> Result<(), WorkspaceError> {
        let document = self.picked_part()?;
        let edited = self.state.edit_part(document, label, |part| {
            part.edit_sketches(|sketches, _, _| change(sketches).map_err(sketch_error))
        });
        edited.map(|_| ())
    }

    /// Mirror points and curves of the open 3D sketch across a plane, as one Undo entry. The
    /// plane is an item that a click selects: an origin plane, a work plane, or a planar face.
    /// The reply has the new points and curves.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let refused = ws.mirror_spatial_entities(&[7].into(), "origin/plane/yz");
    /// assert!(refused.is_err(), "no part is open");
    /// ```
    pub fn mirror_spatial_entities(
        &mut self,
        ids: &BTreeSet<u64>,
        plane: &str,
    ) -> Result<Vec<u64>, WorkspaceError> {
        let document = self.picked_part()?;
        let [origin, x_axis, y_axis] = self.item_axes(plane)?;
        let plane = [origin, Vec3::cross(x_axis, y_axis)];
        let edited = self.state.edit_part(document, "3D Mirror", |part| {
            part.edit_sketches(|sketches, allocator, _| {
                let created = sketches.mirror_spatial_entities(ids, plane, allocator);
                created.map_err(sketch_error)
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
    let info = (label.as_str(), command_id);
    if command_id == "Sketch3D.Circle" {
        let args = (points.as_slice(), values, flags.0);
        commit_circle3d_from_values(state, doc_id, info, args)?;
    } else {
        commit_point_entity_repl(state, doc_id, info, points, flags)?;
    }
    Ok(format!("Committed {}", spec.title))
}

fn commit_point_entity_repl(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    (label, command_id): (&str, &str),
    points: Vec<[f64; 3]>,
    flags: (bool, bool),
) -> Result<(), WorkspaceError> {
    let kind = entity_kind_for_sketch3d_command(command_id)?;
    let _ = commit_sketch3d_batch(state, doc_id, label, false, |sid| {
        encode_entity_cmd((sid, kind), points, (None, String::new()), flags)
    })?;
    Ok(())
}

fn commit_circle3d_from_values(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    (label, command_id): (&str, &str),
    (points, values, construction): (&[[f64; 3]], &BTreeMap<String, PanelValue>, bool),
) -> Result<(), WorkspaceError> {
    let radius_expr = parse_repl_radius_expr(command_id, values)?;
    let axis = points
        .get(1)
        .map(|n| n.to_vec())
        .or_else(|| repl_plane_axis(values));
    commit_circle3d_repl(
        state,
        doc_id,
        label,
        (points[0], axis, radius_expr),
        construction,
    )
}

fn commit_circle3d_repl(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    label: &str,
    (center, axis, radius_expr): ([f64; 3], Option<Vec<f64>>, String),
    construction: bool,
) -> Result<(), WorkspaceError> {
    let kind = SKETCH3_D_ENTITY_CIRCLE.0.as_ref();
    let _ = commit_sketch3d_batch(state, doc_id, label, false, |sid| {
        encode_entity_cmd(
            (sid, kind),
            vec![center],
            (axis, radius_expr),
            (construction, false),
        )
    })?;
    Ok(())
}

fn encode_entity_cmd(
    (sid, entity_kind): (i64, &str),
    points: Vec<[f64; 3]>,
    (axis, radius): (Option<Vec<f64>>, String),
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
            return Err(WorkspaceError::Invalid(format!(
                "{command_id}: missing radius {other:?} (expected positive length)"
            )));
        }
    };
    validate_repl_radius_text(command_id, raw)
}

fn validate_repl_radius_text(command_id: &str, raw: &str) -> Result<String, WorkspaceError> {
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
        Some(PanelValue::Text(text)) if !text.trim().is_empty() => text.trim(),
        other => {
            return Err(WorkspaceError::Invalid(format!(
                "{command_id}: invalid points payload {other:?} (expected semicolon-delimited x,y,z)"
            )));
        }
    };
    raw.split(';')
        .map(|entry| parse_repl_point(command_id, entry))
        .collect()
}

fn parse_repl_point(command_id: &str, entry: &str) -> Result<[f64; 3], WorkspaceError> {
    let parts: Vec<&str> = entry.split(',').map(str::trim).collect();
    let [x, y, z] = parts.as_slice() else {
        return Err(WorkspaceError::Invalid(format!(
            "{command_id}: invalid 3D point {entry:?} (expected x,y,z)"
        )));
    };
    Ok([
        parse_repl_coord(command_id, entry, x)?,
        parse_repl_coord(command_id, entry, y)?,
        parse_repl_coord(command_id, entry, z)?,
    ])
}

fn parse_repl_coord(command_id: &str, entry: &str, part: &str) -> Result<f64, WorkspaceError> {
    part.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "{command_id}: invalid coordinate {part:?} in {entry:?} (expected finite number)"
            ))
        })
}

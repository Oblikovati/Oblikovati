// SPDX-License-Identifier: GPL-2.0-only
//! Named planar-face and wrapped cylindrical-face `sketch.create` placement routing (#4187, #4189).

use super::sketch::sketch_err;
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{
    Error,
    wire::{CreateSketchArgs, CreateSketchResult},
};
use oblikovati_foundation::{DocumentId, DomainError, WorkPlaneFaceReference};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketchId, Sketch2D};

/// Handle `plane = "wrapped:<hex-key>[@<seam-rad>]"` or `"face:<hex-key>[@<seam-rad>]"`.
/// Returns `Ok(None)` when `args.plane` specifies an origin or work-plane sketch.
pub(super) fn try_create_face_sketch(
    ws: &mut WorkspaceState,
    id: DocumentId,
    args: &CreateSketchArgs,
) -> Result<Option<CreateSketchResult>, Error> {
    let Some((require_cylinder, key, seam_angle)) = parse_face_plane(&args.plane)? else {
        return Ok(None);
    };
    let is_cylinder = check_face_cylindrical(ws, id, &key, seam_angle, require_cylinder)?;
    let face_ref = WorkPlaneFaceReference::new(key).map_err(Error)?;
    let sketch_index = commit_face_sketch(ws, id, face_ref, is_cylinder, seam_angle)?;
    Ok(Some(CreateSketchResult {
        sketch_index,
        plane: face_plane_label(is_cylinder).into(),
    }))
}

fn face_plane_label(is_cylinder: bool) -> &'static str {
    if is_cylinder {
        "wrapped-cylinder"
    } else {
        "face"
    }
}

fn commit_face_sketch(
    ws: &mut WorkspaceState,
    id: DocumentId,
    face_ref: WorkPlaneFaceReference,
    is_cylinder: bool,
    seam_angle: f64,
) -> Result<i64, Error> {
    let (sketch_index, _) = ws
        .edit_part(id, "Create Sketch", |doc| {
            let sketch = add_face_or_wrapped_sketch(doc, face_ref, is_cylinder, seam_angle)?;
            doc.sketches().wire_index(sketch).map_err(sketch_err)
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok(sketch_index)
}

fn check_face_cylindrical(
    ws: &mut WorkspaceState,
    id: DocumentId,
    key: &[u8],
    seam_angle: f64,
    require_cylinder: bool,
) -> Result<bool, Error> {
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let is_cylinder = evaluated
        .is_cylindrical_face(key, seam_angle)
        .map_err(|e| Error(e.to_string()))?;
    if require_cylinder && !is_cylinder {
        return Err(Error(
            "sketch.create wrapped plane: expected a cylindrical lateral face".into(),
        ));
    }
    Ok(is_cylinder)
}

fn add_face_or_wrapped_sketch(
    doc: &mut PartDocument,
    face_ref: WorkPlaneFaceReference,
    is_cylinder: bool,
    seam_angle: f64,
) -> Result<DocumentSketchId, DomainError> {
    let name = format!("Sketch{}", doc.sketches().sketches().len() + 1);
    if is_cylinder {
        return doc.add_wrapped_cylinder_sketch(&name, face_ref, seam_angle, Sketch2D::default());
    }
    doc.add_sketch_on_face(&name, face_ref, Sketch2D::default())
}

fn parse_face_plane(raw: &str) -> Result<Option<(bool, Vec<u8>, f64)>, Error> {
    let trimmed = raw.trim();
    let (require_cylinder, rest) = if let Some(rest) = trimmed.strip_prefix("wrapped:") {
        (true, rest)
    } else if let Some(rest) = trimmed.strip_prefix("face:") {
        (false, rest)
    } else {
        return Ok(None);
    };
    let (hex_key, seam_angle) = split_seam_angle(rest)?;
    let key = decode_hex_key(hex_key)?;
    Ok(Some((require_cylinder, key, seam_angle)))
}

fn split_seam_angle(rest: &str) -> Result<(&str, f64), Error> {
    let Some((hex_part, angle_part)) = rest.split_once('@') else {
        return Ok((rest.trim(), 0.0));
    };
    let angle: f64 = angle_part.trim().parse().map_err(|_| {
        Error(format!(
            "sketch.create seam angle {angle_part:?}: expected finite radian number"
        ))
    })?;
    if !angle.is_finite() {
        return Err(Error(format!(
            "sketch.create seam angle {angle}: expected finite radian number"
        )));
    }
    Ok((hex_part.trim(), angle))
}

pub(super) fn decode_hex_key(hex: &str) -> Result<Vec<u8>, Error> {
    if hex.is_empty() || !hex.len().is_multiple_of(2) {
        return Err(Error(
            sketch_err(format!("hex face key {hex:?}: expected non-empty even hex")).to_string(),
        ));
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&hex[i..i + 2], 16)
                .map_err(|e| Error(format!("hex face key {hex:?}: {e}")))
        })
        .collect()
}

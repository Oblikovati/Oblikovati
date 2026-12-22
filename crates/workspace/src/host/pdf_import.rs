// SPDX-License-Identifier: GPL-2.0-only
//! `import.pdf`: straight path segments of uncompressed PDF page content as a new 2D sketch.

use super::{decode_wire_arguments, documents::active_id, encode_wire_reply};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{Document, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};

/// The default PDF user-space unit is 1/72 inch.
const CM_PER_PDF_UNIT: f64 = 2.54 / 72.0;

type Segment = [[f64; 2]; 2];

pub(super) fn import_pdf(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ImportPDFArgs = decode_wire_arguments(METHOD_IMPORT_PDF, request)?;
    let raw = read_pdf(args.path.trim())?;
    let plane = sketch_plane(&args.plane)?;
    let segments = path_segments(&raw);
    if segments.is_empty() {
        return Err(Error(format!(
            "import.pdf: file {:?}: expected straight paths in uncompressed page content; compressed content and curves are not supported yet",
            args.path
        )));
    }
    let id = active_id(ws)?;
    let (count, _) = ws
        .edit_part(id, "Import PDF", |doc| add_sketch(doc, plane, &segments))
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&ImportPDFResult {
        is3_d: false,
        entity_count: count as i64,
        warnings: None,
    })
}

fn read_pdf(path: &str) -> Result<Vec<u8>, Error> {
    let raw = std::fs::read(path)
        .map_err(|cause| Error(format!("import.pdf: reading {path:?}: {cause}")))?;
    if !raw.starts_with(b"%PDF") {
        return Err(Error(format!(
            "import.pdf: file {path:?}: expected a PDF document that starts with %PDF"
        )));
    }
    Ok(raw)
}

fn sketch_plane(raw: &str) -> Result<SketchPlane, Error> {
    match raw.trim().to_ascii_uppercase().as_str() {
        "" | "XY" | "XY PLANE" => Ok(SketchPlane::xy()),
        "XZ" | "XZ PLANE" => Ok(SketchPlane::xz()),
        "YZ" | "YZ PLANE" => Ok(SketchPlane::yz()),
        other => Err(Error(format!(
            "import.pdf: plane {other:?}: expected XY, XZ, or YZ"
        ))),
    }
}

/// Read the `x y m` and `x y l` path operators, and convert the points to cm.
fn path_segments(raw: &[u8]) -> Vec<Segment> {
    let text = String::from_utf8_lossy(raw);
    let mut segments = Vec::new();
    let mut current: Option<[f64; 2]> = None;
    for (point, operator) in text.lines().filter_map(path_operator) {
        if let ("l", Some(start)) = (operator, current) {
            segments.push([start, point]);
        }
        current = Some(point);
    }
    segments
}

fn path_operator(line: &str) -> Option<([f64; 2], &str)> {
    let mut words = line.split_whitespace();
    let x: f64 = words.next()?.parse().ok()?;
    let y: f64 = words.next()?.parse().ok()?;
    let operator = words.next().filter(|word| ["m", "l"].contains(word))?;
    Some(([x * CM_PER_PDF_UNIT, y * CM_PER_PDF_UNIT], operator))
}

fn add_sketch(
    doc: &mut PartDocument,
    plane: SketchPlane,
    segments: &[Segment],
) -> Result<usize, DomainError> {
    let mut geometry = Sketch2D::default();
    for segment in segments {
        add_line(doc, &mut geometry, segment)?;
    }
    let name = format!("Sketch{}", doc.sketches().sketches().len() + 1);
    doc.add_sketch(&name, plane, geometry)?;
    Ok(segments.len())
}

fn add_line(
    doc: &mut PartDocument,
    geometry: &mut Sketch2D,
    segment: &Segment,
) -> Result<(), DomainError> {
    let mut points = [SketchEntityId(0); 2];
    for (slot, &position) in points.iter_mut().zip(segment) {
        *slot = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
        let added = geometry.add_point(*slot, position);
        added.map_err(|cause| import_error(segment, &cause))?;
    }
    let line = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
    let added = geometry.add_line(line, points);
    added.map_err(|cause| import_error(segment, &cause))
}

fn import_error(segment: &Segment, cause: &dyn std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("PDF path segment {segment:?} cm"),
        expected: cause.to_string(),
    }
}

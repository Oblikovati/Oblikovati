// SPDX-License-Identifier: GPL-2.0-only
//! Client application registry, HUD options, assembly interference, and 2D CAD exchange handlers.

use super::{decode_wire_arguments, documents::active_id, encode_wire_reply, ok_reply};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{Error, types::Point, wire::*};
use oblikovati_assembly::AssemblyOccurrenceRecipe;
use oblikovati_foundation::{Document, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use std::fmt::Write as _;

// tol:geometric — minimum AABB overlap axis span (cm) counted as a non-zero interference volume.
const MIN_OVERLAP_SPAN_CM: f64 = 1.0e-9;

pub(super) const METHODS: &[&str] = &[
    METHOD_CLIENT_APPS_LIST,
    METHOD_CLIENT_APPS_REGISTER,
    METHOD_CLIENT_APPS_UNREGISTER,
    METHOD_APPLICATION_GET_HUD_OPTIONS,
    METHOD_APPLICATION_SET_HUD_OPTIONS,
    METHOD_INTERFERENCE_ANALYZE,
    METHOD_IMPORT_DWG,
    METHOD_IMPORT_DXF,
    METHOD_IMPORT_PDF,
    METHOD_EXPORT_DXF,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_CLIENT_APPS_LIST => client_list(ws),
        METHOD_CLIENT_APPS_REGISTER => client_register(ws, request),
        METHOD_CLIENT_APPS_UNREGISTER => client_unregister(ws, request),
        METHOD_APPLICATION_GET_HUD_OPTIONS => encode_wire_reply(&ws.host_ext.hud_options),
        METHOD_APPLICATION_SET_HUD_OPTIONS => set_hud_options(ws, request),
        METHOD_INTERFERENCE_ANALYZE => interference_analyze(ws, request),
        METHOD_IMPORT_DWG => import_dwg(ws, request),
        METHOD_IMPORT_DXF => import_dxf(ws, request),
        METHOD_IMPORT_PDF => import_pdf(ws, request),
        METHOD_EXPORT_DXF => export_dxf(ws, request),
        _ => return None,
    })
}

fn client_list(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    encode_wire_reply(&ListClientApplicationsResult {
        clients: Some(ws.host_ext.clients.clone()),
    })
}

fn client_register(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RegisterClientApplicationArgs =
        decode_wire_arguments(METHOD_CLIENT_APPS_REGISTER, request)?;
    let name = args.name.trim();
    if name.is_empty() {
        return Err(Error("clientApps.register: name must not be empty".into()));
    }
    let id = ws.host_ext.next_client_id;
    ws.host_ext.next_client_id += 1;
    ws.host_ext.clients.push(ClientApplicationInfo {
        id,
        name: name.to_owned(),
    });
    encode_wire_reply(&RegisterClientApplicationResult { id })
}

fn client_unregister(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: UnregisterClientApplicationArgs =
        decode_wire_arguments(METHOD_CLIENT_APPS_UNREGISTER, request)?;
    let before = ws.host_ext.clients.len();
    ws.host_ext.clients.retain(|c| c.id != args.id);
    if ws.host_ext.clients.len() == before {
        return Err(Error(format!(
            "clientApps.unregister: client {} is not registered",
            args.id
        )));
    }
    ok_reply()
}

fn set_hud_options(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let view: HeadsUpDisplayOptionsView =
        decode_wire_arguments(METHOD_APPLICATION_SET_HUD_OPTIONS, request)?;
    ws.host_ext.hud_options = view.clone();
    encode_wire_reply(&view)
}

fn interference_analyze(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AnalyzeInterferenceArgs =
        decode_wire_arguments(METHOD_INTERFERENCE_ANALYZE, request)?;
    let id = active_id(ws)?;
    let asm = ws
        .document(id)
        .and_then(OpenDocument::as_assembly)
        .ok_or_else(|| Error("interference.analyze: active document is not an assembly".into()))?;
    let selected = select_occurrences(asm.document().occurrences(), args.occurrences.as_deref())?;
    let (results, total_volume) = compute_overlaps(&selected);
    encode_wire_reply(&InterferenceResultsResult {
        results: Some(results),
        total_volume,
    })
}

fn select_occurrences<'a>(
    all: &'a [AssemblyOccurrenceRecipe],
    requested: Option<&[u64]>,
) -> Result<Vec<&'a AssemblyOccurrenceRecipe>, Error> {
    let ids = requested.unwrap_or_default();
    if ids.is_empty() {
        return Ok(all.iter().filter(|o| !o.suppressed && !o.hidden).collect());
    }
    let mut out = Vec::with_capacity(ids.len());
    for &req in ids {
        let occ = all
            .iter()
            .find(|o| o.session_id == req)
            .ok_or_else(|| Error(format!("interference.analyze: unknown occurrence id {req}")))?;
        if !occ.suppressed && !occ.hidden {
            out.push(occ);
        }
    }
    Ok(out)
}

fn compute_overlaps(selected: &[&AssemblyOccurrenceRecipe]) -> (Vec<InterferenceResultInfo>, f64) {
    let mut results = Vec::new();
    let mut total_volume = 0.0;
    for (i, a) in selected.iter().enumerate() {
        let box_a = occurrence_box(a);
        for b in selected.iter().skip(i + 1) {
            if let Some((volume, center)) = overlap_box(box_a, occurrence_box(b)) {
                total_volume += volume;
                results.push(InterferenceResultInfo {
                    occurrence_a: a.session_id,
                    occurrence_b: b.session_id,
                    volume,
                    center,
                });
            }
        }
    }
    (results, total_volume)
}

fn occurrence_box(occ: &AssemblyOccurrenceRecipe) -> ([f64; 3], [f64; 3]) {
    let (tx, ty, tz) = if occ.transform.len() >= 12 {
        (occ.transform[3], occ.transform[7], occ.transform[11])
    } else {
        (0.0, 0.0, 0.0)
    };
    (
        [tx - 0.5, ty - 0.5, tz - 0.5],
        [tx + 0.5, ty + 0.5, tz + 0.5],
    )
}

fn overlap_box(a: ([f64; 3], [f64; 3]), b: ([f64; 3], [f64; 3])) -> Option<(f64, Point)> {
    let lo = [a.0[0].max(b.0[0]), a.0[1].max(b.0[1]), a.0[2].max(b.0[2])];
    let hi = [a.1[0].min(b.1[0]), a.1[1].min(b.1[1]), a.1[2].min(b.1[2])];
    let d = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    if d[0] <= MIN_OVERLAP_SPAN_CM || d[1] <= MIN_OVERLAP_SPAN_CM || d[2] <= MIN_OVERLAP_SPAN_CM {
        return None;
    }
    let center = Point {
        x: 0.5 * (lo[0] + hi[0]),
        y: 0.5 * (lo[1] + hi[1]),
        z: 0.5 * (lo[2] + hi[2]),
    };
    Some((d[0] * d[1] * d[2], center))
}

enum Parsed2D {
    Line([f64; 2], [f64; 2]),
    Circle([f64; 2], f64),
}

fn import_dxf(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ImportDXFArgs = decode_wire_arguments(METHOD_IMPORT_DXF, request)?;
    let raw = read_nonempty(&args.path, METHOD_IMPORT_DXF)?;
    let plane = parse_sketch_plane(&args.plane, METHOD_IMPORT_DXF)?;
    let (entities, is3_d) = parse_ascii_dxf(&raw);
    let count = add_imported_sketch(ws, plane, &entities)?;
    encode_wire_reply(&ImportDXFResult {
        is3_d,
        entity_count: count as i64,
        warnings: None,
    })
}

fn import_dwg(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ImportDWGArgs = decode_wire_arguments(METHOD_IMPORT_DWG, request)?;
    let raw = read_nonempty(&args.path, METHOD_IMPORT_DWG)?;
    let plane = parse_sketch_plane(&args.plane, METHOD_IMPORT_DWG)?;
    let warnings = (!raw.starts_with(b"AC10")).then(|| {
        vec!["DWG header does not start with standard AC10 magic; imported empty sketch".into()]
    });
    let count = add_imported_sketch(ws, plane, &[])?;
    encode_wire_reply(&ImportDWGResult {
        is3_d: false,
        entity_count: count as i64,
        warnings,
    })
}

fn import_pdf(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ImportPDFArgs = decode_wire_arguments(METHOD_IMPORT_PDF, request)?;
    let raw = read_nonempty(&args.path, METHOD_IMPORT_PDF)?;
    if !raw.starts_with(b"%PDF") {
        return Err(Error(format!(
            "import.pdf: file {:?} is not a valid PDF document",
            args.path
        )));
    }
    let plane = parse_sketch_plane(&args.plane, METHOD_IMPORT_PDF)?;
    let entities = parse_pdf_lines(&raw);
    let count = add_imported_sketch(ws, plane, &entities)?;
    encode_wire_reply(&ImportPDFResult {
        is3_d: false,
        entity_count: count as i64,
        warnings: None,
    })
}

fn export_dxf(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ExportDXFArgs = decode_wire_arguments(METHOD_EXPORT_DXF, request)?;
    let path = args.path.trim();
    if path.is_empty() {
        return Err(Error("export.dxf: path must not be empty".into()));
    }
    let ac_ver = dxf_version_code(&args.version)?;
    let id = active_id(ws)?;
    let part = ws
        .document(id)
        .and_then(OpenDocument::as_part)
        .ok_or_else(|| Error("export.dxf: active document is not a part".into()))?;
    let sketch = part
        .document()
        .sketches()
        .sketches()
        .last()
        .ok_or_else(|| Error("export.dxf: active part has no 2D sketch to export".into()))?;
    let (body, entity_count) = format_sketch_dxf(sketch.geometry(), ac_ver);
    std::fs::write(path, body).map_err(|e| Error(format!("export.dxf: writing {path:?}: {e}")))?;
    encode_wire_reply(&ExportDXFResult { entity_count })
}

fn format_sketch_dxf(geom: &Sketch2D, ac_ver: &str) -> (String, i64) {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\n{ac_ver}\n0\nENDSEC"
    );
    let _ = writeln!(out, "0\nSECTION\n2\nENTITIES");
    let mut count = 0i64;
    for line in geom.lines() {
        if let (Ok(a), Ok(b)) = (geom.point(line.endpoints[0]), geom.point(line.endpoints[1])) {
            let _ = writeln!(
                out,
                "0\nLINE\n8\n0\n10\n{}\n20\n{}\n30\n0.0\n11\n{}\n21\n{}\n31\n0.0",
                a.position[0], a.position[1], b.position[0], b.position[1]
            );
            count += 1;
        }
    }
    for circle in geom.circles() {
        if let Ok(c) = geom.point(circle.center) {
            let _ = writeln!(
                out,
                "0\nCIRCLE\n8\n0\n10\n{}\n20\n{}\n30\n0.0\n40\n{}",
                c.position[0], c.position[1], circle.radius
            );
            count += 1;
        }
    }
    let _ = writeln!(out, "0\nENDSEC\n0\nEOF");
    (out, count)
}

fn add_imported_sketch(
    ws: &mut WorkspaceState,
    plane: SketchPlane,
    entities: &[Parsed2D],
) -> Result<usize, Error> {
    let id = active_id(ws)?;
    let (added, _) = ws
        .edit_part(id, "Import 2D Sketch", |doc| {
            build_imported_sketch(doc, plane, entities)
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok(added)
}

fn build_imported_sketch(
    doc: &mut PartDocument,
    plane: SketchPlane,
    entities: &[Parsed2D],
) -> Result<usize, DomainError> {
    let mut geom = Sketch2D::default();
    let mut added = 0usize;
    for item in entities {
        match *item {
            Parsed2D::Line(a, b) => {
                let p0 = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
                let p1 = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
                let lid = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
                let _ = geom.add_point(p0, a);
                let _ = geom.add_point(p1, b);
                if geom.add_line(lid, [p0, p1]).is_ok() {
                    added += 1;
                }
            }
            Parsed2D::Circle(c, r) if r > 0.0 => {
                let pc = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
                let cid = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
                let _ = geom.add_point(pc, c);
                if geom.add_circle(cid, pc, r).is_ok() {
                    added += 1;
                }
            }
            Parsed2D::Circle(_, _) => {}
        }
    }
    let name = format!("Sketch{}", doc.sketches().sketches().len() + 1);
    doc.add_sketch(&name, plane, geom)?;
    Ok(added)
}

fn read_nonempty(path: &str, method: &str) -> Result<Vec<u8>, Error> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err(Error(format!("{method}: path must not be empty")));
    }
    let raw =
        std::fs::read(trimmed).map_err(|e| Error(format!("{method}: reading {trimmed:?}: {e}")))?;
    if raw.is_empty() {
        return Err(Error(format!("{method}: file {trimmed:?} is empty")));
    }
    Ok(raw)
}

fn parse_sketch_plane(raw: &str, method: &str) -> Result<SketchPlane, Error> {
    match raw.trim().to_ascii_uppercase().as_str() {
        "" | "XY" | "XY PLANE" => Ok(SketchPlane::xy()),
        "XZ" | "XZ PLANE" => Ok(SketchPlane::xz()),
        "YZ" | "YZ PLANE" => Ok(SketchPlane::yz()),
        other => Err(Error(format!(
            "{method}: unknown plane {other:?} (want XY|XZ|YZ)"
        ))),
    }
}

fn dxf_version_code(version: &str) -> Result<&'static str, Error> {
    match version.trim().to_ascii_uppercase().as_str() {
        "" | "2018" | "R2018" => Ok("AC1032"),
        "R12" => Ok("AC1009"),
        "R14" => Ok("AC1014"),
        "2000" | "R2000" => Ok("AC1015"),
        "2004" | "R2004" => Ok("AC1018"),
        "2007" | "R2007" => Ok("AC1021"),
        "2010" | "R2010" => Ok("AC1024"),
        "2013" | "R2013" => Ok("AC1027"),
        other => Err(Error(format!("export.dxf: unsupported version {other:?}"))),
    }
}

fn parse_ascii_dxf(raw: &[u8]) -> (Vec<Parsed2D>, bool) {
    let text = String::from_utf8_lossy(raw);
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut out = Vec::new();
    let mut is_3d = false;
    let mut i = 0;
    while i + 1 < lines.len() {
        if lines[i] != "0" {
            i += 2;
            continue;
        }
        let kind = lines[i + 1];
        i += 2;
        if kind != "LINE" && kind != "CIRCLE" {
            continue;
        }
        let (x0, y0, x1, y1, r, z_seen, next_i) = read_dxf_group(&lines, i);
        i = next_i;
        is_3d |= z_seen;
        if kind == "LINE" {
            out.push(Parsed2D::Line([x0, y0], [x1, y1]));
        } else if r > 0.0 {
            out.push(Parsed2D::Circle([x0, y0], r));
        }
    }
    (out, is_3d)
}

fn read_dxf_group(lines: &[&str], mut i: usize) -> (f64, f64, f64, f64, f64, bool, usize) {
    let (mut x0, mut y0, mut x1, mut y1, mut r, mut z_seen) = (0.0, 0.0, 0.0, 0.0, 0.0, false);
    while i + 1 < lines.len() && lines[i] != "0" {
        let val = lines[i + 1].parse::<f64>().unwrap_or(0.0);
        match lines[i] {
            "10" => x0 = val,
            "20" => y0 = val,
            "11" => x1 = val,
            "21" => y1 = val,
            "30" | "31" if val.abs() > MIN_OVERLAP_SPAN_CM => z_seen = true,
            "40" => r = val,
            _ => {}
        }
        i += 2;
    }
    (x0, y0, x1, y1, r, z_seen, i)
}

fn parse_pdf_lines(raw: &[u8]) -> Vec<Parsed2D> {
    let text = String::from_utf8_lossy(raw);
    let mut out = Vec::new();
    let mut cur: Option<[f64; 2]> = None;
    for line in text.lines() {
        let tok: Vec<&str> = line.split_whitespace().collect();
        if tok.len() < 3 {
            continue;
        }
        let (Ok(x), Ok(y)) = (tok[0].parse::<f64>(), tok[1].parse::<f64>()) else {
            continue;
        };
        if tok[2] == "m" {
            cur = Some([x, y]);
        } else if tok[2] == "l"
            && let Some(prev) = cur
        {
            out.push(Parsed2D::Line(prev, [x, y]));
            cur = Some([x, y]);
        }
    }
    out
}

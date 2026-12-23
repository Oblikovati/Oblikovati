// SPDX-License-Identifier: GPL-2.0-only
//! AutoCAD DXF/DWG import/export and document sketch settings wire handlers (#4306).

use super::{
    SketchWireContext, alloc_entity, decode_args, encode_reply, geometry_ops::add_curve_points,
};
use crate::{
    document_sketch::{DocumentSketchId, WorkPlaneOrigin},
    sketch::Sketch2D,
};
use oblikovati_api::{Error, wire::*};
use std::fmt::Write as _;

pub(super) fn try_dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_IMPORT_DXF => import_dxf(ctx, request),
        METHOD_IMPORT_DWG => import_dwg(ctx, request),
        METHOD_EXPORT_DXF => export_dxf(ctx, request),
        METHOD_DOCUMENT_GET_SKETCH_SETTINGS => get_sketch_settings(ctx),
        METHOD_DOCUMENT_SET_SKETCH_SETTINGS => set_sketch_settings(ctx, request),
        _ => return None,
    })
}

enum ParsedDxfEntity {
    Line([f64; 2], [f64; 2]),
    Circle([f64; 2], f64),
    Arc {
        center: [f64; 2],
        start: [f64; 2],
        end: [f64; 2],
    },
    Point([f64; 2]),
}

fn import_dxf(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ImportDXFArgs = decode_args(METHOD_IMPORT_DXF, request)?;
    let raw = read_non_empty_file(METHOD_IMPORT_DXF, &args.path)?;
    let origin = parse_origin_plane(&args.plane, METHOD_IMPORT_DXF)?;
    let (entities, is_3d) = parse_entities(METHOD_IMPORT_DXF, &args.path, &raw)?;
    let count = create_imported_sketch(ctx, origin, &entities)?;
    encode_reply(&ImportDXFResult {
        is3_d: is_3d,
        entity_count: count as i64,
        warnings: None,
    })
}

fn import_dwg(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ImportDWGArgs = decode_args(METHOD_IMPORT_DWG, request)?;
    let raw = read_non_empty_file(METHOD_IMPORT_DWG, &args.path)?;
    reject_binary_dwg_header(&raw)?;
    let origin = parse_origin_plane(&args.plane, METHOD_IMPORT_DWG)?;
    let (entities, is_3d) = parse_entities(METHOD_IMPORT_DWG, &args.path, &raw)?;
    let count = create_imported_sketch(ctx, origin, &entities)?;
    encode_reply(&ImportDWGResult {
        is3_d: is_3d,
        entity_count: count as i64,
        warnings: None,
    })
}

/// A file without a known entity is refused, because an empty sketch would look like a success.
fn parse_entities(
    method: &str,
    path: &str,
    raw: &[u8],
) -> Result<(Vec<ParsedDxfEntity>, bool), Error> {
    let (entities, is_3d) = parse_ascii_dxf(raw);
    if entities.is_empty() {
        return Err(Error(format!(
            "{method} file {path:?}: expected at least one LINE, CIRCLE, ARC, or POINT entity in an ASCII DXF stream"
        )));
    }
    Ok((entities, is_3d))
}

fn reject_binary_dwg_header(raw: &[u8]) -> Result<(), Error> {
    let trimmed = trim_leading_ascii_ws(raw);
    if trimmed.starts_with(b"AC10") || raw.contains(&0) {
        let prefix_len = trimmed.len().min(6);
        let header = String::from_utf8_lossy(&trimmed[..prefix_len]);
        return Err(Error(format!(
            "import.dwg header {header:?}: binary DWG format is unsupported; expected ASCII DXF entity stream"
        )));
    }
    Ok(())
}

fn trim_leading_ascii_ws(raw: &[u8]) -> &[u8] {
    let pos = raw
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(raw.len());
    &raw[pos..]
}

fn export_dxf(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ExportDXFArgs = decode_args(METHOD_EXPORT_DXF, request)?;
    let path = args.path.trim();
    if path.is_empty() {
        return Err(Error(
            "export.dxf path \"\": expected non-empty file path".into(),
        ));
    }
    let (content, count) = build_ascii_dxf(ctx);
    std::fs::write(path, content)
        .map_err(|e| Error(format!("export.dxf writing {path:?}: {e}")))?;
    encode_reply(&ExportDXFResult {
        entity_count: count as i64,
    })
}

fn get_sketch_settings(ctx: &SketchWireContext<'_>) -> Result<Vec<u8>, Error> {
    encode_reply(&SketchSettingsResult {
        settings: ctx.session.settings.clone(),
    })
}

fn set_sketch_settings(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchSettingsArgs = decode_args(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, request)?;
    ctx.session.settings = args.settings.clone();
    encode_reply(&SketchSettingsResult {
        settings: args.settings,
    })
}

fn read_non_empty_file(method: &str, raw_path: &str) -> Result<Vec<u8>, Error> {
    let path = raw_path.trim();
    if path.is_empty() {
        return Err(Error(format!(
            "{method} path \"\": expected non-empty path"
        )));
    }
    let bytes =
        std::fs::read(path).map_err(|e| Error(format!("{method} reading {path:?}: {e}")))?;
    if bytes.is_empty() {
        return Err(Error(format!(
            "{method} file {path:?}: expected non-empty file"
        )));
    }
    Ok(bytes)
}

fn parse_origin_plane(raw: &str, method: &str) -> Result<WorkPlaneOrigin, Error> {
    match raw.trim().to_ascii_uppercase().as_str() {
        "" | "XY" => Ok(WorkPlaneOrigin::XY),
        "XZ" => Ok(WorkPlaneOrigin::XZ),
        "YZ" => Ok(WorkPlaneOrigin::YZ),
        other => Err(Error(format!(
            "{method} plane {other:?}: expected XY, XZ, or YZ"
        ))),
    }
}

fn create_imported_sketch(
    ctx: &mut SketchWireContext<'_>,
    origin: WorkPlaneOrigin,
    entities: &[ParsedDxfEntity],
) -> Result<usize, Error> {
    let sk_id = DocumentSketchId(
        ctx.allocator
            .allocate()
            .map_err(|e| Error(format!("allocate sketch id: {e}")))?,
    );
    let geom = build_imported_geometry(ctx, entities)?;
    let name = format!("Sketch{}", sk_id.0);
    ctx.sketches
        .add_on_origin_plane(sk_id, &name, origin, geom)
        .map_err(|e| Error(e.to_string()))?;
    Ok(entities.len())
}

fn build_imported_geometry(
    ctx: &mut SketchWireContext<'_>,
    entities: &[ParsedDxfEntity],
) -> Result<Sketch2D, Error> {
    let mut geom = Sketch2D::default();
    for entity in entities {
        insert_dxf_entity(ctx, &mut geom, entity)?;
    }
    Ok(geom)
}

fn insert_dxf_entity(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    entity: &ParsedDxfEntity,
) -> Result<(), Error> {
    match *entity {
        ParsedDxfEntity::Line(a, b) => insert_dxf_line(ctx, geom, a, b),
        ParsedDxfEntity::Circle(c, r) => insert_dxf_circle(ctx, geom, c, r),
        ParsedDxfEntity::Arc { center, start, end } => {
            insert_dxf_arc(ctx, geom, center, start, end)
        }
        ParsedDxfEntity::Point(p) => {
            let id = alloc_entity(ctx.allocator)?;
            geom.add_point(id, p).map_err(|e| Error(e.to_string()))
        }
    }
}

fn insert_dxf_line(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    a: [f64; 2],
    b: [f64; 2],
) -> Result<(), Error> {
    let ends = add_curve_points(ctx, geom, &[a, b])?;
    let lid = alloc_entity(ctx.allocator)?;
    geom.add_line(lid, [ends[0], ends[1]])
        .map_err(|e| Error(e.to_string()))
}

fn insert_dxf_circle(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    c: [f64; 2],
    r: f64,
) -> Result<(), Error> {
    let (cid, id) = (alloc_entity(ctx.allocator)?, alloc_entity(ctx.allocator)?);
    geom.add_defining_point(cid, c)
        .map_err(|e| Error(e.to_string()))?;
    geom.add_circle(id, cid, r)
        .map_err(|e| Error(e.to_string()))
}

fn insert_dxf_arc(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    center: [f64; 2],
    start: [f64; 2],
    end: [f64; 2],
) -> Result<(), Error> {
    let ids = add_curve_points(ctx, geom, &[center, start, end])?;
    let aid = alloc_entity(ctx.allocator)?;
    geom.add_arc(aid, ids[0], [ids[1], ids[2]], true)
        .map_err(|err| Error(err.to_string()))
}

fn parse_ascii_dxf(raw: &[u8]) -> (Vec<ParsedDxfEntity>, bool) {
    let text = String::from_utf8_lossy(raw);
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut out = Vec::new();
    let mut is_3d = false;
    let mut idx = 0;
    while idx + 1 < lines.len() {
        idx = step_dxf_cursor(&lines, idx, &mut out, &mut is_3d);
    }
    (out, is_3d)
}

fn step_dxf_cursor(
    lines: &[&str],
    idx: usize,
    out: &mut Vec<ParsedDxfEntity>,
    is_3d: &mut bool,
) -> usize {
    if lines[idx] != "0" {
        return idx + 1;
    }
    match lines[idx + 1] {
        "LWPOLYLINE" => parse_lwpolyline_record(lines, idx + 2, out),
        k @ ("LINE" | "CIRCLE" | "ARC" | "POINT") => {
            let (entity, has_z, next_idx) = parse_dxf_record(lines, idx + 2, k);
            *is_3d |= has_z;
            out.extend(entity);
            next_idx
        }
        _ => idx + 2,
    }
}

#[derive(Default)]
struct DxfScalarFields {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    radius: f64,
    start_deg: f64,
    end_deg: f64,
    has_z: bool,
}

fn parse_dxf_record(
    lines: &[&str],
    mut idx: usize,
    kind: &str,
) -> (Option<ParsedDxfEntity>, bool, usize) {
    let mut f = DxfScalarFields::default();
    while idx + 1 < lines.len() && lines[idx] != "0" {
        apply_dxf_group(&mut f, lines[idx], lines[idx + 1]);
        idx += 2;
    }
    (build_dxf_entity(kind, &f), f.has_z, idx)
}

fn apply_dxf_group(f: &mut DxfScalarFields, code: &str, raw_val: &str) {
    let val = raw_val.parse::<f64>().unwrap_or(0.0);
    match code {
        "10" => f.x0 = val,
        "20" => f.y0 = val,
        "11" => f.x1 = val,
        "21" => f.y1 = val,
        "40" => f.radius = val,
        "50" => f.start_deg = val,
        "51" => f.end_deg = val,
        "30" | "31" if val != 0.0 => f.has_z = true,
        _ => {}
    }
}

fn build_dxf_entity(kind: &str, f: &DxfScalarFields) -> Option<ParsedDxfEntity> {
    match kind {
        "LINE" => Some(ParsedDxfEntity::Line([f.x0, f.y0], [f.x1, f.y1])),
        "CIRCLE" if f.radius > 0.0 => Some(ParsedDxfEntity::Circle([f.x0, f.y0], f.radius)),
        "ARC" if f.radius > 0.0 => Some(build_dxf_arc(
            [f.x0, f.y0],
            f.radius,
            f.start_deg,
            f.end_deg,
        )),
        "POINT" => Some(ParsedDxfEntity::Point([f.x0, f.y0])),
        _ => None,
    }
}

fn build_dxf_arc(center: [f64; 2], r: f64, start_deg: f64, end_deg: f64) -> ParsedDxfEntity {
    let (a0, a1) = (start_deg.to_radians(), end_deg.to_radians());
    ParsedDxfEntity::Arc {
        center,
        start: [center[0] + r * a0.cos(), center[1] + r * a0.sin()],
        end: [center[0] + r * a1.cos(), center[1] + r * a1.sin()],
    }
}

fn parse_lwpolyline_record(
    lines: &[&str],
    mut idx: usize,
    out: &mut Vec<ParsedDxfEntity>,
) -> usize {
    let (mut verts, mut pending_x, mut closed) = (Vec::new(), None, false);
    while idx + 1 < lines.len() && lines[idx] != "0" {
        let (code, val) = (lines[idx], lines[idx + 1]);
        step_lwpoly_group(code, val, &mut pending_x, &mut verts, &mut closed);
        idx += 2;
    }
    emit_lwpoly_segments(&verts, closed, out);
    idx
}

fn step_lwpoly_group(
    code: &str,
    raw: &str,
    pending_x: &mut Option<f64>,
    verts: &mut Vec<[f64; 2]>,
    closed: &mut bool,
) {
    match code {
        "70" => *closed = (raw.parse::<i64>().unwrap_or(0) & 1) != 0,
        "10" => *pending_x = raw.parse::<f64>().ok(),
        "20" => {
            if let (Some(x), Ok(y)) = (pending_x.take(), raw.parse::<f64>()) {
                verts.push([x, y]);
            }
        }
        _ => {}
    }
}

fn emit_lwpoly_segments(verts: &[[f64; 2]], closed: bool, out: &mut Vec<ParsedDxfEntity>) {
    for pair in verts.windows(2) {
        out.push(ParsedDxfEntity::Line(pair[0], pair[1]));
    }
    if closed && verts.len() >= 3 {
        out.push(ParsedDxfEntity::Line(verts[verts.len() - 1], verts[0]));
    }
}

fn build_ascii_dxf(ctx: &SketchWireContext<'_>) -> (String, usize) {
    let mut out = String::from("0\nSECTION\n2\nENTITIES\n");
    let mut count = 0;
    for placed in ctx.sketches.sketches() {
        count += write_sketch_dxf_entities(placed.geometry(), &mut out);
    }
    out.push_str("0\nENDSEC\n0\nEOF\n");
    (out, count)
}

fn write_sketch_dxf_entities(geom: &Sketch2D, out: &mut String) -> usize {
    write_dxf_lines(geom, out) + write_dxf_circles(geom, out)
}

fn write_dxf_lines(geom: &Sketch2D, out: &mut String) -> usize {
    let mut count = 0;
    for line in geom.lines() {
        if let (Ok(a), Ok(b)) = (geom.point(line.endpoints[0]), geom.point(line.endpoints[1])) {
            let _ = writeln!(
                out,
                "0\nLINE\n10\n{}\n20\n{}\n11\n{}\n21\n{}",
                a.position[0], a.position[1], b.position[0], b.position[1]
            );
            count += 1;
        }
    }
    count
}

fn write_dxf_circles(geom: &Sketch2D, out: &mut String) -> usize {
    let mut count = 0;
    for circle in geom.circles() {
        if let Ok(c) = geom.point(circle.center) {
            let _ = writeln!(
                out,
                "0\nCIRCLE\n10\n{}\n20\n{}\n40\n{}",
                c.position[0], c.position[1], circle.radius
            );
            count += 1;
        }
    }
    count
}

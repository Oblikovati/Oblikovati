// SPDX-License-Identifier: GPL-2.0-only
//! AutoCAD DXF/DWG import/export and document sketch settings wire handlers (#4306).

use super::{SketchWireContext, alloc_entity, decode_args, encode_reply};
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
    Point([f64; 2]),
}

fn import_dxf(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ImportDXFArgs = decode_args(METHOD_IMPORT_DXF, request)?;
    let raw = read_non_empty_file(METHOD_IMPORT_DXF, &args.path)?;
    let origin = parse_origin_plane(&args.plane, METHOD_IMPORT_DXF)?;
    let (entities, is_3d) = parse_ascii_dxf(&raw);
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
    let origin = parse_origin_plane(&args.plane, METHOD_IMPORT_DWG)?;
    let warnings = (!raw.starts_with(b"AC10")).then(|| {
        vec!["DWG header does not start with standard AC10 magic; imported empty sketch".into()]
    });
    let count = create_imported_sketch(ctx, origin, &[])?;
    encode_reply(&ImportDWGResult {
        is3_d: false,
        entity_count: count as i64,
        warnings,
    })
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
    let mut geom = Sketch2D::default();
    let mut count = 0;
    for entity in entities {
        insert_dxf_entity(ctx, &mut geom, entity)?;
        count += 1;
    }
    let name = format!("Sketch{}", sk_id.0);
    ctx.sketches
        .add_on_origin_plane(sk_id, &name, origin, geom)
        .map_err(|e| Error(e.to_string()))?;
    Ok(count)
}

fn insert_dxf_entity(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    entity: &ParsedDxfEntity,
) -> Result<(), Error> {
    match *entity {
        ParsedDxfEntity::Line(a, b) => {
            let p0 = alloc_entity(ctx.allocator)?;
            let p1 = alloc_entity(ctx.allocator)?;
            let lid = alloc_entity(ctx.allocator)?;
            geom.add_point(p0, a).map_err(|e| Error(e.to_string()))?;
            geom.add_point(p1, b).map_err(|e| Error(e.to_string()))?;
            geom.add_line(lid, [p0, p1])
                .map_err(|e| Error(e.to_string()))
        }
        ParsedDxfEntity::Circle(c, r) => {
            let cid = alloc_entity(ctx.allocator)?;
            let id = alloc_entity(ctx.allocator)?;
            geom.add_point(cid, c).map_err(|e| Error(e.to_string()))?;
            geom.add_circle(id, cid, r)
                .map_err(|e| Error(e.to_string()))
        }
        ParsedDxfEntity::Point(p) => {
            let id = alloc_entity(ctx.allocator)?;
            geom.add_point(id, p).map_err(|e| Error(e.to_string()))
        }
    }
}

fn parse_ascii_dxf(raw: &[u8]) -> (Vec<ParsedDxfEntity>, bool) {
    let text = String::from_utf8_lossy(raw);
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut out = Vec::new();
    let mut is_3d = false;
    let mut idx = 0;
    while idx + 1 < lines.len() {
        if lines[idx] == "0" && matches!(lines[idx + 1], "LINE" | "CIRCLE" | "POINT") {
            let kind = lines[idx + 1];
            idx += 2;
            let (entity, has_z, next_idx) = parse_dxf_record(&lines, idx, kind);
            is_3d |= has_z;
            if let Some(e) = entity {
                out.push(e);
            }
            idx = next_idx;
        } else {
            idx += 1;
        }
    }
    (out, is_3d)
}

fn parse_dxf_record(
    lines: &[&str],
    mut idx: usize,
    kind: &str,
) -> (Option<ParsedDxfEntity>, bool, usize) {
    let (mut x0, mut y0, mut x1, mut y1, mut r) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let mut has_z = false;
    while idx + 1 < lines.len() && lines[idx] != "0" {
        let val = lines[idx + 1].parse::<f64>().unwrap_or(0.0);
        match lines[idx] {
            "10" => x0 = val,
            "20" => y0 = val,
            "11" => x1 = val,
            "21" => y1 = val,
            "40" => r = val,
            "30" | "31" if val != 0.0 => has_z = true,
            _ => {}
        }
        idx += 2;
    }
    let entity = match kind {
        "LINE" => Some(ParsedDxfEntity::Line([x0, y0], [x1, y1])),
        "CIRCLE" if r > 0.0 => Some(ParsedDxfEntity::Circle([x0, y0], r)),
        "POINT" => Some(ParsedDxfEntity::Point([x0, y0])),
        _ => None,
    };
    (entity, has_z, idx)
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
    let mut count = 0;
    for line in geom.lines() {
        if let (Ok(a), Ok(b)) = (geom.point(line.endpoints[0]), geom.point(line.endpoints[1])) {
            let _ = write!(
                out,
                "0\nLINE\n10\n{}\n20\n{}\n11\n{}\n21\n{}\n",
                a.position[0], a.position[1], b.position[0], b.position[1]
            );
            count += 1;
        }
    }
    for circle in geom.circles() {
        if let Ok(c) = geom.point(circle.center) {
            let _ = write!(
                out,
                "0\nCIRCLE\n10\n{}\n20\n{}\n40\n{}\n",
                c.position[0], c.position[1], circle.radius
            );
            count += 1;
        }
    }
    count
}

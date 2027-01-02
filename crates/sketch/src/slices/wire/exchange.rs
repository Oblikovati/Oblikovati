// SPDX-License-Identifier: GPL-2.0-only
//! AutoCAD DXF/DWG import/export and document sketch settings wire handlers (#4306).

use super::{SketchWireContext, decode_args, encode_reply};
use crate::{
    document_sketch::{DocumentSketchId, WorkPlaneOrigin},
    sketch::{Sketch2D, SketchEntityId, SketchError},
    slices::{
        drawing_file::{DrawingCurve, read_curves, read_unit},
        drawing_insert::insert_curves,
    },
};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{Dimension, UnitsOfMeasure, convert_value};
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

fn import_dxf(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ImportDXFArgs = decode_args(METHOD_IMPORT_DXF, request)?;
    let raw = read_non_empty_file(METHOD_IMPORT_DXF, &args.path)?;
    let origin = parse_origin_plane(&args.plane, METHOD_IMPORT_DXF)?;
    let (entities, is_3d) = parse_entities((METHOD_IMPORT_DXF, &args.path), &raw, &ctx.units)?;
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
    let (entities, is_3d) = parse_entities((METHOD_IMPORT_DWG, &args.path), &raw, &ctx.units)?;
    let count = create_imported_sketch(ctx, origin, &entities)?;
    encode_reply(&ImportDWGResult {
        is3_d: is_3d,
        entity_count: count as i64,
        warnings: None,
    })
}

/// The curves in centimeters. A file without a known entity is refused, because an empty sketch
/// would look like a success.
fn parse_entities(
    (method, path): (&str, &str),
    raw: &[u8],
    units: &UnitsOfMeasure,
) -> Result<(Vec<DrawingCurve>, bool), Error> {
    let (entities, is_3d) = read_curves(raw);
    if entities.is_empty() {
        return Err(Error(format!(
            "{method} file {path:?}: expected at least one LINE, CIRCLE, ARC, or POINT entity in an ASCII DXF stream"
        )));
    }
    let scale = drawing_scale(raw, units)?;
    let entities = entities.into_iter().map(|curve| curve.scaled(scale));
    Ok((entities.collect(), is_3d))
}

/// The centimeters of one unit of the drawing. A drawing without a unit has the length unit of the
/// document, as in the window Import AutoCAD Drawing.
fn drawing_scale(raw: &[u8], units: &UnitsOfMeasure) -> Result<f64, Error> {
    match read_unit(raw) {
        Some(unit) => convert_value(1.0, unit, "cm")
            .map_err(|cause| Error(format!("drawing unit {unit:?}: {cause}"))),
        None => Ok(units.from_preferred(1.0, Dimension::Length).value),
    }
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
    entities: &[DrawingCurve],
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
    entities: &[DrawingCurve],
) -> Result<Sketch2D, Error> {
    let mut geom = Sketch2D::default();
    let mut next = || {
        let id = ctx.allocator.allocate();
        id.map(SketchEntityId)
            .map_err(|cause| SketchError::Definition(format!("allocate entity id: {cause}")))
    };
    insert_curves(&mut geom, entities, false, &mut next).map_err(|e| Error(e.to_string()))?;
    Ok(geom)
}

fn build_ascii_dxf(ctx: &SketchWireContext<'_>) -> (String, usize) {
    // The positions are in centimeters, which is unit 5 of a drawing.
    let mut out = String::from(
        "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n5\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n",
    );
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

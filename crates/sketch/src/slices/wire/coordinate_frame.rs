// SPDX-License-Identifier: GPL-2.0-only
//! Coordinate frame wire handlers.

use super::{
    SketchWireContext, StoredCoordinateFrame, base_plane_for_sketch, decode_args, encode_reply,
    resolve_sketch_id,
};
use crate::document_sketch::{
    DocumentSketchId, PlacedSketch, SketchFrameOrigin as DomainFrameOrigin,
};
use oblikovati_api::{Error, wire::*};

pub(super) fn try_dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_GET_COORDINATE_FRAME => get_coordinate_frame(ctx, request),
        METHOD_SKETCH_PREVIEW_COORDINATE_FRAME => preview_coordinate_frame(ctx, request),
        METHOD_SKETCH_SET_COORDINATE_FRAME => set_coordinate_frame(ctx, request),
        _ => return None,
    })
}

fn get_coordinate_frame(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchCoordinateFrameArgs = decode_args(METHOD_SKETCH_GET_COORDINATE_FRAME, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let placed = ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?;
    let frame = resolve_stored_frame(ctx, placed);
    encode_reply(&frame_view(ctx, sk_id, &frame))
}

fn preview_coordinate_frame(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchCoordinateFrameEdit =
        decode_args(METHOD_SKETCH_PREVIEW_COORDINATE_FRAME, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let placed = ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?;
    let candidate = apply_frame_edit(&resolve_stored_frame(ctx, placed), &args)?;
    encode_reply(&frame_view(ctx, sk_id, &candidate))
}

fn set_coordinate_frame(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchCoordinateFrameEdit = decode_args(METHOD_SKETCH_SET_COORDINATE_FRAME, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let current_gen =
        check_frame_generation(ctx, sk_id, args.expected_generation.as_deref().copied())?;
    let placed = ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?;
    let updated = apply_frame_edit(&resolve_stored_frame(ctx, placed), &args)?;
    persist_updated_frame(ctx, sk_id, current_gen + 1, &updated)?;
    encode_reply(&frame_view(ctx, sk_id, &updated))
}

fn check_frame_generation(
    ctx: &SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    expected: Option<u64>,
) -> Result<u64, Error> {
    let current = ctx
        .session
        .frame_generations
        .get(&sk_id.0)
        .copied()
        .unwrap_or(0);
    if let Some(exp) = expected
        && exp != current
    {
        return Err(Error(format!(
            "expectedGeneration {exp}: expected current generation {current}"
        )));
    }
    Ok(current)
}

fn persist_updated_frame(
    ctx: &mut SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    next_gen: u64,
    frame: &StoredCoordinateFrame,
) -> Result<(), Error> {
    ctx.sketches
        .set_frame_edit_origin(sk_id, DomainFrameOrigin::Position(frame.origin))
        .map_err(|e| Error(e.to_string()))?;
    ctx.session.coordinate_frames.insert(sk_id.0, frame.clone());
    ctx.session.frame_generations.insert(sk_id.0, next_gen);
    Ok(())
}

fn resolve_stored_frame(
    ctx: &SketchWireContext<'_>,
    placed: &PlacedSketch,
) -> StoredCoordinateFrame {
    if let Some(stored) = ctx.session.coordinate_frames.get(&placed.id().0) {
        return stored.clone();
    }
    let plane = base_plane_for_sketch(placed);
    let recipe = plane.recipe();
    StoredCoordinateFrame {
        origin: recipe.origin,
        x_axis: recipe.x_axis,
        y_axis: recipe.y_axis,
        normal: plane.normal(),
    }
}

fn apply_frame_edit(
    base: &StoredCoordinateFrame,
    edit: &SketchCoordinateFrameEdit,
) -> Result<StoredCoordinateFrame, Error> {
    let mut frame = base.clone();
    if let Some(origin) = edit.origin.as_deref()
        && let Some(pos) = origin.position.as_deref()
    {
        frame.origin = extract_vec3(pos, "origin.position")?;
    }
    if let Some(align) = edit.alignment.as_deref() {
        apply_axis_alignment(&mut frame, align)?;
    }
    Ok(frame)
}

fn apply_axis_alignment(
    frame: &mut StoredCoordinateFrame,
    align: &SketchAxisAlignment,
) -> Result<(), Error> {
    let raw = parse_named_axis(align.axis.trim())?;
    let sign = if align.reverse { -1.0 } else { 1.0 };
    let target = [raw[0] * sign, raw[1] * sign, raw[2] * sign];
    let projected = project_onto_plane(target, frame.normal)?;
    if align.axis_is_x {
        frame.x_axis = projected;
        frame.y_axis = cross3(frame.normal, frame.x_axis);
    } else {
        frame.y_axis = projected;
        frame.x_axis = cross3(frame.y_axis, frame.normal);
    }
    Ok(())
}

fn parse_named_axis(name: &str) -> Result<[f64; 3], Error> {
    match name.to_ascii_uppercase().as_str() {
        "X" | "+X" | "ORIGINX" | "X_AXIS" => Ok([1.0, 0.0, 0.0]),
        "-X" => Ok([-1.0, 0.0, 0.0]),
        "Y" | "+Y" | "ORIGINY" | "Y_AXIS" => Ok([0.0, 1.0, 0.0]),
        "-Y" => Ok([0.0, -1.0, 0.0]),
        "Z" | "+Z" | "ORIGINZ" | "Z_AXIS" => Ok([0.0, 0.0, 1.0]),
        "-Z" => Ok([0.0, 0.0, -1.0]),
        other => Err(Error(format!(
            "alignment.axis {other:?}: expected X, Y, Z, -X, -Y, or -Z"
        ))),
    }
}

fn project_onto_plane(vec: [f64; 3], normal: [f64; 3]) -> Result<[f64; 3], Error> {
    let dot = vec[0] * normal[0] + vec[1] * normal[1] + vec[2] * normal[2];
    let p = [
        vec[0] - dot * normal[0],
        vec[1] - dot * normal[1],
        vec[2] - dot * normal[2],
    ];
    let len = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    if len <= crate::tolerances::DIRECTION_TOL {
        return Err(Error(format!(
            "alignment axis {vec:?}: parallel to sketch normal {normal:?}"
        )));
    }
    Ok([p[0] / len, p[1] / len, p[2] / len])
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn extract_vec3(raw: &[f64], field: &str) -> Result<[f64; 3], Error> {
    match raw {
        [x, y, z] if x.is_finite() && y.is_finite() && z.is_finite() => Ok([*x, *y, *z]),
        other => Err(Error(format!(
            "{field} {other:?}: expected finite [x, y, z]"
        ))),
    }
}

fn frame_view(
    ctx: &SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    frame: &StoredCoordinateFrame,
) -> SketchCoordinateFrameView {
    let generation = ctx
        .session
        .frame_generations
        .get(&sk_id.0)
        .copied()
        .unwrap_or(0);
    SketchCoordinateFrameView {
        sketch_index: sk_id.0 as i64,
        generation,
        origin: Some(frame.origin.to_vec()),
        x_axis: Some(frame.x_axis.to_vec()),
        y_axis: Some(frame.y_axis.to_vec()),
        normal: Some(frame.normal.to_vec()),
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Sketch lifecycle, properties, solve, dependents, and copy-to wire handlers.

use super::{
    SketchWireContext, alloc_entity, decode_args, encode_reply, get_sketch, ok_reply,
    resolve_sketch_id,
};
use crate::document_sketch::{DocumentSketchId, PlacedSketch, SketchLineStyle};
use oblikovati_api::{Error, wire::*};
use oblikovati_parameters::ParameterCollection;
use oblikovati_solve::{
    diagnostics::ConstraintStatus,
    nonlinear::{SolveOptions, SolveTermination},
};

// tol:numerical — solver convergence tolerance (cm) for sketch.solve and DOF reports.
const SOLVE_TOL_CM: f64 = 1.0e-9;

pub(super) fn try_dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_LIST => list_sketches(ctx),
        METHOD_SKETCH_GET => get_sketch_info(ctx, request),
        METHOD_SKETCH_DELETE => delete_sketch(ctx, request),
        METHOD_SKETCH_EDIT => edit_sketch(ctx, request),
        METHOD_SKETCH_EXIT_EDIT => exit_edit_sketch(ctx, request),
        METHOD_SKETCH_SET_PROPERTY => set_property(ctx, request),
        METHOD_SKETCH_SOLVE => solve_sketch(ctx, request),
        METHOD_SKETCH_DEPENDENTS => sketch_dependents(ctx, request),
        METHOD_SKETCH_COPY_TO => copy_to(ctx, request),
        _ => return None,
    })
}

fn list_sketches(ctx: &SketchWireContext<'_>) -> Result<Vec<u8>, Error> {
    let sketches = ctx
        .sketches
        .sketches()
        .iter()
        .map(|sk| sketch_info(ctx, sk))
        .collect();
    encode_reply(&ListSketchesResult {
        sketches: Some(sketches),
    })
}

fn get_sketch_info(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_GET, request)?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    encode_reply(&sketch_info(ctx, placed))
}

fn delete_sketch(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_DELETE, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    ctx.sketches
        .remove(id)
        .map_err(|e| Error(format!("delete sketch {}: {e}", id.0)))?;
    if ctx.session.editing_sketch == Some(id.0) {
        ctx.session.editing_sketch = None;
    }
    ok_reply()
}

fn edit_sketch(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_EDIT, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    ctx.session.editing_sketch = Some(id.0);
    encode_reply(&EditSketchResult {
        sketch_index: id.0 as i64,
        editing: true,
    })
}

fn exit_edit_sketch(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_EXIT_EDIT, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    if ctx.session.editing_sketch == Some(id.0) {
        ctx.session.editing_sketch = None;
    }
    encode_reply(&EditSketchResult {
        sketch_index: id.0 as i64,
        editing: false,
    })
}

fn set_property(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchPropertyArgs = decode_args(METHOD_SKETCH_SET_PROPERTY, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    apply_sketch_property(ctx, id, args.property.trim(), args.value.trim())?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    encode_reply(&sketch_info(ctx, placed))
}

fn apply_sketch_property(
    ctx: &mut SketchWireContext<'_>,
    id: DocumentSketchId,
    prop: &str,
    val: &str,
) -> Result<(), Error> {
    match prop {
        "name" => ctx
            .sketches
            .rename(id, val)
            .map_err(|e| Error(e.to_string())),
        "visible" => set_bool_prop(val, |b| {
            ctx.sketches
                .set_visible(id, b)
                .map_err(|e| Error(e.to_string()))
        }),
        "shared" => set_flag_prop(&mut ctx.session.shared_sketches, id.0, val),
        "deferUpdates" => set_flag_prop(&mut ctx.session.deferred_sketches, id.0, val),
        "color" | "lineType" | "lineWeight" => update_line_style(ctx, id, prop, val),
        _ => Err(Error(format!("unknown sketch property {prop:?}"))),
    }
}

fn set_bool_prop(val: &str, apply: impl FnOnce(bool) -> Result<(), Error>) -> Result<(), Error> {
    let parsed = parse_bool(val)?;
    apply(parsed)
}

fn set_flag_prop(
    set: &mut std::collections::BTreeSet<u64>,
    id: u64,
    val: &str,
) -> Result<(), Error> {
    if parse_bool(val)? {
        set.insert(id);
    } else {
        set.remove(&id);
    }
    Ok(())
}

fn update_line_style(
    ctx: &mut SketchWireContext<'_>,
    id: DocumentSketchId,
    prop: &str,
    val: &str,
) -> Result<(), Error> {
    let mut style = ctx
        .sketches
        .get(id)
        .map_err(|e| Error(e.to_string()))?
        .line_style()
        .clone();
    apply_style_field(&mut style, prop, val)?;
    ctx.sketches
        .set_line_style(id, style)
        .map_err(|e| Error(e.to_string()))
}

fn apply_style_field(style: &mut SketchLineStyle, prop: &str, val: &str) -> Result<(), Error> {
    match prop {
        "color" => style.color = parse_hex_color(val)?,
        "lineType" => style.line_type = (!val.is_empty()).then(|| val.to_owned()),
        "lineWeight" => style.weight = parse_line_weight(val)?,
        _ => {}
    }
    Ok(())
}

fn solve_sketch(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_SOLVE, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let placed = ctx.sketches.get(id).map_err(|e| Error(e.to_string()))?;
    let params = ParameterCollection::<u64>::new(ctx.units.clone());
    let outcome = placed
        .geometry()
        .solve(&params, SolveOptions::default(), || false)
        .map_err(|e| Error(format!("solve sketch {}: {e}", id.0)))?;
    let analysis = outcome
        .candidate()
        .analyze(&params, SOLVE_TOL_CM)
        .map_err(|e| Error(e.to_string()))?;
    let converged = outcome.numerical().termination == SolveTermination::Converged;
    ctx.sketches
        .replace_geometry(id, outcome.into_candidate())
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&SolveSketchResult {
        sketch_index: id.0 as i64,
        dof: analysis.degrees_of_freedom as i64,
        status: status_label(analysis.status).into(),
        converged,
        healthy: converged,
    })
}

fn sketch_dependents(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_DEPENDENTS, request)?;
    let _ = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    encode_reply(&SketchDependentsResult {
        dependents: Some(Vec::new()),
    })
}

fn copy_to(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CopySketchArgs = decode_args(METHOD_SKETCH_COPY_TO, request)?;
    let src_id = resolve_sketch_id(ctx.sketches, args.source_index)?;
    let dst_id = resolve_sketch_id(ctx.sketches, args.target_index)?;
    let offset = extract_offset(args.position.as_deref());
    let created = copy_entities_between(ctx, src_id, dst_id, args.entity_i_ds.as_deref(), offset)?;
    let count = created.len() as i64;
    encode_reply(&CopySketchResult {
        created: Some(created),
        count,
    })
}

fn copy_entities_between(
    ctx: &mut SketchWireContext<'_>,
    src_id: DocumentSketchId,
    dst_id: DocumentSketchId,
    filter: Option<&[u64]>,
    offset: [f64; 2],
) -> Result<Vec<u64>, Error> {
    let src = ctx
        .sketches
        .get(src_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let mut dst = ctx
        .sketches
        .get(dst_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let mut created = Vec::new();
    for pt in src.points() {
        if !matches_filter(filter, pt.id.0) {
            continue;
        }
        let id = alloc_entity(ctx.allocator)?;
        dst.add_point(id, [pt.position[0] + offset[0], pt.position[1] + offset[1]])
            .map_err(|e| Error(e.to_string()))?;
        created.push(id.0);
    }
    ctx.sketches
        .replace_geometry(dst_id, dst)
        .map_err(|e| Error(e.to_string()))?;
    Ok(created)
}

fn matches_filter(filter: Option<&[u64]>, id: u64) -> bool {
    match filter {
        Some(ids) if !ids.is_empty() => ids.contains(&id),
        _ => true,
    }
}

fn extract_offset(pos: Option<&[f64]>) -> [f64; 2] {
    match pos {
        Some([x, y, ..]) => [*x, *y],
        _ => [0.0, 0.0],
    }
}

fn sketch_info(ctx: &SketchWireContext<'_>, placed: &PlacedSketch) -> SketchInfo {
    let id = placed.id().0;
    let geom = placed.geometry();
    let dof = sketch_dof(geom, &ctx.units);
    let style = placed.line_style();
    SketchInfo {
        index: id as i64,
        name: placed.name().to_owned(),
        plane: "XY".into(),
        visible: placed.visible(),
        entity_count: count_entities(geom),
        dof,
        editing: ctx.session.editing_sketch == Some(id),
        healthy: true,
        shared: ctx.session.shared_sketches.contains(&id),
        color: format_color(style.color),
        line_type: style.line_type.clone().unwrap_or_default(),
        line_weight: style.weight.map(f64::from).unwrap_or(0.0),
        defer_updates: ctx.session.deferred_sketches.contains(&id),
        ..SketchInfo::default()
    }
}

fn sketch_dof(
    geom: &crate::sketch::Sketch2D,
    units: &oblikovati_foundation::UnitsOfMeasure,
) -> i64 {
    let params = ParameterCollection::<u64>::new(units.clone());
    geom.analyze(&params, SOLVE_TOL_CM)
        .map(|a| a.degrees_of_freedom as i64)
        .unwrap_or(0)
}

fn count_entities(geom: &crate::sketch::Sketch2D) -> i64 {
    (geom.points().len() + geom.lines().len() + geom.circles().len() + geom.arcs().len()) as i64
}

fn format_color(color: Option<[u8; 3]>) -> String {
    match color {
        Some([r, g, b]) => format!("#{r:02X}{g:02X}{b:02X}"),
        None => String::new(),
    }
}

fn parse_hex_color(val: &str) -> Result<Option<[u8; 3]>, Error> {
    if val.is_empty() {
        return Ok(None);
    }
    let hex = val.strip_prefix('#').unwrap_or(val);
    if hex.len() != 6 {
        return Err(Error(format!("color {val:?}: expected #RRGGBB")));
    }
    let red = u8::from_str_radix(&hex[0..2], 16).map_err(|e| Error(e.to_string()))?;
    let green = u8::from_str_radix(&hex[2..4], 16).map_err(|e| Error(e.to_string()))?;
    let blue = u8::from_str_radix(&hex[4..6], 16).map_err(|e| Error(e.to_string()))?;
    Ok(Some([red, green, blue]))
}

fn parse_line_weight(val: &str) -> Result<Option<f32>, Error> {
    if val.is_empty() {
        return Ok(None);
    }
    let parsed: f32 = val
        .parse()
        .map_err(|e| Error(format!("lineWeight {val:?}: {e}")))?;
    Ok(Some(parsed))
}

fn parse_bool(val: &str) -> Result<bool, Error> {
    match val {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(Error(format!("boolean {val:?}: expected true or false"))),
    }
}

fn status_label(status: ConstraintStatus) -> &'static str {
    match status {
        ConstraintStatus::UnderConstrained => "under-constrained",
        ConstraintStatus::WellConstrained => "fully-constrained",
        ConstraintStatus::OverConstrained => "over-constrained",
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Sketch lifecycle, properties, solve, dependents, and copy-to wire handlers.

use super::{
    SketchWireContext, all_entity_ids, decode_args, encode_reply, extract_vec2_or_origin,
    get_sketch, ok_reply, resolve_sketch_id,
};
use crate::{
    document_sketch::{
        DocumentSketchId, PlacedSketch, PlacedSketchHealth, SketchEvaluation, SketchLineStyle,
        SketchPlacement, WorkPlaneOrigin,
    },
    feature::FeatureReadKey,
    sketch::{SketchEntityId, SketchSelectionTransform},
};
use oblikovati_api::{Error, wire::*};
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
        .zip(0..)
        .map(|(sketch, index)| sketch_info(ctx, index, sketch))
        .collect();
    encode_reply(&ListSketchesResult {
        sketches: Some(sketches),
    })
}

fn get_sketch_info(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_GET, request)?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    encode_reply(&sketch_info(ctx, args.sketch_index, placed))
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
        sketch_index: args.sketch_index,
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
        sketch_index: args.sketch_index,
        editing: false,
    })
}

fn set_property(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchPropertyArgs = decode_args(METHOD_SKETCH_SET_PROPERTY, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    apply_sketch_property(ctx, id, args.property.trim(), args.value.trim())?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    encode_reply(&sketch_info(ctx, args.sketch_index, placed))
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
        "visible" => apply_visible_prop(ctx, id, val),
        "shared" => apply_shared_prop(ctx, id, val),
        "deferUpdates" => set_flag_prop(&mut ctx.session.deferred_sketches, id.0, val),
        "color" | "lineType" | "lineWeight" => update_line_style(ctx, id, prop, val),
        _ => Err(Error(format!(
            "sketch property {prop:?}: expected name, visible, shared, deferUpdates, color, lineType, or lineWeight"
        ))),
    }
}

fn apply_visible_prop(
    ctx: &mut SketchWireContext<'_>,
    id: DocumentSketchId,
    val: &str,
) -> Result<(), Error> {
    let visible = parse_bool(val)?;
    ctx.sketches
        .set_visible(id, visible)
        .map_err(|e| Error(e.to_string()))
}

fn apply_shared_prop(
    ctx: &mut SketchWireContext<'_>,
    id: DocumentSketchId,
    val: &str,
) -> Result<(), Error> {
    let shared = parse_bool(val)?;
    ctx.sketches
        .set_shared(id, shared)
        .map_err(|e| Error(e.to_string()))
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
    let reply = run_sketch_solver(ctx, id, args.sketch_index)?;
    encode_reply(&reply)
}

fn run_sketch_solver(
    ctx: &mut SketchWireContext<'_>,
    id: DocumentSketchId,
    sketch_index: i64,
) -> Result<SolveSketchResult, Error> {
    let out = clone_sketch_geom(ctx, id)?
        .solve(&ctx.host.parameters, SolveOptions::default(), || false)
        .map_err(|e| Error(format!("solve sketch {}: {e}", id.0)))?;
    let placed = ctx.sketches.get(id).map_err(|e| Error(e.to_string()))?;
    let structure = placed.structure_of(out.candidate(), &ctx.host.parameters, SOLVE_TOL_CM);
    let structure = structure.map_err(|e| Error(e.to_string()))?;
    let dof = (structure.degrees_of_freedom + placed.image_freedom()) as i64;
    let status = structure.status;
    let conv = out.numerical().termination == SolveTermination::Converged;
    ctx.sketches
        .replace_geometry(id, out.into_candidate())
        .map_err(|e| Error(e.to_string()))?;
    Ok(build_solve_reply(sketch_index, dof, status, conv))
}

fn build_solve_reply(
    sketch_index: i64,
    dof: i64,
    status: ConstraintStatus,
    converged: bool,
) -> SolveSketchResult {
    SolveSketchResult {
        sketch_index,
        dof,
        status: crate::Sketch2D::constraint_status_name(status),
        converged,
        healthy: converged && status != ConstraintStatus::OverConstrained,
    }
}

fn sketch_dependents(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_DEPENDENTS, request)?;
    let id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut dependents = ctx
        .host
        .feature_dependents
        .get(&id.0)
        .cloned()
        .unwrap_or_default();
    collect_dependent_sketches(ctx, id, &mut dependents);
    encode_reply(&SketchDependentsResult {
        dependents: Some(dependents),
    })
}

fn collect_dependent_sketches(
    ctx: &SketchWireContext<'_>,
    target: DocumentSketchId,
    out: &mut Vec<SketchDependent>,
) {
    let read_key = FeatureReadKey::Sketch(target.0);
    for placed in ctx.sketches.sketches() {
        if placed.id() != target && placed.read_footprint().keys().contains(&read_key) {
            out.push(SketchDependent {
                id: placed.id().0,
                name: placed.name().to_owned(),
                kind: "sketch".into(),
            });
        }
    }
}

fn copy_to(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CopySketchArgs = decode_args(METHOD_SKETCH_COPY_TO, request)?;
    let src_id = resolve_sketch_id(ctx.sketches, args.source_index)?;
    let dst_id = resolve_sketch_id(ctx.sketches, args.target_index)?;
    let offset = extract_vec2_or_origin(args.position.as_deref());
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
    let src = clone_sketch_geom(ctx, src_id)?;
    let selected = resolve_copy_selection(&src, filter);
    if selected.is_empty() {
        return Ok(Vec::new());
    }
    apply_copied_entities(ctx, &src, dst_id, &selected, offset)
}

fn apply_copied_entities(
    ctx: &mut SketchWireContext<'_>,
    src: &crate::sketch::Sketch2D,
    dst_id: DocumentSketchId,
    selected: &[SketchEntityId],
    offset: [f64; 2],
) -> Result<Vec<u64>, Error> {
    let mut dst = clone_sketch_geom(ctx, dst_id)?;
    let xform = SketchSelectionTransform::Move(offset);
    let report = dst
        .copy_transformed_selection(src, selected, xform, &mut || {
            ctx.allocator.allocate().map(SketchEntityId)
        })
        .map_err(|e| Error(format!("copy entities into sketch {}: {e}", dst_id.0)))?;
    ctx.sketches
        .replace_geometry(dst_id, dst)
        .map_err(|e| Error(e.to_string()))?;
    Ok(report.copies.into_iter().map(|id| id.0).collect())
}

fn clone_sketch_geom(
    ctx: &SketchWireContext<'_>,
    id: DocumentSketchId,
) -> Result<crate::sketch::Sketch2D, Error> {
    Ok(ctx
        .sketches
        .get(id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone())
}

fn resolve_copy_selection(
    src: &crate::sketch::Sketch2D,
    filter: Option<&[u64]>,
) -> Vec<SketchEntityId> {
    match filter {
        Some(ids) if !ids.is_empty() => ids.iter().copied().map(SketchEntityId).collect(),
        _ => all_entity_ids(src),
    }
}

fn sketch_info(ctx: &SketchWireContext<'_>, index: i64, placed: &PlacedSketch) -> SketchInfo {
    let (dof, healthy) = sketch_dof_and_health(ctx, placed);
    let mut info = base_sketch_info(placed, dof, healthy);
    info.index = index;
    info.editing = ctx.session.editing_sketch == Some(placed.id().0);
    info.shared = ctx.sketches.is_shared(placed.id());
    info.defer_updates = ctx.session.deferred_sketches.contains(&placed.id().0);
    if let Some(owner) = first_dependent(ctx, placed.id().0) {
        info.consumed = true;
        info.owned_by = owner.name.clone();
    }
    let style = placed.line_style();
    info.color = format_color(style.color);
    info.line_type = style.line_type.clone().unwrap_or_default();
    info.line_weight = style.weight.map(f64::from).unwrap_or(0.0);
    info
}

/// The first feature that uses the sketch; the browser puts the sketch below that feature.
fn first_dependent<'a>(ctx: &'a SketchWireContext<'_>, sketch: u64) -> Option<&'a SketchDependent> {
    ctx.host.feature_dependents.get(&sketch)?.first()
}

fn base_sketch_info(p: &PlacedSketch, dof: i64, healthy: bool) -> SketchInfo {
    SketchInfo {
        name: p.name().to_owned(),
        plane: placement_plane_name(p.placement()),
        visible: p.visible(),
        entity_count: count_entities(p.geometry()),
        dof,
        healthy,
        ..SketchInfo::default()
    }
}

fn placement_plane_name(placement: SketchPlacement) -> String {
    match placement {
        SketchPlacement::OriginPlane(WorkPlaneOrigin::XY) => "XY".into(),
        SketchPlacement::OriginPlane(WorkPlaneOrigin::XZ) => "XZ".into(),
        SketchPlacement::OriginPlane(WorkPlaneOrigin::YZ) => "YZ".into(),
        SketchPlacement::Fixed(plane) => fixed_plane_name(plane),
        SketchPlacement::WorkPlane(id) => format!("WorkPlane({})", id.0),
        SketchPlacement::Face(face) => format!("Face({})", face.source().0),
        SketchPlacement::WrappedCylinder(cyl) => format!("Cylinder({})", cyl.face().source().0),
    }
}

fn fixed_plane_name(plane: crate::sketch::SketchPlane) -> String {
    if plane.same_recipe(crate::sketch::SketchPlane::xy()) {
        "XY".into()
    } else if plane.same_recipe(crate::sketch::SketchPlane::xz()) {
        "XZ".into()
    } else if plane.same_recipe(crate::sketch::SketchPlane::yz()) {
        "YZ".into()
    } else {
        "Custom".into()
    }
}

fn sketch_dof_and_health(ctx: &SketchWireContext<'_>, placed: &PlacedSketch) -> (i64, bool) {
    let failed_eval = matches!(
        placed.health(&ctx.host.parameters),
        PlacedSketchHealth::Current(SketchEvaluation::Failed(_))
    );
    match placed.structure_of(placed.geometry(), &ctx.host.parameters, SOLVE_TOL_CM) {
        Ok(a) => (
            (a.degrees_of_freedom + placed.image_freedom()) as i64,
            !failed_eval && a.status != ConstraintStatus::OverConstrained,
        ),
        Err(_) => (0, false),
    }
}

fn count_entities(geom: &crate::sketch::Sketch2D) -> i64 {
    (geom.points().len()
        + geom.lines().len()
        + geom.circles().len()
        + geom.arcs().len()
        + geom.splines().len()
        + geom.ellipses().len()
        + geom.texts().len()) as i64
}

fn format_color(color: Option<[u8; 3]>) -> String {
    match color {
        Some([r, g, b]) => format!("#{r:02X}{g:02X}{b:02X}"),
        None => String::new(),
    }
}

pub(in crate::slices) fn parse_hex_color(val: &str) -> Result<Option<[u8; 3]>, Error> {
    if val.is_empty() {
        return Ok(None);
    }
    let hex = val.strip_prefix('#').unwrap_or(val);
    if hex.len() != 6 || !hex.is_char_boundary(2) || !hex.is_char_boundary(4) {
        return Err(Error(format!("color {val:?}: expected #RRGGBB hex string")));
    }
    let red = parse_hex_channel(val, &hex[0..2])?;
    let green = parse_hex_channel(val, &hex[2..4])?;
    let blue = parse_hex_channel(val, &hex[4..6])?;
    Ok(Some([red, green, blue]))
}

fn parse_hex_channel(raw: &str, pair: &str) -> Result<u8, Error> {
    u8::from_str_radix(pair, 16)
        .map_err(|e| Error(format!("color {raw:?}: expected #RRGGBB hex digits: {e}")))
}

fn parse_line_weight(val: &str) -> Result<Option<f32>, Error> {
    if val.is_empty() {
        return Ok(None);
    }
    let parsed: f32 = val
        .parse()
        .map_err(|e| Error(format!("lineWeight {val:?}: expected positive number: {e}")))?;
    Ok(Some(parsed))
}

fn parse_bool(val: &str) -> Result<bool, Error> {
    match val {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(Error(format!("boolean {val:?}: expected true or false"))),
    }
}

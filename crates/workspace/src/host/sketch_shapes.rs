// SPDX-License-Identifier: GPL-2.0-only
//! Advanced 2D sketch shape wire adapters (`polygon`, `slot`, `equationCurve`, `bridgeCurve`,
//! `rectangle`, `polyline`) backed directly by `oblikovati_sketch::Sketch2D` (#3908).

use super::{
    sketch::sketch_err,
    sketch_entity_input::{extract_points, resolve_sketch_id, size_cm},
};
use oblikovati_api::wire::{AddSketchEntityArgs, AddSketchEntityResult};
use oblikovati_foundation::{Dimension, Document, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchError};

/// Dispatch advanced composite/curve sketch entity kinds for the two add-entity methods.
pub(super) fn try_add_advanced_shape(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Option<Result<AddSketchEntityResult, DomainError>> {
    Some(match args.kind.as_str() {
        "polygon" => add_polygon(doc, geom, args),
        "slot" => add_slot(doc, geom, args),
        "equationCurve" => add_equation_curve(doc, geom, args),
        "bridgeCurve" => add_bridge_curve(doc, geom, args),
        "rectangle" => add_rectangle(doc, geom, args),
        "polyline" => add_polyline(doc, geom, args),
        "spline" | "controlSpline" => add_spline(doc, geom, args),
        "ellipse" => add_ellipse(doc, geom, args),
        _ => return None,
    })
}

fn add_polygon(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let pts = extract_points(doc, args)?;
    let (center, through) = resolve_polygon_points(doc, &pts, args)?;
    let sides = parse_polygon_sides(args.sides)?;
    let inscribed = args.variant != "circumscribed";
    let (pt_ids, entity_ids) = geom
        .insert_polygon(center, through, sides, inscribed, args.construction, || {
            alloc_sketch_id(doc)
        })
        .map_err(sketch_err)?;
    Ok(composite_reply("polygon", pt_ids, entity_ids))
}

fn parse_polygon_sides(sides: i64) -> Result<usize, DomainError> {
    usize::try_from(sides)
        .map_err(|_| sketch_err(format!("polygon sides {sides}: expected integer >= 3")))
}

fn resolve_polygon_points(
    doc: &PartDocument,
    pts: &[[f64; 2]],
    args: &AddSketchEntityArgs,
) -> Result<([f64; 2], [f64; 2]), DomainError> {
    if pts.len() >= 2 {
        return Ok((pts[0], pts[1]));
    }
    let Some(&center) = pts.first() else {
        return Err(sketch_err("polygon requires center and through/radius"));
    };
    let radius = size_cm(doc, "radius", &args.radius)?;
    Ok((center, [center[0] + radius, center[1]]))
}

fn add_slot(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let pts = extract_points(doc, args)?;
    let width_cm = size_cm(doc, "width", &args.width)?;
    let arc_opts = slot_arc_options(doc, args)?;
    let (pt_ids, entity_ids) = geom
        .insert_slot(
            &args.variant,
            &pts,
            width_cm,
            arc_opts,
            args.construction,
            || alloc_sketch_id(doc),
        )
        .map_err(sketch_err)?;
    Ok(composite_reply("slot", pt_ids, entity_ids))
}

fn slot_arc_options(
    doc: &PartDocument,
    args: &AddSketchEntityArgs,
) -> Result<(bool, f64), DomainError> {
    let sweep = eval_angle_rad(doc, &args.end_angle, std::f64::consts::FRAC_PI_2)?;
    Ok((args.variant != "arc" || args.ccw, sweep))
}

fn add_equation_curve(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let mut reserved = reserve_batch(doc, 3)?;
    let (id, pt_ids) = geom
        .insert_equation_curve(
            &args.variant,
            (&args.x_expr, &args.y_expr),
            [args.t0, args.t1],
            args.construction,
            doc.parameters(),
            || next_reserved(&mut reserved),
        )
        .map_err(sketch_err)?;
    Ok(single_curve_reply("equationCurve", id, pt_ids))
}

/// A bridge needs identities for its spline, two relations, and at most four inner vertices.
const BRIDGE_IDS: usize = 7;

fn add_bridge_curve(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let [ref_a, ref_b] = bridge_curve_refs(args)?;
    let pts = extract_points(doc, args)?;
    let pick_a = pts.first().copied().unwrap_or([0.0, 0.0]);
    let pick_b = pts.get(1).copied().unwrap_or(pick_a);
    let projected = projected_points(doc, args)?;
    let mut reserved = reserve_batch(doc, BRIDGE_IDS)?;
    let made = geom.insert_bridge_curve(
        [(ref_a, pick_a), (ref_b, pick_b)],
        args.construction,
        (doc.parameters(), &projected),
        || next_reserved(&mut reserved),
    );
    let (id, pt_ids) = made.map_err(sketch_err)?;
    Ok(single_curve_reply("bridgeCurve", id, pt_ids))
}

/// The points of the sketch that follow a source in the model.
fn projected_points(
    doc: &PartDocument,
    args: &AddSketchEntityArgs,
) -> Result<Vec<SketchEntityId>, DomainError> {
    let sketch = resolve_sketch_id(doc, args.sketch_index)?;
    let placed = doc.sketches().get(sketch).map_err(sketch_err)?;
    let links = placed.geometry_projections().iter();
    Ok(links.flat_map(|link| link.points.clone()).collect())
}

fn bridge_curve_refs(args: &AddSketchEntityArgs) -> Result<[SketchEntityId; 2], DomainError> {
    let refs = args.entity_refs.as_deref().unwrap_or_default();
    if refs.len() < 2 {
        return Err(sketch_err(
            "bridgeCurve entityRefs: expected at least 2 existing curve entity IDs",
        ));
    }
    Ok([SketchEntityId(refs[0]), SketchEntityId(refs[1])])
}

fn add_rectangle(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let pts = extract_points(doc, args)?;
    let (pt_ids, entity_ids) = geom
        .insert_rectangle(&args.variant, &pts, args.construction, || {
            alloc_sketch_id(doc)
        })
        .map_err(sketch_err)?;
    Ok(composite_reply("rectangle", pt_ids, entity_ids))
}

fn add_polyline(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let pts = extract_points(doc, args)?;
    let (pt_ids, entity_ids) = geom
        .insert_polyline(&pts, args.closed, args.construction, || {
            alloc_sketch_id(doc)
        })
        .map_err(sketch_err)?;
    Ok(composite_reply("polyline", pt_ids, entity_ids))
}

fn add_spline(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let pt_ids = allocate_point_list(doc, geom, &extract_points(doc, args)?)?;
    let sid = alloc_sketch_id(doc).map_err(sketch_err)?;
    let is_cv = args.kind == "controlSpline" || args.variant == "control";
    let res = if is_cv {
        geom.add_control_spline(sid.0, pt_ids.clone(), args.closed)
    } else {
        geom.add_interpolation_spline(sid.0, pt_ids.clone(), args.closed, &args.fit_method)
    };
    res.map_err(sketch_err)?;
    Ok(single_curve_reply(&args.kind, sid, pt_ids))
}

fn allocate_point_list(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    pts: &[[f64; 2]],
) -> Result<Vec<SketchEntityId>, DomainError> {
    let mut ids = Vec::with_capacity(pts.len());
    for &pos in pts {
        let pid = alloc_sketch_id(doc).map_err(sketch_err)?;
        geom.add_defining_point(pid, pos).map_err(sketch_err)?;
        ids.push(pid);
    }
    Ok(ids)
}

fn add_ellipse(
    doc: &mut PartDocument,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<AddSketchEntityResult, DomainError> {
    let center = *extract_points(doc, args)?
        .first()
        .ok_or_else(|| sketch_err("ellipse requires center point"))?;
    let radii = [
        size_cm(doc, "majorRadius", &args.major_radius)?,
        size_cm(doc, "minorRadius", &args.minor_radius)?,
    ];
    let cid = alloc_sketch_id(doc).map_err(sketch_err)?;
    let eid = alloc_sketch_id(doc).map_err(sketch_err)?;
    geom.add_defining_point(cid, center).map_err(sketch_err)?;
    geom.add_ellipse_raw(eid.0, cid, ellipse_axis(args.axis.as_deref()), radii)
        .map_err(sketch_err)?;
    Ok(single_curve_reply("ellipse", eid, vec![cid]))
}

fn ellipse_axis(raw: Option<&[f64]>) -> [f64; 2] {
    match raw {
        Some([dx, dy, ..]) if dx.hypot(*dy) > 0.0 => [*dx, *dy],
        _ => [1.0, 0.0],
    }
}

fn single_curve_reply(
    kind: &str,
    id: SketchEntityId,
    pt_ids: Vec<SketchEntityId>,
) -> AddSketchEntityResult {
    AddSketchEntityResult {
        entity_id: id.0,
        kind: kind.into(),
        point_i_ds: Some(pt_ids.into_iter().map(|p| p.0).collect()),
        entity_i_ds: Some(vec![id.0]),
        ..AddSketchEntityResult::default()
    }
}

fn composite_reply(
    kind: &str,
    pt_ids: Vec<SketchEntityId>,
    entity_ids: Vec<SketchEntityId>,
) -> AddSketchEntityResult {
    let primary = entity_ids.first().map_or(0, |id| id.0);
    AddSketchEntityResult {
        entity_id: primary,
        kind: kind.into(),
        point_i_ds: Some(pt_ids.into_iter().map(|p| p.0).collect()),
        entity_i_ds: Some(entity_ids.into_iter().map(|e| e.0).collect()),
        ..AddSketchEntityResult::default()
    }
}

fn eval_angle_rad(doc: &PartDocument, raw: &str, fallback_rad: f64) -> Result<f64, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(fallback_rad);
    }
    let qty = doc
        .parameters()
        .evaluate_expression(trimmed)
        .map_err(|e| sketch_err(format!("angle expression {trimmed:?}: {e}")))?;
    match qty.dimension {
        Dimension::Angle => Ok(qty.value),
        Dimension::Unitless => Ok(qty.value.to_radians()),
        _ => Err(sketch_err(format!(
            "angle expression {trimmed:?}: expected Angle dimension"
        ))),
    }
}

fn alloc_sketch_id(doc: &mut PartDocument) -> Result<SketchEntityId, SketchError> {
    doc.base_mut()
        .reservations_mut()
        .allocate()
        .map(SketchEntityId)
        .map_err(|e| SketchError::Definition(e.to_string()))
}

fn reserve_batch(doc: &mut PartDocument, count: usize) -> Result<Vec<SketchEntityId>, DomainError> {
    (0..count)
        .map(|_| {
            doc.base_mut()
                .reservations_mut()
                .allocate()
                .map(SketchEntityId)
                .map_err(DomainError::from)
        })
        .collect()
}

fn next_reserved(pool: &mut Vec<SketchEntityId>) -> Result<SketchEntityId, SketchError> {
    pool.pop()
        .ok_or_else(|| SketchError::Definition("reserved sketch ID pool exhausted".into()))
}

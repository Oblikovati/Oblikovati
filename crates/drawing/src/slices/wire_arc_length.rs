// SPDX-License-Identifier: GPL-2.0-only
//! `drawingDimensions.addArcLength`: the length along the arc at a pick (#4399).

use super::{
    wire::{decode_json, encode_json, wire_err},
    wire_dimensions::{DimensionTarget, add_dimension, next_dim_name, safe_scale},
    wire_dimensions_ext::require_finite_coords,
    wire_radial_dimensions::point_on,
    wire_view_geom::extract_view_geometry,
};
use crate::{
    model::{DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument, DrawingEdgeAnchor},
    models::DrawingModels,
    presentation::SheetArc,
};
use oblikovati_api::wire::{
    AddArcLengthDimensionArgs, DimensionResult, METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH,
};
use oblikovati_foundation::DomainError;

const TEXT_OFFSET_MM: f64 = 6.0;

pub(super) fn handle_add_arc_length(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddArcLengthDimensionArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH, json)?;
    let pick = [args.pick_xmm, args.pick_ymm];
    require_finite_coords("addArcLength", &pick)?;
    let name = next_dim_name(doc, doc.active_sheet(), &args.name);
    let target = DimensionTarget::find(doc, models, &args.view_name)?;
    let (arc, on) = match target.circular_edge(&args.edge_key)? {
        Some((arc, on)) => (arc, Some(on)),
        None => nearest_arc(&target, pick)?,
    };
    let dim = arc_length(name, &target, (arc, on), pick);
    let dimension = add_dimension(doc, models, dim)?;
    encode_json(&DimensionResult { dimension })
}

fn arc_length(
    name: String,
    target: &DimensionTarget<'_>,
    (arc, on): (SheetArc, Option<DrawingEdgeAnchor>),
    pick: [f64; 2],
) -> DrawingDimensionDefinition {
    let tip = point_on(arc.center_mm, arc.radius_mm, pick);
    let len = (arc.radius_mm / safe_scale(target.view.scale)) * arc.sweep_rad;
    let text = tip.map(|value| value + TEXT_OFFSET_MM);
    let kind = DrawingDimensionKind::LinearAligned;
    let view = target.view.name.clone();
    let mut dim = DrawingDimensionDefinition::new(name, view, kind, arc.center_mm, tip, text, len);
    (dim.wire_type, dim.start_on) = (Some("arcLength".into()), on);
    dim
}

/// The arc of the model or of a sketch on the view. An arc of a sketch has no model edge.
fn nearest_arc(
    target: &DimensionTarget<'_>,
    pick: [f64; 2],
) -> Result<(SheetArc, Option<DrawingEdgeAnchor>), DomainError> {
    let geometry = extract_view_geometry(target.views, target.view, target.models)?;
    let arc = nearest_view_arc(&geometry.arcs, pick)
        .ok_or_else(|| missing_arc_error(&target.view.name, pick))?;
    let shown = SheetArc {
        center_mm: arc.center_mm,
        radius_mm: arc.radius_mm,
        sweep_rad: arc.sweep_rad,
    };
    let on = target
        .edges
        .as_ref()
        .and_then(|e| e.edge_of_arc(shown, arc.middle_mm()));
    Ok((shown, on))
}

fn nearest_view_arc(
    arcs: &[super::wire_view_geom::ViewArc],
    pick: [f64; 2],
) -> Option<super::wire_view_geom::ViewArc> {
    arcs.iter().copied().min_by(|a, b| {
        a.distance_to_point(pick)
            .total_cmp(&b.distance_to_point(pick))
    })
}

fn missing_arc_error(view: &str, pick: [f64; 2]) -> DomainError {
    wire_err(
        "addArcLength",
        format!(
            "view {view:?} with a circular or arc curve near {pick:?}, found 0 circular/arc curves"
        ),
    )
}

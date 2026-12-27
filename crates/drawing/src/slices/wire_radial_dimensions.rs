// SPDX-License-Identifier: GPL-2.0-only
//! `drawingDimensions.addRadial`: the radius or the diameter of the circle at a pick (#4399).

use super::{
    wire::{decode_json, wire_err},
    wire_dimensions::DimensionTarget,
    wire_dimensions_ext::require_finite_coords,
    wire_edge_picks::text_position,
    wire_view_geom::extract_view_geometry,
};
use crate::model::{DrawingDimensionDefinition, DrawingDimensionKind, DrawingEdgeAnchor};
use oblikovati_api::wire::{AddRadialDimensionArgs, METHOD_DRAWING_DIMENSIONS_ADD_RADIAL};
use oblikovati_foundation::DomainError;

const TEXT_OFFSET_MM: f64 = 8.0;

/// A circle on the sheet, and its edge when it is a circle of the model.
struct PickedCircle {
    center_mm: [f64; 2],
    radius_mm: f64,
    edge: Option<DrawingEdgeAnchor>,
}

pub(super) fn decode_radial(json: &str) -> Result<AddRadialDimensionArgs, DomainError> {
    let args: AddRadialDimensionArgs = decode_json(METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, json)?;
    require_finite_coords("addRadial", &[args.pick_xmm, args.pick_ymm])?;
    Ok(args)
}

pub(super) fn build_radial_dim(
    name: String,
    target: &DimensionTarget<'_>,
    args: &AddRadialDimensionArgs,
) -> Result<DrawingDimensionDefinition, DomainError> {
    let is_diameter = parse_is_diameter(&args.type_)?;
    let pick = [args.pick_xmm, args.pick_ymm];
    let text = text_position(args.text_xmm.as_deref(), args.text_ymm.as_deref())?;
    let circle =
        named_circle(target, &args.edge_key)?.map_or_else(|| circle_at(target, pick), Ok)?;
    let tip = point_toward(&circle, pick);
    let text = text.unwrap_or(tip.map(|v| v + TEXT_OFFSET_MM));
    let val = (circle.radius_mm / target.view.scale) * if is_diameter { 2.0 } else { 1.0 };
    let (view, kind) = (target.view.name.clone(), DrawingDimensionKind::Radius);
    let mut dim =
        DrawingDimensionDefinition::new(name, view, kind, circle.center_mm, tip, text, val);
    (dim.wire_type, dim.start_on) = (is_diameter.then(|| "diameter".into()), circle.edge);
    Ok(dim)
}

fn parse_is_diameter(raw: &str) -> Result<bool, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "radius" => Ok(false),
        "diameter" => Ok(true),
        other => {
            let expected = format!("radius|diameter, got {other:?}");
            Err(wire_err("dimensionType", expected))
        }
    }
}

fn named_circle(
    target: &DimensionTarget<'_>,
    key: &str,
) -> Result<Option<PickedCircle>, DomainError> {
    let edge = target.circular_edge(key)?;
    Ok(edge.map(|(arc, edge)| PickedCircle {
        center_mm: arc.center_mm,
        radius_mm: arc.radius_mm,
        edge: Some(edge),
    }))
}

/// The nearest circle of the model or of a sketch on the view.
fn circle_at(target: &DimensionTarget<'_>, pick: [f64; 2]) -> Result<PickedCircle, DomainError> {
    let geometry = extract_view_geometry(target.views, target.view, target.models)?;
    let arc = nearest_circle_arc(&geometry.arcs, pick)
        .ok_or_else(|| missing_circle_err(&target.view.name, pick))?;
    let on_arc = point_on(arc.center_mm, arc.radius_mm, pick);
    let edge = target
        .edges
        .as_ref()
        .and_then(|e| e.circle_at(arc.center_mm, on_arc));
    Ok(PickedCircle {
        center_mm: arc.center_mm,
        radius_mm: arc.radius_mm,
        edge,
    })
}

fn nearest_circle_arc(
    arcs: &[super::wire_view_geom::ViewArc],
    pick: [f64; 2],
) -> Option<super::wire_view_geom::ViewArc> {
    arcs.iter().copied().min_by(|a, b| {
        a.distance_to_point(pick)
            .total_cmp(&b.distance_to_point(pick))
    })
}

fn missing_circle_err(view: &str, pick: [f64; 2]) -> DomainError {
    wire_err(
        "addRadial",
        format!("view {view:?} with a circle near {pick:?}, found none"),
    )
}

fn point_toward(circle: &PickedCircle, pick: [f64; 2]) -> [f64; 2] {
    point_on(circle.center_mm, circle.radius_mm, pick)
}

/// The point of a circle in the direction of `toward`; a pick at the centre has no direction, and
/// the arrow then points to the upper right.
pub(super) fn point_on(center: [f64; 2], radius: f64, toward: [f64; 2]) -> [f64; 2] {
    let from = [toward[0] - center[0], toward[1] - center[1]];
    let length = from[0].hypot(from[1]);
    let direction = if length > crate::tolerances::GEOM_EPS {
        from.map(|value| value / length)
    } else {
        [std::f64::consts::FRAC_1_SQRT_2; 2]
    };
    [0, 1].map(|k| center[k] + radius * direction[k])
}

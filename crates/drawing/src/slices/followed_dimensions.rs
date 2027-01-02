// SPDX-License-Identifier: GPL-2.0-only
//! Dimensions that follow the model: positions and values from the edges as they are now (#4399).
//!
//! The document keeps the anchors and the last known values. Each reader (the wire API, the DXF
//! file, the sheet) asks here, thus a change of the model needs no edit of the drawing and no undo
//! step in it.

use super::{
    wire_dimensions_ext::angle_between_picked_segments,
    wire_dimensions_fmt::{measure_linear_mm, wire_kind_str},
    wire_view_geom::ViewSegment,
};
use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingDimensionDefinition, DrawingDimensionKind,
        DrawingDocument, DrawingEdgeAnchor,
    },
    models::DrawingModels,
    presentation::ModelEdges,
};
use oblikovati_foundation::{PlanarArc, PlanarCurve};
use std::collections::BTreeMap;

/// A dimension as the sheet shows it now.
pub(super) struct FollowedDimension {
    pub dimension: DrawingDimensionDefinition,
    /// Why the dimension shows its last known value and not the model.
    pub lost: Option<String>,
}

/// The edges of the views that have a dimension with an anchor; each view is projected one time.
type EdgesByView<'a> = BTreeMap<&'a str, Result<ModelEdges<'a>, String>>;

/// All general dimensions of a sheet, in the order of the document.
pub(super) fn followed_dimensions(
    doc: &DrawingDocument,
    sheet: usize,
    models: &DrawingModels<'_>,
) -> Vec<FollowedDimension> {
    let mut edges = EdgesByView::new();
    let views = &doc.sheets()[sheet].views;
    doc.dimensions_on_sheet(sheet)
        .into_iter()
        .map(|dim| follow_with_cache(dim, views, models, &mut edges))
        .collect()
}

fn follow_with_cache<'a>(
    dim: &'a DrawingDimensionDefinition,
    views: &'a [DrawingBaseViewDefinition],
    models: &DrawingModels<'_>,
    cache: &mut EdgesByView<'a>,
) -> FollowedDimension {
    if dim.start_on.is_none() && dim.end_on.is_none() {
        return kept(dim, None);
    }
    let name = dim.view_name.as_str();
    match cache
        .entry(name)
        .or_insert_with(|| edges_of(views, name, models))
    {
        Ok(edges) => follow(dim, edges),
        Err(cause) => kept(dim, Some(cause.clone())),
    }
}

/// One dimension of a sheet as it is now.
pub(super) fn followed_dimension(
    doc: &DrawingDocument,
    sheet: usize,
    models: &DrawingModels<'_>,
    dimension: &DrawingDimensionDefinition,
) -> DrawingDimensionDefinition {
    let mut all = followed_dimensions(doc, sheet, models).into_iter();
    all.find_map(|now| (now.dimension.name == dimension.name).then_some(now.dimension))
        .unwrap_or_else(|| dimension.clone())
}

pub(super) fn edges_of<'a>(
    views: &'a [DrawingBaseViewDefinition],
    name: &str,
    models: &DrawingModels<'_>,
) -> Result<ModelEdges<'a>, String> {
    let view = views.iter().find(|view| view.name == name);
    let view = view.ok_or_else(|| format!("view {name:?}: expected a view on the sheet"))?;
    let edges = models.edges(views, view);
    let edges = edges.map_err(|cause| cause.to_string())?;
    edges.ok_or_else(|| "model of the view: expected an open part or assembly".to_owned())
}

fn kept(dimension: &DrawingDimensionDefinition, lost: Option<String>) -> FollowedDimension {
    let dimension = dimension.clone();
    FollowedDimension { dimension, lost }
}

pub(super) fn follow(
    dimension: &DrawingDimensionDefinition,
    edges: &ModelEdges<'_>,
) -> FollowedDimension {
    let mut now = dimension.clone();
    match follow_by_kind(&mut now, edges) {
        Ok(()) => {
            move_text(&mut now, dimension);
            FollowedDimension {
                dimension: now,
                lost: None,
            }
        }
        Err(cause) => kept(dimension, Some(cause)),
    }
}

fn follow_by_kind(
    now: &mut DrawingDimensionDefinition,
    edges: &ModelEdges<'_>,
) -> Result<(), String> {
    match wire_kind_str(now) {
        "radius" | "diameter" => follow_circle(now, edges),
        "arcLength" => follow_arc(now, edges),
        "angular" => follow_angle(now, edges),
        _ => follow_length(now, edges),
    }
}

/// The two ends on the view plane give the length of the model. An end without an edge has only a
/// sheet position, thus the length is then the distance on the sheet.
fn follow_length(
    now: &mut DrawingDimensionDefinition,
    edges: &ModelEdges<'_>,
) -> Result<(), String> {
    let start = move_end(&mut now.anchor_start_mm, now.start_on.as_ref(), edges)?;
    let end = move_end(&mut now.anchor_end_mm, now.end_on.as_ref(), edges)?;
    now.model_value_mm = match (start, end) {
        (Some(start), Some(end)) => measure_linear_mm(now.kind, start, end, 0.1),
        _ => measure_linear_mm(
            now.kind,
            now.anchor_start_mm,
            now.anchor_end_mm,
            edges.scale(),
        ),
    };
    Ok(())
}

/// Returns the point on the view plane, in model centimetres. A point in a removed part of a break
/// has no sheet position; its last position stays, but its value is still correct.
pub(super) fn move_end(
    end: &mut [f64; 2],
    anchor: Option<&DrawingEdgeAnchor>,
    edges: &ModelEdges<'_>,
) -> Result<Option<[f64; 2]>, String> {
    let Some(anchor) = anchor else {
        return Ok(None);
    };
    let point = edges.point_of(anchor).ok_or_else(|| lost_edge(anchor))?;
    *end = edges.place(point).unwrap_or(*end);
    Ok(Some(point))
}

fn follow_circle(
    now: &mut DrawingDimensionDefinition,
    edges: &ModelEdges<'_>,
) -> Result<(), String> {
    let Some(circle) = move_circle(now, edges)? else {
        return Ok(());
    };
    let radius = circle.radii[0] * 10.0;
    let is_diameter = wire_kind_str(now) == "diameter";
    now.model_value_mm = if is_diameter { 2.0 * radius } else { radius };
    Ok(())
}

fn follow_arc(now: &mut DrawingDimensionDefinition, edges: &ModelEdges<'_>) -> Result<(), String> {
    if let Some(arc) = move_circle(now, edges)? {
        now.model_value_mm = arc.radii[0] * 10.0 * arc.sweep.abs();
    }
    Ok(())
}

/// Put the centre and the tip on the circular edge as it is now; `None` without an edge.
fn move_circle(
    now: &mut DrawingDimensionDefinition,
    edges: &ModelEdges<'_>,
) -> Result<Option<PlanarArc>, String> {
    let Some(anchor) = now.start_on.as_ref() else {
        return Ok(None);
    };
    let circle = circular_edge(anchor, edges)?;
    let from = [0, 1].map(|k| now.anchor_end_mm[k] - now.anchor_start_mm[k]);
    let length = from[0].hypot(from[1]);
    let center = edges.place(circle.center).unwrap_or(now.anchor_start_mm);
    let radius = circle.radii[0] * 10.0 * edges.scale();
    now.anchor_start_mm = center;
    now.anchor_end_mm = [0, 1].map(|k| center[k] + from[k] / length * radius);
    Ok(Some(circle))
}

fn circular_edge(anchor: &DrawingEdgeAnchor, edges: &ModelEdges<'_>) -> Result<PlanarArc, String> {
    match edges.curve(anchor) {
        Some(PlanarCurve::Arc(arc)) if arc.is_circular() => Ok(*arc),
        Some(_) => Err(format!(
            "edge {:?}: expected a circle in the view",
            anchor.edge_key
        )),
        None => Err(lost_edge(anchor)),
    }
}

fn follow_angle(
    now: &mut DrawingDimensionDefinition,
    edges: &ModelEdges<'_>,
) -> Result<(), String> {
    let (Some(first), Some(second)) = (now.start_on.clone(), now.end_on.clone()) else {
        return Ok(());
    };
    let sides = [straight(edges, &first)?, straight(edges, &second)?];
    let start = move_end(&mut now.anchor_start_mm, Some(&first), edges)?;
    let end = move_end(&mut now.anchor_end_mm, Some(&second), edges)?;
    if let (Some(start), Some(end)) = (start, end) {
        let angle = angle_between_picked_segments(sides[0], sides[1], start, end);
        now.value_deg = angle.map_err(|cause| cause.to_string())?;
    }
    Ok(())
}

fn straight(edges: &ModelEdges<'_>, anchor: &DrawingEdgeAnchor) -> Result<ViewSegment, String> {
    match edges.curve(anchor) {
        Some(PlanarCurve::Segment { start, end }) => Ok(ViewSegment {
            start: *start,
            end: *end,
            hidden: false,
        }),
        Some(_) => Err(format!(
            "edge {:?}: expected a straight edge",
            anchor.edge_key
        )),
        None => Err(lost_edge(anchor)),
    }
}

fn lost_edge(anchor: &DrawingEdgeAnchor) -> String {
    format!("edge {:?}: expected an edge of the model", anchor.edge_key)
}

/// The text keeps its position relative to the middle of the two ends.
fn move_text(now: &mut DrawingDimensionDefinition, before: &DrawingDimensionDefinition) {
    for k in 0..2 {
        let start = now.anchor_start_mm[k] - before.anchor_start_mm[k];
        let end = now.anchor_end_mm[k] - before.anchor_end_mm[k];
        // The text of a radius or an arc is at its arrow and not between the centre and the arrow.
        let is_at_arrow =
            now.kind == DrawingDimensionKind::Radius || wire_kind_str(now) == "arcLength";
        let moved = if is_at_arrow {
            end
        } else {
            0.5 * (start + end)
        };
        now.text_position_mm[k] += moved;
        if let Some(line) = &mut now.line_through_mm {
            line[k] += moved;
        }
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! The named model edges of one view, to find what a dimension measures and to follow it (#4399).

use super::{
    breaks::place_with_breaks,
    center,
    model_curves::{frame_of, projection_of},
};
use crate::{
    model::{DrawingBaseViewDefinition, DrawingEdgeAnchor, DrawingEdgeSpot},
    models::PlacedPart,
    projection::proj_err,
    tolerances::GEOM_EPS,
    view_frame::SheetPlacement,
};
use oblikovati_foundation::{DomainError, PlanarArc, PlanarCurve};
use oblikovati_part::EvaluatedPart;

/// Clients send positions that they read from `drawingViews.curves` with rounded digits.
pub(super) const ANCHOR_REACH_MM: f64 = 1.0e-2; // tol:pick — the largest distance between a sent point and its edge

/// A circular edge as the sheet shows it. The swept angle has no sign.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SheetArc {
    pub center_mm: [f64; 2],
    pub radius_mm: f64,
    pub sweep_rad: f64,
}

/// The edges are on the view plane in model centimetres, without the breaks of the view: a break
/// makes the picture shorter, but not the part.
pub(crate) struct ModelEdges<'a> {
    views: &'a [DrawingBaseViewDefinition],
    view: &'a DrawingBaseViewDefinition,
    edges: Vec<(String, PlanarCurve)>,
}

fn project_named_edges(
    model_view: &DrawingBaseViewDefinition,
    view: &DrawingBaseViewDefinition,
    parts: &[PlacedPart<'_>],
) -> Result<Vec<(String, PlanarCurve)>, DomainError> {
    let placed: Vec<_> = parts.iter().map(|one| (one.part, one.place)).collect();
    let center = model_view.model_center(EvaluatedPart::transformed_bounds_center(&placed)?);
    let frame = projection_of(frame_of(model_view)?, center);
    let deflection = crate::DISPLAY_MESH.chord_error / view.scale / 10.0;
    let raw = EvaluatedPart::named_edge_curves(&placed, frame, deflection)?;
    Ok(raw
        .into_iter()
        .map(|(i, key, curve)| (parts[i].edge_name(key), curve))
        .collect())
}

fn arc_within_reach(own: SheetArc, drawn: SheetArc) -> bool {
    let gaps = [
        distance(own.center_mm, drawn.center_mm),
        (own.radius_mm - drawn.radius_mm).abs(),
        (own.sweep_rad - drawn.sweep_rad).abs() * own.radius_mm,
    ];
    gaps.iter().all(|gap| *gap <= ANCHOR_REACH_MM)
}

impl<'a> ModelEdges<'a> {
    pub(crate) fn of_view(
        views: &'a [DrawingBaseViewDefinition],
        view: &'a DrawingBaseViewDefinition,
        parts: &[PlacedPart<'_>],
    ) -> Result<Self, DomainError> {
        let shown = Self {
            views,
            view,
            edges: Vec::new(),
        };
        let model_view = shown.model_view()?;
        if model_view.draft_size_mm.is_some() {
            return Ok(shown);
        }
        let edges = project_named_edges(model_view, view, parts)?;
        Ok(Self { edges, ..shown })
    }

    /// A detail has no projection of its own: it enlarges the view at the end of its parents.
    fn model_view(&self) -> Result<&'a DrawingBaseViewDefinition, DomainError> {
        let mut view = self.view;
        for _ in self.views {
            if view.detail.is_none() {
                return Ok(view);
            }
            view = self.parent_of(view).ok_or_else(|| {
                let expected = format!("a parent of view {:?} on the sheet", view.name);
                proj_err(
                    "parentView",
                    format!("{expected}, got {:?}", view.parent_view),
                )
            })?;
        }
        let cause = format!(
            "a parent chain without a loop, got view {:?}",
            self.view.name
        );
        Err(proj_err("detail", cause))
    }

    fn parent_of(&self, view: &DrawingBaseViewDefinition) -> Option<&'a DrawingBaseViewDefinition> {
        let name = view.parent_view.as_deref()?;
        self.views.iter().find(|parent| parent.name == name)
    }

    pub(crate) fn scale(&self) -> f64 {
        self.view.scale
    }

    /// The sheet position of a point of the view plane; `None` in a removed part of a break.
    pub(crate) fn place(&self, point: [f64; 2]) -> Option<[f64; 2]> {
        self.place_on(self.view, point)
    }

    // `model_view` refused a loop of parents before a value of this type exists.
    fn place_on(&self, view: &DrawingBaseViewDefinition, point: [f64; 2]) -> Option<[f64; 2]> {
        let placed = match &view.detail {
            None => SheetPlacement::of_view(view).place(point),
            Some(spec) => {
                let parent = self.parent_of(view)?;
                let at = self.place_on(parent, point)?;
                let (to, from, ratio) = (center(view), center(parent), view.scale / parent.scale);
                [0, 1].map(|k| to[k] + (at[k] - from[k] - spec.fence_center_mm[k]) * ratio)
            }
        };
        place_with_breaks(view, placed)
    }

    /// The edge end, the centre, or the point on a straight edge that is at a sheet position.
    pub(crate) fn anchor_at(&self, at: [f64; 2]) -> Option<DrawingEdgeAnchor> {
        // An edge along the view direction is one point: the edges that end there are the better
        // choice, because they show what the point is.
        let shown = self.edges.iter().filter(|(_, curve)| !is_end_on(curve));
        let ends = shown.flat_map(|(key, curve)| {
            let on_edge = move |(spot, point)| (key, spot, point);
            spots(curve).into_iter().map(on_edge)
        });
        let near = ends
            .filter_map(|(key, spot, point)| Some((distance(self.place(point)?, at), key, spot)));
        // `min_by` keeps the first of equal distances, thus the edge nearest to the viewer.
        let best = near.min_by(|(a, ..), (b, ..)| quantized(*a).cmp(&quantized(*b)));
        match best {
            Some((gap, key, spot)) if gap <= ANCHOR_REACH_MM => Some(anchor(key, spot)),
            _ => self.anchor_along(at, |_| true),
        }
    }

    /// The point on a straight edge that is at a sheet position and has the direction of `line`.
    pub(crate) fn anchor_on_line(
        &self,
        at: [f64; 2],
        line: [[f64; 2]; 2],
    ) -> Option<DrawingEdgeAnchor> {
        self.anchor_along(at, |edge| {
            edge.iter()
                .all(|end| line_distance(*end, line) <= ANCHOR_REACH_MM)
        })
    }

    fn anchor_along(
        &self,
        at: [f64; 2],
        accepts: impl Fn([[f64; 2]; 2]) -> bool,
    ) -> Option<DrawingEdgeAnchor> {
        self.edges.iter().find_map(|(key, curve)| {
            let PlanarCurve::Segment { start, end } = curve else {
                return None;
            };
            let edge = [self.place(*start)?, self.place(*end)?];
            let along = fraction_at(at, edge)?;
            let point = mix(*start, *end, along);
            let near = distance(self.place(point)?, at) <= ANCHOR_REACH_MM;
            (near && accepts(edge)).then(|| anchor(key, DrawingEdgeSpot::Along(along)))
        })
    }

    /// The position of an anchor on the view plane; `None` when the model lost the edge.
    pub(crate) fn point_of(&self, anchor: &DrawingEdgeAnchor) -> Option<[f64; 2]> {
        match (self.curve(anchor)?, anchor.spot) {
            (PlanarCurve::Segment { start, end }, DrawingEdgeSpot::Along(along)) => {
                Some(mix(*start, *end, along))
            }
            (curve, spot) => spots(curve)
                .into_iter()
                .find_map(|(found, point)| (found == spot).then_some(point)),
        }
    }

    pub(crate) fn curve(&self, anchor: &DrawingEdgeAnchor) -> Option<&PlanarCurve> {
        let mut edges = self.edges.iter();
        edges.find_map(|(key, curve)| (*key == anchor.edge_key).then_some(curve))
    }

    /// All edges with their keys, the edge nearest to the viewer first.
    pub(crate) fn named(&self) -> impl Iterator<Item = (&str, &PlanarCurve)> {
        self.edges.iter().map(|(key, curve)| (key.as_str(), curve))
    }

    fn curve_named(&self, key: &str) -> Option<&PlanarCurve> {
        self.named()
            .find_map(|(own, curve)| (own == key).then_some(curve))
    }

    /// The place on the edge `key` that is nearest to a sheet position: an end, a centre, or a point
    /// of a straight edge. `None` when the view does not have the edge.
    pub(crate) fn place_on_edge(
        &self,
        key: &str,
        at: [f64; 2],
    ) -> Option<(DrawingEdgeAnchor, [f64; 2])> {
        let curve = self.curve_named(key)?;
        let along = self.nearest_along(curve, at);
        let from = along.map_or(at, |(_, place)| place);
        let ends = spots(curve).into_iter();
        let ends = ends.filter_map(|(spot, point)| Some((spot, self.place(point)?)));
        let gap = |place: [f64; 2]| quantized(distance(place, from));
        let near = ends.min_by_key(|(_, place)| gap(*place));
        let is_end = near.is_some_and(|(_, place)| distance(place, from) <= ANCHOR_REACH_MM);
        let (spot, place) = if is_end { near? } else { along.or(near)? };
        Some((anchor(key, spot), place))
    }

    fn nearest_along(
        &self,
        curve: &PlanarCurve,
        at: [f64; 2],
    ) -> Option<(DrawingEdgeSpot, [f64; 2])> {
        let PlanarCurve::Segment { start, end } = curve else {
            return None;
        };
        let along = fraction_at(at, [self.place(*start)?, self.place(*end)?])?;
        let place = self.place(mix(*start, *end, along))?;
        Some((DrawingEdgeSpot::Along(along), place))
    }

    /// The ends of the straight edge `key` on the sheet.
    pub(crate) fn line_of(&self, key: &str) -> Option<[[f64; 2]; 2]> {
        match self.curve_named(key)? {
            PlanarCurve::Segment { start, end } => Some([self.place(*start)?, self.place(*end)?]),
            _ => None,
        }
    }

    /// The circular edge `key` on the sheet, and the anchor of its centre.
    pub(crate) fn arc_of(&self, key: &str) -> Option<(SheetArc, DrawingEdgeAnchor)> {
        let PlanarCurve::Arc(arc) = self.curve_named(key)? else {
            return None;
        };
        Some((self.sheet_arc(*arc)?, anchor(key, DrawingEdgeSpot::Center)))
    }

    fn sheet_arc(&self, arc: PlanarArc) -> Option<SheetArc> {
        let shown = SheetArc {
            center_mm: self.place(arc.center)?,
            radius_mm: arc.radii[0] * self.view.scale * 10.0,
            sweep_rad: arc.sweep.abs(),
        };
        arc.is_circular().then_some(shown)
    }

    /// The edge that is a drawn arc: with its centre, its radius, its length, and its middle.
    pub(crate) fn edge_of_arc(
        &self,
        drawn: SheetArc,
        middle: [f64; 2],
    ) -> Option<DrawingEdgeAnchor> {
        self.edges
            .iter()
            .find_map(|(key, curve)| self.match_arc_edge(key, curve, drawn, middle))
    }

    fn match_arc_edge(
        &self,
        key: &str,
        curve: &PlanarCurve,
        drawn: SheetArc,
        middle: [f64; 2],
    ) -> Option<DrawingEdgeAnchor> {
        let PlanarCurve::Arc(arc) = curve else {
            return None;
        };
        let own = self.sheet_arc(*arc)?;
        let own_middle = self.place(arc.point_at(arc.start + 0.5 * arc.sweep))?;
        let is_there = arc.is_closed() || distance(own_middle, middle) <= ANCHOR_REACH_MM;
        (is_there && arc_within_reach(own, drawn)).then(|| anchor(key, DrawingEdgeSpot::Center))
    }

    /// The circular edge with its centre and one more point at these sheet positions.
    pub(crate) fn circle_at(&self, center: [f64; 2], tip: [f64; 2]) -> Option<DrawingEdgeAnchor> {
        self.edges.iter().find_map(|(key, curve)| {
            let PlanarCurve::Arc(arc) = curve else {
                return None;
            };
            let radius = arc.radii[0] * self.view.scale * 10.0;
            let is_same = arc.is_circular()
                && distance(self.place(arc.center)?, center) <= ANCHOR_REACH_MM
                && (distance(center, tip) - radius).abs() <= ANCHOR_REACH_MM;
            is_same.then(|| anchor(key, DrawingEdgeSpot::Center))
        })
    }
}

fn anchor(edge_key: &str, spot: DrawingEdgeSpot) -> DrawingEdgeAnchor {
    DrawingEdgeAnchor {
        edge_key: edge_key.to_owned(),
        spot,
    }
}

fn is_end_on(curve: &PlanarCurve) -> bool {
    matches!(curve, PlanarCurve::Segment { start, end } if distance(*start, *end) <= GEOM_EPS)
}

fn spots(curve: &PlanarCurve) -> Vec<(DrawingEdgeSpot, [f64; 2])> {
    use DrawingEdgeSpot::{Center, End, Start};
    match curve {
        PlanarCurve::Segment { start, end } => vec![(Start, *start), (End, *end)],
        PlanarCurve::Arc(arc) if arc.is_closed() => vec![(Center, arc.center)],
        PlanarCurve::Arc(arc) => vec![
            (Start, arc.point_at(arc.start)),
            (End, arc.point_at(arc.end())),
            (Center, arc.center),
        ],
        PlanarCurve::Path(points) => match (points.first(), points.last()) {
            (Some(first), Some(last)) => vec![(Start, *first), (End, *last)],
            _ => Vec::new(),
        },
    }
}

/// Distances in steps of the sheet tolerance: rounding must not choose between two edges that are
/// at one place.
fn quantized(gap_mm: f64) -> i64 {
    (gap_mm / GEOM_EPS).round() as i64
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn mix(start: [f64; 2], end: [f64; 2], along: f64) -> [f64; 2] {
    [0, 1].map(|k| start[k] + (end[k] - start[k]) * along)
}

fn fraction_at(at: [f64; 2], [start, end]: [[f64; 2]; 2]) -> Option<f64> {
    let along = [end[0] - start[0], end[1] - start[1]];
    let length = along[0].hypot(along[1]);
    let from = [at[0] - start[0], at[1] - start[1]];
    let fraction = (from[0] * along[0] + from[1] * along[1]) / (length * length);
    (length > GEOM_EPS).then_some(fraction.clamp(0.0, 1.0))
}

fn line_distance(point: [f64; 2], [start, end]: [[f64; 2]; 2]) -> f64 {
    let along = [end[0] - start[0], end[1] - start[1]];
    let from = [point[0] - start[0], point[1] - start[1]];
    (along[0] * from[1] - along[1] * from[0]).abs() / along[0].hypot(along[1])
}

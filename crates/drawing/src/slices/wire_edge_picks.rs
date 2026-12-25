// SPDX-License-Identifier: GPL-2.0-only
//! The model edges that a request names by their keys, and the position of a text (#4399).

use super::{wire::wire_err, wire_dimensions::DimensionTarget, wire_view_geom::ViewSegment};
use crate::{model::DrawingEdgeAnchor, presentation::SheetArc};
use oblikovati_foundation::DomainError;

/// A point of a dimension on the sheet, and the place on the model edge that it follows.
pub(super) type PickedPlace = ([f64; 2], Option<DrawingEdgeAnchor>);

impl DimensionTarget<'_> {
    /// Without a key, the point follows the nearest edge. With a key, the pick selects only the
    /// place on that edge.
    pub(super) fn picked(&self, at: [f64; 2], key: &str) -> Result<PickedPlace, DomainError> {
        if key.is_empty() {
            return Ok((at, self.anchor_at(at)));
        }
        let edges = self.edges.as_ref();
        let place = edges.and_then(|edges| edges.place_on_edge(key, at));
        let (anchor, at) = place.ok_or_else(|| self.not_in_view("an edge", key))?;
        Ok((at, Some(anchor)))
    }

    /// The places of a list of points. The list of keys is empty, or has one entry for each point.
    pub(super) fn picked_all(
        &self,
        points: &[[f64; 2]],
        keys: Option<&[String]>,
    ) -> Result<Vec<PickedPlace>, DomainError> {
        let keys = keys.unwrap_or_default();
        if !keys.is_empty() && keys.len() != points.len() {
            let expected = format!("one key for each of the {} points", points.len());
            let refusal = format!("{expected}, got {} keys", keys.len());
            return Err(wire_err("edgeKeys", refusal));
        }
        let key = |index: usize| keys.get(index).map_or("", String::as_str);
        let points = points.iter().enumerate();
        points
            .map(|(index, at)| self.picked(*at, key(index)))
            .collect()
    }

    /// The straight edge with this key on the sheet; `None` without a key.
    pub(super) fn straight_edge(&self, key: &str) -> Result<Option<ViewSegment>, DomainError> {
        if key.is_empty() {
            return Ok(None);
        }
        let line = self.edges.as_ref().and_then(|edges| edges.line_of(key));
        let [start, end] = line.ok_or_else(|| self.not_in_view("a straight edge", key))?;
        Ok(Some(ViewSegment {
            start,
            end,
            hidden: false,
        }))
    }

    /// The circular edge with this key on the sheet; `None` without a key.
    pub(super) fn circular_edge(
        &self,
        key: &str,
    ) -> Result<Option<(SheetArc, DrawingEdgeAnchor)>, DomainError> {
        if key.is_empty() {
            return Ok(None);
        }
        let arc = self.edges.as_ref().and_then(|edges| edges.arc_of(key));
        arc.map(Some)
            .ok_or_else(|| self.not_in_view("a circular edge", key))
    }

    fn not_in_view(&self, expected: &str, key: &str) -> DomainError {
        let view = &self.view.name;
        wire_err(
            "edgeKey",
            format!("{expected} of the view {view:?}, got {key:?}"),
        )
    }
}

/// The centre of a text; `None` for the automatic position.
pub(super) fn text_position(
    x: Option<&f64>,
    y: Option<&f64>,
) -> Result<Option<[f64; 2]>, DomainError> {
    match (x.copied(), y.copied()) {
        (None, None) => Ok(None),
        (Some(x), Some(y)) if x.is_finite() && y.is_finite() => Ok(Some([x, y])),
        got => {
            let expected = "both textXmm and textYmm, or neither";
            Err(wire_err("textPosition", format!("{expected}, got {got:?}")))
        }
    }
}

#[cfg(test)]
#[path = "wire_edge_picks_tests.rs"]
mod tests;

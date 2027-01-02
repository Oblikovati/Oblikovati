// SPDX-License-Identifier: GPL-2.0-only
//! The locator with the length of a curve and the length to a marker on it (#4405).
//!
//! The anchor keeps the marker as a part (0 to 1) of the length and not of the parameter range, thus
//! the marker stays at its part of the length when an edit changes the shape of the curve.

use super::{
    Locator,
    LocatorAnchor::{self, OnEdge},
    LocatorKind,
    document::refused,
    measurement::{LocatorReading, LocatorValue, ValueUnit, wrong_items},
};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    kernel::body_queries::{
        edge_length::{length_to, part_at_length},
        locator_geometry::{edge_part_near, edge_place},
    },
    tolerances::CONFUSION_TOL,
    vec3::dist,
};
use martensite_tkbrep::topods::Shape;
use oblikovati_foundation::DomainError;

pub(super) const TO_MARKER: &str = "Partial Length";
const LENGTH: &str = "Length";
/// The parts of the line that shows the measured part of the curve.
const LINE_STEPS: usize = 64;

/// The part of the length of `edge` that is nearest to `at`.
fn length_part_near(edge: &Shape, at: [f64; 3]) -> Result<f64, String> {
    let to_marker = length_to(edge, edge_part_near(edge, at)?)?;
    Ok((to_marker / length_to(edge, 1.0)?).clamp(0.0, 1.0))
}

impl EvaluatedPart {
    /// A place on an edge, with its part of the length.
    pub(super) fn along_curve(&self, anchor: LocatorAnchor) -> Result<LocatorAnchor, String> {
        let OnEdge(key, part) = anchor else {
            return Ok(anchor);
        };
        let edge = self.locator_edge(&key)?;
        let part = length_part_near(&edge, edge_place(&edge, part)?)?;
        Ok(OnEdge(key, part))
    }

    /// The place that [`Self::along_curve`] read: a part of the length becomes a part of the range.
    pub(super) fn in_edge_range(&self, anchor: &LocatorAnchor) -> Result<LocatorAnchor, String> {
        let OnEdge(key, part) = anchor else {
            return Ok(anchor.clone());
        };
        let edge = self.locator_edge(key)?;
        let to_marker = part * length_to(&edge, 1.0)?;
        Ok(OnEdge(key.clone(), part_at_length(&edge, to_marker)?))
    }

    pub(super) fn arc_length_reading(&self, locator: &Locator) -> Result<LocatorReading, String> {
        let [OnEdge(key, marker)] = locator.anchors.as_slice() else {
            return Err(wrong_items(locator.kind, &locator.anchors));
        };
        let edge = self.locator_edge(key)?;
        let full = length_to(&edge, 1.0)?;
        let to_marker = part_at_length(&edge, marker * full)?;
        let [at, end] = [edge_place(&edge, to_marker)?, edge_place(&edge, 1.0)?];
        let (partial, range) = match has_short_way_from_end(&edge, *marker)? {
            true => ((1.0 - marker) * full, [to_marker, 1.0]),
            false => (marker * full, [0.0, to_marker]),
        };
        Ok(LocatorReading {
            values: vec![length(TO_MARKER, partial, at), length(LENGTH, full, end)],
            lines: vec![measured_line(&edge, range)?],
            marks: vec![at],
            marker: Some(at),
            ..LocatorReading::default()
        })
    }

    /// The part (0 to 1) of the length of its curve where the marker of the locator `id` is nearest to
    /// `at`, and that place in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.locator_marker_near(&part, 7, [0.0; 3]).is_err());
    /// ```
    pub fn locator_marker_near(
        &self,
        part: &PartDocument,
        id: u64,
        at: [f64; 3],
    ) -> Result<(f64, [f64; 3]), DomainError> {
        let key = marker_edge(part.extras.locators.iter().find(|it| it.id == id), id)?;
        let near = self.locator_edge(key).and_then(|edge| {
            let near = edge_place(&edge, edge_part_near(&edge, at)?)?;
            Ok((length_part_near(&edge, near)?, near))
        });
        near.map_err(|cause| refused(format!("the marker of locator {id}"), &cause))
    }
}

fn marker_edge(locator: Option<&Locator>, id: u64) -> Result<&str, DomainError> {
    let anchors = locator
        .filter(|it| it.kind == LocatorKind::ArcLength)
        .map(|it| it.anchors.as_slice());
    match anchors {
        Some([OnEdge(key, _)]) => Ok(key),
        _ => Err(refused(format!("locator {id}"), "a locator with a marker")),
    }
}

impl Locator {
    pub(super) fn with_marker(&self, part: f64) -> Self {
        let mut moved = self.clone();
        if let [OnEdge(_, at)] = moved.anchors.as_mut_slice() {
            *at = part;
        }
        moved
    }
}

impl PartDocument {
    /// Put the marker of an arc length locator at `part` (0 to 1) of the length of its curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.move_locator_marker(7, 0.3).is_err());
    /// ```
    pub fn move_locator_marker(&mut self, id: u64, part: f64) -> Result<(), DomainError> {
        if !(0.0..=1.0).contains(&part) {
            return Err(refused(format!("marker at {part}"), "0 to 1"));
        }
        let locator = self.locator_mut(id)?;
        marker_edge(Some(locator), id)?;
        *locator = locator.with_marker(part);
        self.bump_generation();
        Ok(())
    }
}

/// A closed curve also has a way to the marker from its end.
fn has_short_way_from_end(edge: &Shape, marker: f64) -> Result<bool, String> {
    let is_closed = dist(edge_place(edge, 0.0)?, edge_place(edge, 1.0)?) <= CONFUSION_TOL;
    Ok(is_closed && marker > 0.5)
}

fn length(name: &'static str, amount: f64, at: [f64; 3]) -> LocatorValue {
    LocatorValue {
        name,
        amount: Some(amount),
        unit: ValueUnit::Length,
        at,
        is_tie: false,
    }
}

fn measured_line(edge: &Shape, [from, to]: [f64; 2]) -> Result<Vec<[f64; 3]>, String> {
    let part = |step: usize| from + (to - from) * step as f64 / LINE_STEPS as f64;
    (0..=LINE_STEPS)
        .map(|step| edge_place(edge, part(step)))
        .collect()
}

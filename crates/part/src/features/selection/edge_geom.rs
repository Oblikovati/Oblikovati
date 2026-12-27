// SPDX-License-Identifier: GPL-2.0-only
//! Find an edge by its midpoint and its direction, in centimeters (`GeomEdgeSel`, #4217).
use super::parse_opt_unit_vec;
use crate::{
    eval::EvaluatedPart,
    features::wire_helpers::{vec3_from, wire_err},
    tolerances::{
        DRAFT_CENTER_MATCH_TOL_CM as MIDPOINT_TOL_CM,
        DRAFT_NORMAL_ALIGN_DOT_MIN as DIRECTION_DOT_MIN, PICK_HIT_TOL_CM,
    },
    vec3::{dot, norm},
};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;

/// One edge of the part with the values that a selector names.
struct MeasuredEdge {
    key: Vec<u8>,
    midpoint: [f64; 3],
    direction: [f64; 3],
}

/// Find the only edge for each selector.
pub(crate) fn edges_at(
    ev: &EvaluatedPart,
    selectors: &[featureargs::GeomEdgeSel],
    subject: &str,
) -> Result<Vec<Vec<u8>>, DomainError> {
    if selectors.is_empty() {
        return Ok(Vec::new());
    }
    let measured = measured_edges(ev, subject)?;
    let numbered = selectors.iter().enumerate();
    numbered
        .map(|(index, sel)| edge_at(&measured, sel, &format!("{subject} edgesGeom[{index}]")))
        .collect()
}

fn parse_edge_query(
    sel: &featureargs::GeomEdgeSel,
    label: &str,
    subject: &str,
) -> Result<([f64; 3], [f64; 3]), DomainError> {
    let refuse = |expected: &str| wire_err(subject.to_owned(), expected);
    let midpoint = sel.midpoint.as_deref().filter(|at| !at.is_empty());
    let midpoint = midpoint.ok_or_else(|| refuse("a midpoint [x, y, z]"))?;
    let midpoint = vec3_from(Some(midpoint), [0.0; 3]).map_err(|_| refuse("three coordinates"))?;
    let direction = parse_opt_unit_vec(sel.direction.as_deref(), label)?
        .ok_or_else(|| refuse("a direction [x, y, z]"))?;
    Ok((midpoint, direction))
}

fn edge_at(
    measured: &[MeasuredEdge],
    sel: &featureargs::GeomEdgeSel,
    label: &str,
) -> Result<Vec<u8>, DomainError> {
    let (mid, dir) = (&sel.midpoint, &sel.direction);
    let subject = format!("{label} midpoint {mid:?} cm, direction {dir:?}");
    let (midpoint, direction) = parse_edge_query(sel, label, &subject)?;
    let found: Vec<_> = measured
        .iter()
        .filter(|e| e.agrees(midpoint, direction))
        .collect();
    match found.as_slice() {
        [only] => Ok(only.key.clone()),
        _ => {
            let expected = format!("1 matching edge, found {}", found.len());
            Err(wire_err(subject, expected))
        }
    }
}

impl MeasuredEdge {
    /// An edge has no sense of travel, so the opposite direction agrees too.
    fn agrees(&self, midpoint: [f64; 3], direction: [f64; 3]) -> bool {
        norm(difference(self.midpoint, midpoint)) <= MIDPOINT_TOL_CM
            && dot(self.direction, direction).abs() >= DIRECTION_DOT_MIN
    }
}

fn measured_edges(ev: &EvaluatedPart, subject: &str) -> Result<Vec<MeasuredEdge>, DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let mut measured = Vec::new();
    for body in ev.evaluation().ordered_bodies() {
        let keys = body.edge_reference_keys(scope, guid);
        for key in keys.map_err(|cause| wire_err(subject, cause))? {
            // A degenerate edge (a cone apex) has no curve; a user cannot select it.
            let segments = body.edge_display_segments(scope, guid, &key, PICK_HIT_TOL_CM);
            let middle = segments.ok().and_then(|segments| middle_of(&segments));
            measured.extend(middle.map(|(midpoint, direction)| MeasuredEdge {
                key,
                midpoint,
                direction,
            }));
        }
    }
    Ok(measured)
}

/// The point at half of the length, and the direction there.
fn middle_of(segments: &[[[f64; 3]; 2]]) -> Option<([f64; 3], [f64; 3])> {
    let lengths: Vec<f64> = segments
        .iter()
        .map(|[start, end]| norm(difference(*end, *start)))
        .collect();
    let mut left = lengths.iter().sum::<f64>() / 2.0;
    for ([start, end], length) in segments.iter().zip(lengths) {
        if length > 0.0 && left <= length {
            let direction = difference(*end, *start).map(|part| part / length);
            let midpoint = std::array::from_fn(|axis| start[axis] + direction[axis] * left);
            return Some((midpoint, direction));
        }
        left -= length;
    }
    None
}

fn difference(end: [f64; 3], start: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| end[axis] - start[axis])
}

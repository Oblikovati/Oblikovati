// SPDX-License-Identifier: GPL-2.0-only
//! Divide a curve at its cuts, or make new geometry there (#4405).
use super::cut_places::{CutPlaces, Cutters};
use crate::surfacing::{
    align_rebuild::{detach_curve, detach_curve_at, insert_curve_knot},
    curves::NurbsCurve3D,
};
use serde::{Deserialize, Serialize};

/// The degree of the curve through the cuts, when there are sufficient cuts.
const SLICE_DEGREE: usize = 3;

/// What the cuts make.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum CutOutput {
    /// Each part of the curve.
    Pieces,
    /// Only these parts. The others go away.
    Kept { pieces: KeptPieces },
    /// One curve through the places of the cuts.
    Curve,
    /// The source with an edit point at each cut.
    EditPoints,
}

/// The parts of a curve that a trim keeps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KeptPieces {
    /// The part at the start of the curve.
    First,
    Last,
    /// The numbers of the parts from the start, from 0.
    Listed(Vec<usize>),
}

impl KeptPieces {
    fn of(&self, mut pieces: Vec<NurbsCurve3D>) -> Result<Vec<NurbsCurve3D>, String> {
        let count = pieces.len();
        let kept = match self {
            Self::First => vec![0],
            Self::Last => vec![count - 1],
            Self::Listed(places) => places.clone(),
        };
        if kept.is_empty() || kept.iter().any(|place| *place >= count) {
            return Err(format!(
                "kept pieces {kept:?}: expected one or more numbers from 0 to {}",
                count - 1
            ));
        }
        let mut places = 0..;
        pieces.retain(|_| places.next().is_some_and(|place| kept.contains(&place)));
        Ok(pieces)
    }
}

/// The cuts of a curve and their result.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurveDivision {
    pub places: CutPlaces,
    pub output: CutOutput,
}

/// The curves that `division` makes from `curve`, in the direction of the curve.
///
/// # Example
/// `let pieces = divide_curve(&curve, &cutters, &division)?;`
pub(crate) fn divide_curve(
    curve: &NurbsCurve3D,
    cutters: &Cutters<'_>,
    division: &CurveDivision,
) -> Result<Vec<NurbsCurve3D>, String> {
    let places = division.places.find(curve, cutters)?;
    match &division.output {
        CutOutput::Pieces => pieces(curve, &places),
        CutOutput::Kept { pieces: kept } => kept.of(pieces(curve, &places)?),
        CutOutput::Curve => slice_curve(curve, &places).map(|made| vec![made]),
        CutOutput::EditPoints => with_edit_points(curve, &places).map(|made| vec![made]),
    }
}

/// A closed curve opens at its first cut, thus it has as many pieces as cuts.
fn pieces(curve: &NurbsCurve3D, places: &[f64]) -> Result<Vec<NurbsCurve3D>, String> {
    let (start, end) = curve.domain();
    let (mut rest, mut places) = (curve.clone(), places);
    if curve.meets_itself() && places[0] > start {
        rest = detach_curve(curve, (places[0] - start) / (end - start))?.remove(0);
        places = &places[1..];
    }
    let mut made = Vec::new();
    for place in places.iter().filter(|place| **place > start) {
        let (before, after) = detach_curve_at(&rest, *place)?;
        made.push(before);
        rest = after;
    }
    made.push(rest);
    Ok(made)
}

fn slice_curve(curve: &NurbsCurve3D, places: &[f64]) -> Result<NurbsCurve3D, String> {
    let points: Vec<_> = places.iter().map(|place| curve.eval(*place)).collect();
    match points.len() {
        1 => Err("slice with 1 cut: expected 2 cuts or more for a curve through them".into()),
        count => NurbsCurve3D::interpolate_edit_points(SLICE_DEGREE.min(count - 1), &points),
    }
}

/// A place that is a knot already has its edit point.
fn with_edit_points(curve: &NurbsCurve3D, places: &[f64]) -> Result<NurbsCurve3D, String> {
    let is_new = |place: &&f64| !curve.knots.contains(place);
    let mut places = places.iter().filter(is_new);
    places.try_fold(curve.clone(), |made, place| {
        insert_curve_knot(&made, *place, 1)
    })
}

#[cfg(test)]
#[path = "divide_tests.rs"]
mod tests;

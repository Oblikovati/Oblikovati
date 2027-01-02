// SPDX-License-Identifier: GPL-2.0-only
//! Find the curves of a sketch that can bound a region (#4426). An open chain bounds nothing, so it
//! must not hide the closed profiles of the sketch. Curves can meet between their ends, thus only
//! the split arrangement can decide.
use super::*;
use super::{
    curve_pieces::{Piece, SplitCurves},
    distinct_curves::with_curves,
};
use martensite_tkbo::profile_extrusion::{ProfileCurve, SketchProfile};
use std::collections::BTreeMap;

/// What stays of a profile without its open chains.
pub(crate) enum BoundingCurves {
    /// Each curve bounds a region, at least with a part of it.
    All,
    /// These curves stay.
    Some(SketchProfile),
    /// The profile has open chains only.
    Nothing,
    /// The profile has a kind of curve that the arrangement does not split.
    Unknown,
}

pub(crate) fn bounding_curves(
    profile: &SketchProfile,
) -> Result<BoundingCurves, EvaluationFailure> {
    if !profile.curves.iter().all(can_split) {
        return Ok(BoundingCurves::Unknown);
    }
    let kept = without_open_chains(SplitCurves::new(profile)?.pieces);
    let curves = profile.curves.iter().enumerate();
    let curves = curves.filter(|(index, _)| kept.iter().any(|piece| piece.curve == *index));
    let curves: Vec<ProfileCurve> = curves.map(|(_, curve)| curve.clone()).collect();
    Ok(match curves.len() {
        0 => BoundingCurves::Nothing,
        count if count == profile.curves.len() => BoundingCurves::All,
        _ => BoundingCurves::Some(with_curves(profile, curves)),
    })
}

fn can_split(curve: &ProfileCurve) -> bool {
    use ProfileCurve::{Arc, Circle, Ellipse, Line, Spline};
    matches!(
        curve,
        Line { .. } | Arc { .. } | Circle { .. } | Ellipse { .. } | Spline { .. }
    )
}

/// Remove each piece that has a free end, until no free end stays.
fn without_open_chains(mut pieces: Vec<Piece>) -> Vec<Piece> {
    loop {
        let edges: BTreeMap<usize, [usize; 2]> = pieces
            .iter()
            .map(|piece| (piece.edge, piece.ends))
            .collect();
        let mut uses: BTreeMap<usize, usize> = BTreeMap::new();
        for end in edges.values().flatten() {
            *uses.entry(*end).or_default() += 1;
        }
        let before = pieces.len();
        pieces.retain(|piece| piece.ends.iter().all(|end| uses[end] > 1));
        if pieces.len() == before {
            return pieces;
        }
    }
}

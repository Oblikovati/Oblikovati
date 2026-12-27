// SPDX-License-Identifier: GPL-2.0-only
//! Find the curves of a sketch that can bound a region (#4426). An open chain bounds nothing, so it
//! must not hide the closed profiles of the sketch. Curves can meet between their ends, thus only
//! the split arrangement can decide.
use super::intersecting::{build_profile_edges, fuse_edges};
use super::*;
use martensite_tkbo::profile_extrusion::{ProfileCurve, ProfileVertexId, SketchProfile};
use martensite_tkbrep::{
    topexp,
    topods::{Shape, edge},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::standard::Failure;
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

/// One piece of a curve after the split: its curve, its edge, and its two vertices.
struct Piece {
    curve: usize,
    edge: usize,
    ends: [usize; 2],
}

pub(crate) fn bounding_curves(
    profile: &SketchProfile,
) -> Result<BoundingCurves, EvaluationFailure> {
    if !profile.curves.iter().all(can_split) {
        return Ok(BoundingCurves::Unknown);
    }
    let kept = without_open_chains(split_pieces(profile)?);
    let curves = profile.curves.iter().enumerate();
    let curves = curves.filter(|(index, _)| kept.iter().any(|piece| piece.curve == *index));
    let curves: Vec<ProfileCurve> = curves.map(|(_, curve)| curve.clone()).collect();
    Ok(match curves.len() {
        0 => BoundingCurves::Nothing,
        count if count == profile.curves.len() => BoundingCurves::All,
        _ => BoundingCurves::Some(with_curves(profile, curves)),
    })
}

/// The profile with `curves` only, and with the vertices at their ends.
fn with_curves(profile: &SketchProfile, curves: Vec<ProfileCurve>) -> SketchProfile {
    let ends: Vec<ProfileVertexId> = curves.iter().flat_map(curve_ends).collect();
    let mut vertices = profile.vertices.clone();
    vertices.retain(|vertex| ends.contains(&vertex.id));
    SketchProfile {
        plane: profile.plane,
        vertices,
        curves,
    }
}

fn can_split(curve: &ProfileCurve) -> bool {
    use ProfileCurve::{Arc, Circle, Ellipse, Line};
    matches!(
        curve,
        Line { .. } | Arc { .. } | Circle { .. } | Ellipse { .. }
    )
}

fn curve_ends(curve: &ProfileCurve) -> Vec<ProfileVertexId> {
    match curve {
        ProfileCurve::Line { start, end, .. } | ProfileCurve::Arc { start, end, .. } => {
            vec![*start, *end]
        }
        _ => Vec::new(),
    }
}

fn split_pieces(profile: &SketchProfile) -> Result<Vec<Piece>, EvaluationFailure> {
    let vertices = profile.vertices.iter().map(|v| (v.id, v.point)).collect();
    let edges = build_profile_edges(&profile.curves, &vertices)?;
    let fuse = fuse_edges(&edges)?;
    let mut known = [IndexedMapOfShape::default(), IndexedMapOfShape::default()];
    let mut pieces = Vec::new();
    for (curve, source) in edges.into_iter().enumerate() {
        collect_curve_pieces(curve, source.into_shape(), &fuse, &mut known, &mut pieces)?;
    }
    Ok(pieces)
}

fn collect_curve_pieces(
    curve: usize,
    source: Shape,
    fuse: &martensite_tkbo::brep_algo_api::BRepAlgoAPIBuilderAlgo,
    known: &mut [IndexedMapOfShape; 2],
    pieces: &mut Vec<Piece>,
) -> Result<(), EvaluationFailure> {
    let native = |cause: Failure| {
        Phase::Profile.native(Entity::Body, "trace the split of a curve".into(), cause)
    };
    let mut parts = fuse.modified(&source).map_err(native)?;
    if parts.is_empty() {
        parts.push(source);
    }
    for part in &parts {
        pieces.push(piece(curve, part, known).map_err(native)?);
    }
    Ok(())
}

fn piece(
    curve: usize,
    part: &Shape,
    [edges, vertices]: &mut [IndexedMapOfShape; 2],
) -> Result<Piece, Failure> {
    let (first, last) = topexp::vertices(&edge(part)?, false);
    Ok(Piece {
        curve,
        edge: edges.add(part.clone()),
        ends: [first, last].map(|vertex| vertices.add(vertex.into_shape())),
    })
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

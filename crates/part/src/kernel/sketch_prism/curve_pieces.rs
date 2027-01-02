// SPDX-License-Identifier: GPL-2.0-only
//! The curves of a profile, split where they meet. Each piece knows its curve from the history of the
//! split, thus no distance decides it. Curves that lie on each other have one common piece.
use super::intersecting_arrange::{build_profile_edges, fuse_edges};
use super::*;
use martensite_tkbo::{
    brep_algo_api::BRepAlgoAPIBuilderAlgo,
    profile_extrusion::{ProfileCurveId, SketchProfile},
};
use martensite_tkbrep::{
    topexp,
    topods::{Shape, edge},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::standard::Failure;

/// One piece of a curve after the split: its curve, its edge, and its two vertices.
pub(super) struct Piece {
    pub(super) curve: usize,
    pub(super) edge: usize,
    pub(super) ends: [usize; 2],
}

pub(super) struct SplitCurves {
    pub(super) pieces: Vec<Piece>,
    /// Each edge one time; a [`Piece`] has its number.
    pub(super) edges: IndexedMapOfShape,
    vertices: IndexedMapOfShape,
    curves: Vec<ProfileCurveId>,
}

impl SplitCurves {
    /// Split the curves of `profile`. Example: `let split = SplitCurves::new(&profile)?;`.
    pub(super) fn new(profile: &SketchProfile) -> Result<Self, EvaluationFailure> {
        let vertices = profile.vertices.iter().map(|v| (v.id, v.point)).collect();
        let sources = build_profile_edges(&profile.curves, &vertices)?;
        let fuse = fuse_edges(&sources)?;
        let mut split = Self {
            pieces: Vec::new(),
            edges: IndexedMapOfShape::default(),
            vertices: IndexedMapOfShape::default(),
            curves: profile.curves.iter().map(|curve| curve.id()).collect(),
        };
        for (curve, source) in sources.into_iter().enumerate() {
            split
                .add_curve(curve, source.into_shape(), &fuse)
                .map_err(trace_err)?;
        }
        Ok(split)
    }

    /// The curve that an edge of the arrangement is a piece of; the first one when curves lie on each
    /// other.
    pub(super) fn curve_of(&self, edge: &Shape) -> Option<ProfileCurveId> {
        let number = self.edges.find_index(edge);
        let piece = self.pieces.iter().find(|piece| piece.edge == number)?;
        self.curves.get(piece.curve).copied()
    }

    fn add_curve(
        &mut self,
        curve: usize,
        source: Shape,
        fuse: &BRepAlgoAPIBuilderAlgo,
    ) -> Result<(), Failure> {
        let mut parts = fuse.modified(&source)?;
        if parts.is_empty() {
            parts.push(source);
        }
        for part in &parts {
            let (first, last) = topexp::vertices(&edge(part)?, false);
            let ends = [first, last].map(|vertex| self.vertices.add(vertex.into_shape()));
            let edge = self.edges.add(part.clone());
            self.pieces.push(Piece { curve, edge, ends });
        }
        Ok(())
    }
}

fn trace_err(cause: Failure) -> EvaluationFailure {
    Phase::Profile.native(Entity::Body, "trace the split of a curve".into(), cause)
}

#[cfg(test)]
#[path = "curve_pieces_tests.rs"]
mod tests;

// SPDX-License-Identifier: GPL-2.0-only
//! The curves that continue a selected curve, in their order from one end to the other (#4405).

use crate::{
    eval::EvaluatedPart,
    kernel::{
        NamedSolid,
        body_queries::{
            curve_ends::{CurveEnd, curve_ends},
            edge_length::length_to,
            hex_key,
        },
    },
    surfacing::tool_contract::ClassAContinuityTolerances,
    vec3::dist,
};
use martensite_tkbrep::topods::Shape;

use super::curve_continuity::Joint;

/// Two ends are at one place up to this distance in cm: the G0 limit of the class-A tools.
const SAME_PLACE_CM: f64 = 0.001; // tol:class-a-g0 — 0.01 mm
/// A joint of a chain is smooth up to this angle, which is the G1 limit of Chain Select.
const CHAIN_DEGREES: f64 = 0.1; // tol:chain-angle

/// One curve of a chain.
pub(super) struct ChainLink {
    pub(super) key: String,
    edge: Shape,
    ends: [CurveEnd; 2],
    /// The chain goes from the end of the edge to its start.
    is_reversed: bool,
}

/// The curves from one end of a chain to the other.
pub(super) struct CurveChain(Vec<ChainLink>);

impl CurveChain {
    /// The start of the first curve and the end of the last one.
    pub(super) fn ends(&self) -> Option<[CurveEnd; 2]> {
        let (first, last) = (self.0.first()?, self.0.last()?);
        Some([first.end(false), last.end(true)])
    }

    pub(super) fn keys(&self) -> Vec<String> {
        self.0.iter().map(|link| link.key.clone()).collect()
    }

    pub(super) fn edges(&self) -> Vec<Shape> {
        self.0.iter().map(|link| link.edge.clone()).collect()
    }

    /// Each edge with its part (0 to 1) that is in the part `range` of the length of the chain. The
    /// range of one curve alone is a part of its parameter range, as before the chains.
    pub(super) fn parts(&self, [start, end]: [f64; 2]) -> Result<Vec<(Shape, [f64; 2])>, String> {
        let lengths = self.0.iter().map(|link| length_to(&link.edge, 1.0));
        let lengths = lengths.collect::<Result<Vec<_>, _>>()?;
        let full: f64 = lengths.iter().sum();
        let (mut from, mut parts) = (0.0, Vec::new());
        for (link, length) in self.0.iter().zip(lengths) {
            let inside = [start, end].map(|at| ((at * full - from) / length).clamp(0.0, 1.0));
            if inside[0] < inside[1] {
                parts.push((link.edge.clone(), link.along_edge(inside)));
            }
            from += length;
        }
        Ok(parts)
    }

    /// Add the curves that continue the last one. A place with more than two curves ends the chain.
    fn follow(&mut self, rest: &mut Vec<ChainLink>, level: usize) {
        while let Some(last) = self.0.last().map(|link| link.end(true)) {
            let Some((index, is_reversed)) = only_end_at(&last, rest) else {
                return;
            };
            let next = rest[index].ends[usize::from(is_reversed)];
            if !continues(Joint([last, next]), level) {
                return;
            }
            let link = rest.remove(index);
            self.0.push(ChainLink {
                is_reversed,
                ..link
            });
        }
    }

    fn turn(&mut self) {
        self.0.reverse();
        for link in &mut self.0 {
            link.is_reversed = !link.is_reversed;
        }
    }
}

impl ChainLink {
    /// The start or the end in the direction of the chain.
    fn end(&self, is_last: bool) -> CurveEnd {
        self.ends[usize::from(is_last != self.is_reversed)]
    }

    fn along_edge(&self, [start, end]: [f64; 2]) -> [f64; 2] {
        match self.is_reversed {
            true => [1.0 - end, 1.0 - start],
            false => [start, end],
        }
    }
}

/// The index of the only curve with an end at `place`, and whether this is its second end.
fn only_end_at(place: &CurveEnd, rest: &[ChainLink]) -> Option<(usize, bool)> {
    let ends = rest.iter().enumerate();
    let ends = ends.flat_map(|(index, link)| [false, true].map(|last| (index, last, link)));
    let mut near = ends.filter(|(_, last, link)| {
        dist(link.ends[usize::from(*last)].at, place.at) <= SAME_PLACE_CM
    });
    let (index, is_reversed, _) = near.next()?;
    near.next().is_none().then_some((index, is_reversed))
}

/// Whether the two curves of the joint have the continuity `level`.
fn continues(joint: Joint, level: usize) -> bool {
    let limits = ClassAContinuityTolerances {
        tangent_deg: CHAIN_DEGREES,
        ..ClassAContinuityTolerances::default()
    };
    (1..=level).all(|level| joint.passes(level, limits))
}

impl EvaluatedPart {
    /// The chain of the curve `key` with the continuity `level` at each joint. It has no curve of
    /// `others`.
    pub(super) fn curve_chain(
        &self,
        key: &str,
        others: &[String],
        level: usize,
    ) -> Result<CurveChain, String> {
        let mut chain = CurveChain(vec![self.chain_link(key)?]);
        let near = self.keys_beside(key)?.into_iter();
        let free = near.filter(|it| it != key && !others.contains(it));
        // An edge without a direction at its end, such as the one of a cone, continues nothing.
        let mut rest = free.filter_map(|key| self.chain_link(&key).ok()).collect();
        chain.follow(&mut rest, level);
        chain.turn();
        chain.follow(&mut rest, level);
        chain.turn();
        Ok(chain)
    }

    /// The selected curve alone.
    pub(super) fn single_curve(&self, key: &str) -> Result<CurveChain, String> {
        Ok(CurveChain(vec![self.chain_link(key)?]))
    }

    fn chain_link(&self, key: &str) -> Result<ChainLink, String> {
        let edge = self.locator_edge(key)?;
        Ok(ChainLink {
            key: key.to_owned(),
            ends: curve_ends(&edge)?,
            edge,
            is_reversed: false,
        })
    }

    /// The edges of the body that has the edge `key`. A free curve is a body of its own, thus its
    /// chain can use all free curves.
    fn keys_beside(&self, key: &str) -> Result<Vec<String>, String> {
        let mut free = Vec::new();
        for solid in self.evaluation().ordered_bodies() {
            let keys = self.edge_keys(solid)?;
            if self.has_faces(solid) {
                if keys.iter().any(|it| it == key) {
                    return Ok(keys);
                }
            } else {
                free.extend(keys);
            }
        }
        Ok(free)
    }

    fn has_faces(&self, solid: &NamedSolid) -> bool {
        let faces = solid.face_reference_keys(self.scope(), self.document_guid());
        faces.is_ok_and(|keys| !keys.is_empty())
    }

    pub(super) fn edge_keys(&self, solid: &NamedSolid) -> Result<Vec<String>, String> {
        let keys = solid.edge_reference_keys(self.scope(), self.document_guid())?;
        Ok(keys.iter().map(|key| hex_key(key)).collect())
    }
}

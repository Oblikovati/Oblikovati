// SPDX-License-Identifier: GPL-2.0-only
//! The cages of several bodies as one cage, and the numbers of the selected parts in it (#4405).
use super::{CageCutPoint, CagePick};
use crate::surfacing::subd::{EdgePlace, SubdCage, SubdError};

/// The cages of the sources as one cage, in which each part has another number.
pub(super) struct PickedCages<'a> {
    sources: &'a [SubdCage],
    pub(super) cage: SubdCage,
}

impl<'a> PickedCages<'a> {
    pub(super) fn new(sources: &'a [SubdCage]) -> Self {
        Self {
            sources,
            cage: SubdCage::joined(sources),
        }
    }

    fn source(&self, body: usize) -> Result<&'a SubdCage, SubdError> {
        self.sources.get(body).ok_or_else(|| {
            let count = self.sources.len();
            SubdError::InvalidCage(format!("body {body}, expected less than {count}"))
        })
    }

    /// The numbers of `count` parts of each source after the parts of the sources before it.
    fn numbers(
        &self,
        picks: &[CagePick],
        count: impl Fn(&SubdCage) -> usize,
    ) -> Result<Vec<usize>, SubdError> {
        let number = |[body, part]: &CagePick| {
            let own = count(self.source(*body)?);
            if *part >= own {
                let reason = format!("part {part} of body {body}, expected less than {own}");
                return Err(SubdError::InvalidCage(reason));
            }
            Ok(part + self.sources[..*body].iter().map(&count).sum::<usize>())
        };
        picks.iter().map(number).collect()
    }

    pub(super) fn faces(&self, picks: &[CagePick]) -> Result<Vec<usize>, SubdError> {
        self.numbers(picks, |cage| cage.faces.len())
    }

    pub(super) fn vertices(&self, picks: &[CagePick]) -> Result<Vec<usize>, SubdError> {
        self.numbers(picks, |cage| cage.vertices.len())
    }

    pub(super) fn edges(&self, picks: &[CagePick]) -> Result<Vec<[usize; 2]>, SubdError> {
        let edge = |[body, number]: &CagePick| {
            let edge = self.source(*body)?.edges_numbered(&[*number])?[0];
            let before = self.sources[..*body].iter().map(|cage| cage.vertices.len());
            let first: usize = before.sum();
            Ok(edge.map(|vertex| vertex + first))
        };
        picks.iter().map(edge).collect()
    }

    pub(super) fn places(&self, path: &[CageCutPoint]) -> Result<Vec<EdgePlace>, SubdError> {
        let place = |point: &CageCutPoint| {
            let edge = self.edges(&[point.edge])?[0];
            Ok(EdgePlace { edge, at: point.at })
        };
        path.iter().map(place).collect()
    }
}

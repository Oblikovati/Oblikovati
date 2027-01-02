// SPDX-License-Identifier: GPL-2.0-only
use super::{RecipeIdError, Sketch2D, SketchCopyError, SketchEntityId, SketchError};
use std::collections::BTreeMap;
pub(super) struct CopyIdentities(BTreeMap<SketchEntityId, SketchEntityId>);
impl CopyIdentities {
    pub(super) fn local(sources: &[SketchEntityId]) -> Self {
        Self(
            sources
                .iter()
                .copied()
                .map(|source| (source, source))
                .collect(),
        )
    }
    /// Reserve fresh target entity identities for every source entity in `sources`.
    pub fn reserve(
        target: &Sketch2D,
        sources: &[SketchEntityId],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<Self, SketchCopyError> {
        let copies = target.reserve_edit_identities(sources.len(), reserve)?;
        Ok(Self(sources.iter().copied().zip(copies).collect()))
    }
    /// Look up the reserved copy identity corresponding to `source`.
    pub fn get(&self, source: SketchEntityId) -> Result<SketchEntityId, SketchError> {
        self.0.get(&source).copied().ok_or_else(|| SketchError::Definition(format!("copy source {source:?}: expected a reserved identity in the complete copy footprint")))
    }
    /// Map each source identity in `sources` to a `(source, copy)` pair.
    pub fn relations(
        &self,
        sources: &[SketchEntityId],
    ) -> Result<Vec<(SketchEntityId, SketchEntityId)>, SketchError> {
        sources
            .iter()
            .map(|source| self.get(*source).map(|copy| (*source, copy)))
            .collect()
    }
    /// Resolve a two-point source array to its reserved copy identities.
    pub fn pair(&self, points: [SketchEntityId; 2]) -> Result<[SketchEntityId; 2], SketchError> {
        Ok([self.get(points[0])?, self.get(points[1])?])
    }
}

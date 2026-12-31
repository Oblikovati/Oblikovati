// SPDX-License-Identifier: GPL-2.0-only
//! The second result of an alignment that changes the two surfaces (#4405).
use super::{
    SurfacingFeatureDefinition, SurfacingOperation,
    resolve_pieces::surface_and_parts,
    side_outputs::{OutputRole, SideOutput},
};
use crate::{feature::FeatureId, history::DocumentSnapshot};

impl SurfacingOperation {
    /// The operation that makes the new shape of the fixed surface. `None` when it stays.
    pub(crate) fn for_fixed_surface(&self) -> Option<Self> {
        let mut swapped = self.clone();
        let Self::AlignSurface {
            master_surface,
            master_edge,
            slave_surface,
            slave_edge,
            options,
            ..
        } = &mut swapped
        else {
            return None;
        };
        *options = Some((*options)?.for_fixed_surface()?);
        std::mem::swap(master_surface, slave_surface);
        std::mem::swap(master_edge, slave_edge);
        Some(swapped)
    }

    pub(super) fn moves_fixed_surface(&self) -> bool {
        matches!(self, Self::AlignSurface { options: Some(options), .. }
            if options.for_fixed_surface().is_some())
    }
}

impl SurfacingFeatureDefinition {
    /// The new fixed surface from the current sources, before `self_id`. It keeps its trims.
    pub(super) fn aligned_fixed(
        &self,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<SideOutput, String> {
        let role = OutputRole::AlignedFixed;
        let (operation, _) = self.refreshed_operation(snapshot, self_id)?;
        let operation = operation.for_fixed_surface();
        let source = self.input_refs().body_refs.first();
        let parts = source.map(|source| surface_and_parts(snapshot, source, self_id, 0));
        let parts = parts.transpose()?.and_then(|(_, parts)| parts);
        Ok(SideOutput {
            role,
            operation: operation
                .ok_or_else(|| format!("{role:?}: expected a surface that moves"))?,
            trims: parts.map(|(body, _)| body),
        })
    }
}

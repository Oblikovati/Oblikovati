// SPDX-License-Identifier: GPL-2.0-only
//! Fill the closed spaces of a solid, with the names of all the other faces kept (#4432).
use super::{
    delete_face::{collect_entity_map, collect_shapes, deletion_history_records},
    *,
};
use crate::kernel::{checked_shape, shape_voids::fill_voids};
use martensite_tkg3d::top_abs::ShapeEnum;

impl NamedSolid {
    /// The body with its outer shells only, or `None` for a body without a closed space.
    ///
    /// # Example
    /// `body.void_fill_candidate(&history, document)?`
    pub(in crate::kernel::prism::named) fn void_fill_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Option<BlendCandidate>, String> {
        let achieved = self.achieved_tolerance();
        match self {
            // The extrusion of one profile has no closed space.
            Self::Prism(_) => Ok(None),
            Self::Derived(body) if has_void(body.raw_shape())? => body
                .with_blend_input(history, document, |input| {
                    build_filled(input, history, document, achieved)
                })
                .map(Some),
            Self::Derived(_) => Ok(None),
        }
    }
}

/// A solid has one outer shell; each other shell is around a closed space.
fn has_void(shape: &Shape) -> Result<bool, String> {
    let solids = collect_shapes(shape, ShapeEnum::Solid)?.len();
    Ok(solids > 0 && collect_shapes(shape, ShapeEnum::Shell)?.len() > solids)
}

fn build_filled(
    mut input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    achieved: Option<PrismAchievedTolerance>,
) -> Result<BlendCandidate, String> {
    let (hollow, sources) = input.copy_body_and_sources("body with a void")?;
    let full = fill_voids(&hollow)?;
    checked_shape::require_geometry(&full, "filled body").map_err(|cause| cause.to_string())?;
    checked_shape::analytic_properties(&full, "filled body").map_err(|cause| cause.to_string())?;
    let records = deletion_history_records(&sources, &collect_entity_map(&full)?);
    Ok(input.into_candidate(history, document, full, records, achieved))
}

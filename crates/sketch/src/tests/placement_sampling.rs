// SPDX-License-Identifier: GPL-2.0-only
//! The display curves of a placement recipe, from the same two steps that the click preview uses.
use crate::{
    kernel::planar_curve::sketch::{
        PlacementPreviewMember, SketchSamplingOptionsV1, placement_geometry,
        sample_sketch_preview_members,
    },
    sketch::SketchPlacementRecipe,
};
use oblikovati_solve::nonlinear::SolveOptions;

pub(crate) fn sample_placement_preview(
    recipe: &SketchPlacementRecipe,
    options: SketchSamplingOptionsV1,
) -> Result<Vec<PlacementPreviewMember>, String> {
    sample_placement_preview_with_policy(recipe, options, SolveOptions::default())
}

pub(crate) fn sample_placement_preview_with_policy(
    recipe: &SketchPlacementRecipe,
    options: SketchSamplingOptionsV1,
    solve_options: SolveOptions,
) -> Result<Vec<PlacementPreviewMember>, String> {
    let (geometry, members) = placement_geometry(recipe, solve_options)?;
    sample_sketch_preview_members(&geometry, &members, options)
}

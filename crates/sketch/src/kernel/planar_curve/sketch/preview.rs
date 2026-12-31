// SPDX-License-Identifier: GPL-2.0-only
use super::sampling::require_sampling_options;
use super::{SketchDisplayPrimitive, SketchSamplingOptionsV1, presentation::display_primitive};
use crate::sketch::{Sketch2D, SketchEntityId, SketchReadIndex};
mod local_model;
pub(crate) use local_model::build as placement_geometry;
/// One display member in recipe order; these coordinates never drive model decisions.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacementPreviewMember {
    pub member_index: usize,
    pub construction: bool,
    pub centerline: bool,
    /// Explicit center-point role or an implicit circle/arc center from the authored geometry.
    pub center_point: bool,
    pub primitive: SketchDisplayPrimitive,
}

/// Sample a verified private-copy result without solving it again or exposing entity IDs to picking.
/// Example: `sample_sketch_preview_members(&geometry, &members, sampling)?` after document preview.
pub fn sample_sketch_preview_members(
    geometry: &Sketch2D,
    members: &[SketchEntityId],
    options: SketchSamplingOptionsV1,
) -> Result<Vec<PlacementPreviewMember>, String> {
    require_sampling_options(options)?;
    let index = geometry.read_index();
    members
        .iter()
        .enumerate()
        .filter(|(_, id)| !geometry.is_collapsed_slot_side(**id))
        .map(|(member_index, id)| {
            let center = geometry.is_center_point(*id) || geometry.is_implicit_circular_center(*id);
            sample_member(&index, *id, member_index, center, options)
                .map_err(|cause| format!("preview member {member_index}: {cause}"))
        })
        .collect()
}

fn sample_member(
    geometry: &SketchReadIndex<'_>,
    id: SketchEntityId,
    member_index: usize,
    center_point: bool,
    options: SketchSamplingOptionsV1,
) -> Result<PlacementPreviewMember, String> {
    Ok(PlacementPreviewMember {
        member_index,
        center_point,
        centerline: geometry
            .is_centerline(id)
            .map_err(|cause| cause.to_string())?,
        construction: geometry
            .is_construction(id)
            .map_err(|cause| cause.to_string())?,
        primitive: display_primitive(geometry, id, options)?,
    })
}

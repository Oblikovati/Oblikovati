// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step modules for `features/sketch3d/shared-tool-lifecycle` (#4303).

mod aim;
mod axis_and_ellipse;
mod choosers_5item;
mod constraints_and_dims;
mod constraints_and_dims_ext;
mod cross_sketch_and_faces;
mod dimensions;
mod environment;
mod environment_loft;
mod junctions_and_choosers;
mod lifecycle_and_nav;
mod navigation;
mod planar_cross_selection;
mod solid_and_cross_sketch;
mod standalone_points;
mod state;

use crate::world::BddWorld;

/// The first line of the 3D sketch is the only selected item.
///
/// # Example
/// `shared_tool_lifecycle::first_segment_is_selected(world)`
pub(super) fn first_segment_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, aim::Aim::Segment(0));
}

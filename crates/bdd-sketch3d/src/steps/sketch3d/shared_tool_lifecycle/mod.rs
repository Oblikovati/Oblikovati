// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step modules for `features/sketch3d/shared-tool-lifecycle` (#4303).

mod aim;
mod axis_and_ellipse;
mod choosers_5item;
mod constraints_and_dims;
mod constraints_and_dims_ext;
mod cross_sketch_and_faces;
mod dimensions;
pub(super) mod environment;
mod environment_loft;
mod junctions_and_choosers;
mod length_dimension;
mod lifecycle_and_nav;
pub(super) mod list_row;
mod loft_look;
mod menu_view;
mod navigation;
mod planar_cross_selection;
mod shown_line;
mod solid_aim;
mod solid_and_cross_sketch;
mod standalone_points;
mod state;

use crate::world::BddWorld;
pub(super) use solid_aim::click_front_of_box;

/// Open the menu at a free place of the oblique view, where it leaves a part of each item visible.
/// False when the view has a different direction.
///
/// # Example
/// `shared_tool_lifecycle::open_menu_beside_items(world)`
pub(super) fn open_menu_beside_items(world: &mut BddWorld) -> bool {
    let has_view = aim::is_framed(world);
    if has_view {
        aim::right_click(world, aim::Aim::Empty);
    }
    has_view
}

/// The first line of the 3D sketch is the only selected item.
///
/// # Example
/// `shared_tool_lifecycle::first_segment_is_selected(world)`
pub(super) fn first_segment_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, aim::Aim::Segment(0));
}

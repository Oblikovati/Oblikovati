// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber step modules covering all 94 `sketch/*` suites (#4306).

pub use crate::steps::sketch::dimensions_group::annotation;
pub use crate::steps::sketch::format_text_group::curve_format;
pub use crate::steps::sketch::format_text_group::precise_tool::typed_point_returned;
pub use crate::steps::sketch::pick::chooser::{
    choose_candidate, choose_row, chooser_closed, chooser_counts, chooser_lists, chooser_open,
};
pub use crate::steps::sketch::pick::ink::{pixel_has_selection_color, pixel_is_green};
pub use crate::steps::sketch::primitives_group::line_draw::start_line_at_junction;
pub use crate::steps::sketch::primitives_group::point_a::{
    point_2d_clear_selection, point_2d_right_click_center_point, point_2d_select_center_point,
};
pub use crate::steps::sketch::shared::active_sketch_index;
pub use crate::steps::sketch::splines_ellipse_group::{cv_planar, equation_planar};

pub mod assertions;
pub mod dimensions_group;
pub mod format_text_group;
pub mod pick;
pub mod primitives_group;
pub mod shared;
pub mod shared_asserts;
pub mod splines_ellipse_group;
pub mod trace;

/// Choose the second `Curve` candidate in the open 2D sketch `Select Other` list.
pub fn choose_second_curve_candidate(world: &mut crate::world::BddWorld) {
    pick::choose_candidate(world, "Curve", 1);
}

/// An open menu, or the cue of the last click, covers the pixel `at` of the window.
pub fn menu_covers(world: &crate::world::BddWorld, at: [i16; 2]) -> bool {
    use splines_ellipse_group::ellipse_pick::{covered_areas, is_covered};
    is_covered(&covered_areas(world), at)
}

/// Right-click a free place of the 2D sketch: below its spline, if it has one.
pub fn right_click_free_place(world: &mut crate::world::BddWorld) {
    if splines_ellipse_group::spline_draw::splines(world).is_empty() {
        pick::right_click(world, pick::Target::Empty);
    } else {
        cv_planar::open_menu_beside(world);
    }
}

/// Open the menu at a free place of the edited 2D sketch; false when the active document is not a
/// part, because its menu is another one.
///
/// # Example
/// `sketch::reopen_sketch_menu(world)`
pub fn reopen_sketch_menu(world: &mut crate::world::BddWorld) -> bool {
    let is_part = crate::steps::shell::active_document_type(world).as_deref() == Some("part");
    if is_part {
        format_text_group::snap_tool::open_menu(world);
    }
    is_part
}

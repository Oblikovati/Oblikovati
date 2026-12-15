// SPDX-License-Identifier: GPL-2.0-only
//! Minimal diagnostic helpers retained for `native_gui_loop` until Wave 8 (#4308) deletes `crates/bdd-legacy`.

use crate::native::drawn_windows;

mod benchmark_helpers;
mod diagnostics;
pub(crate) mod rectangle_visibility;
mod solid_visibility;

pub(super) use benchmark_helpers::{
    pointer_pixels, rendered_label_center, rendered_label_in_rect, rendered_label_start,
    rendered_sketch_row_center, tab_close_mark, tab_label_center, toolbar_icon_center,
    window_geometry, window_occlusions,
};

pub(super) fn observe_orientation_solid(
    capture: &oblikovati_viewport::ViewportCapture,
) -> Option<([usize; 2], [usize; 2])> {
    solid_visibility::visible_fixture_bounds(capture, &diagnostics::window_occlusions())
}

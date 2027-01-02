// SPDX-License-Identifier: GPL-2.0-only
//! The browser of a drawing: its resources, its sheets, and what the search leaves of them.

use crate::steps::expect;
use crate::steps::shell::browser_tree::{layout, view_colors};
use crate::steps::shell::shared as ops;
use crate::world::BddWorld;

pub const DRAWING_NAMES: [&str; 2] = ["blank-drawing", "Blank drawing"];

/// The drawing in front is the one of these scenarios.
pub fn has_blank_drawing(world: &BddWorld) -> bool {
    // The list has the name of the file or the display name that the file contains.
    let is_blank = |name: &str| DRAWING_NAMES.iter().any(|it| name.starts_with(it));
    let open = ops::list_documents(world);
    open.iter().any(|it| it.active && is_blank(&it.name))
}

/// The view shows the light sheet of the active drawing.
pub fn expect_sheet(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
    let view = layout::view_place(world);
    view_colors::expect_paper(world, view);
}

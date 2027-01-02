// SPDX-License-Identifier: GPL-2.0-only
//! The planar side of the steps that a planar and a spatial equation curve share (#4430). The
//! steps of the 3D sketch call it when the open sketch is planar.

use crate::steps::expect;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::format_text_group::curve_format;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::shared::tap_key;
use crate::steps::sketch::splines_ellipse_group::{equation_pick, equation_tool};
use crate::world::BddWorld;

/// Right-click the curve away from its ends, and see the menu.
///
/// # Example
/// `equation_planar::right_click_body(world)`
pub fn right_click_body(world: &mut BddWorld) {
    let at = equation_pick::body(world);
    curve_format::open_menu(world, at);
}

/// The curve is the only selected object, in the color of the selection.
///
/// # Example
/// `equation_planar::is_selected(world)`
pub fn is_selected(world: &mut BddWorld) {
    equation_pick::is_only_selection(world);
}

/// Press `key`, which changes the visibility of the marks.
///
/// # Example
/// `equation_planar::press(world, "F9")`
pub fn press(world: &mut BddWorld, key: &str) {
    tap_key(world, key);
}

/// Nothing is selected, the curve lost the color of the selection, and it is where it was.
///
/// # Example
/// `equation_planar::lost_selection(world)`
pub fn lost_selection(world: &mut BddWorld) {
    expect::selected(world, 0);
    pick::hover(world, Target::Empty);
    equation_pick::has_selection_color(world, false);
    equation_tool::is_at(world, 0);
}

/// The curve is the only selected object, and it has the construction format.
///
/// # Example
/// `equation_planar::is_selected_construction(world)`
pub fn is_selected_construction(world: &mut BddWorld) {
    equation_pick::is_construction(world, true);
    equation_pick::dashes_are_selected(world);
}

/// The open menu has a mark at Construction, and it offers the editor of the equation.
///
/// # Example
/// `equation_planar::menu_has_construction(world)`
pub fn menu_has_construction(world: &BddWorld) {
    curve_format::row_is_offered(world, "Edit Equation Curve");
    curve_format::row_is_checked(world, "Construction");
}

/// The curve has the ordinary format, and it is where it was.
///
/// # Example
/// `equation_planar::is_ordinary(world)`
pub fn is_ordinary(world: &BddWorld) {
    equation_pick::is_construction(world, false);
    equation_tool::is_at(world, 0);
}

/// The linear dimension of the scenario lost the color of the selection.
///
/// # Example
/// `equation_planar::dimension_is_plain(world)`
pub fn dimension_is_plain(world: &mut BddWorld) {
    pick::hover(world, Target::Empty);
    annotation::has_selection_color(world, equation_pick::SIZE, false);
}

/// The equation curves are as in the newest noted state.
///
/// # Example
/// `equation_planar::is_unchanged(world)`
pub fn is_unchanged(world: &BddWorld) {
    equation_tool::is_at(world, 0);
}

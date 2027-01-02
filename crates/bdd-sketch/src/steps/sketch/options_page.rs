// SPDX-License-Identifier: GPL-2.0-only
//! Mouse work on the Sketch page of the Application Options, and checks of its fields (#4430).

use super::{
    pick,
    shared::{click_ui, open_ribbon_tool},
    transforms_group::done_button,
    view_colors,
};
use crate::{steps::expect, world::BddWorld};
use oblikovati_bdd_core::steps::part::panel_scroll::reveal;

const PANEL: &str = "Application Options";
pub(super) const AXES: &str = "Show Axes";
pub(super) const MARKS_OF_SELECTION: &str = "Show Constraints of Selected Objects";
pub(super) const DECIMAL_COMMA: &str = "Decimal Comma in Dimensions";
pub(super) const AUTO_SCALE: &str = "Auto scale sketch geometries on initial dimension";
/// The size of the view for the check of the axis.
const VIEW_CM: f64 = 6.0;

/// The options are open, or they are closed.
///
/// # Example
/// `options_page::is_open(world, true)`
pub(super) fn is_open(world: &BddWorld, open: bool) {
    expect::panel_open(world, &[PANEL], open);
}

/// Open the options from the ribbon at the page Sketch.
///
/// # Example
/// `options_page::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    open_ribbon_tool(world, "Tools", PANEL);
    is_open(world, true);
    let page = world.click_widget_with_role("Sketch", "tab");
    page.expect("the page Sketch of Application Options");
    reveal(world, AXES);
}

/// Click a button or a check box of the page.
///
/// # Example
/// `options_page::press(world, options_page::AXES)`
pub(super) fn press(world: &mut BddWorld, label: &str) {
    reveal(world, label);
    click_ui(world, label);
}

/// A check box of the page has this state.
///
/// # Example
/// `options_page::is_checked(world, options_page::AXES, true)`
pub(super) fn is_checked(world: &mut BddWorld, label: &str, is_on: bool) {
    reveal(world, label);
    expect::widget_checked(world, &[label], is_on);
}

/// Click a check box, and see that it changes to this state.
///
/// # Example
/// `options_page::change(world, options_page::AXES, false)`
pub(super) fn change(world: &mut BddWorld, label: &str, is_on: bool) {
    is_checked(world, label, !is_on);
    press(world, label);
    is_checked(world, label, is_on);
}

/// Give a check box this state.
///
/// # Example
/// `options_page::set(world, options_page::AUTO_SCALE, true)`
pub(super) fn set(world: &mut BddWorld, label: &str, is_on: bool) {
    reveal(world, label);
    let field = world.find_widget(label);
    let field = field.unwrap_or_else(|cause| panic!("option {label:?}: {cause}"));
    if field.checked != is_on {
        press(world, label);
    }
    is_checked(world, label, is_on);
}

/// Use the changes, and close the options.
///
/// # Example
/// `options_page::accept(world)`
pub(super) fn accept(world: &mut BddWorld) {
    done_button::close_with(world, PANEL, "OK");
    is_open(world, false);
}

/// After Apply nothing is open to cancel, and the button of the window has the name Close.
///
/// # Example
/// `options_page::is_applied(world)`
pub(super) fn is_applied(world: &BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
    done_button::is_offered(world, PANEL, "Close");
}

/// Close the options after Apply.
///
/// # Example
/// `options_page::close_applied(world)`
pub(super) fn close_applied(world: &mut BddWorld) {
    done_button::close_with(world, PANEL, "Close");
    is_open(world, false);
}

/// Close the options, and drop the changes that are not applied.
///
/// # Example
/// `options_page::close(world)`
pub(super) fn close(world: &mut BddWorld) {
    done_button::close_with(world, PANEL, "Cancel");
    is_open(world, false);
}

/// The view shows the vertical axis of the open sketch, or it does not show it.
///
/// # Example
/// `options_page::axis_is_shown(world, false)`
pub(super) fn axis_is_shown(world: &mut BddWorld, shown: bool) {
    const VERTICAL_AXIS: view_colors::Color = [51, 204, 71];
    /// A place on the axis, in centimeters from the origin.
    const PLACE: [f64; 2] = [0.0, 2.0];
    pick::look_at_area(world, [0.0; 2], VIEW_CM);
    let [x, y] = pick::pixel_at(world, PLACE);
    view_colors::area_shows(world, [x - 4, y - 4, 9, 9], VERTICAL_AXIS, shown);
}

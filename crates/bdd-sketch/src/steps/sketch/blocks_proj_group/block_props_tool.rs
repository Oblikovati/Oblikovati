// SPDX-License-Identifier: GPL-2.0-only
//! The Geometry Properties window of a placed block, and the Color window behind it (#4430).

use super::{
    ops,
    placed_block::{self, Place, Shape},
};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::live_controls::{click_menu_row, click_node, eventually, nodes},
        sketch::{panel_checks, pick},
    },
    world::BddWorld,
};
use oblikovati_api::wire::SketchFormatModesView;

pub(super) const TITLE: &str = "Geometry Properties";
const COLOR_TITLE: &str = "Color";
pub(super) const COLOR: &str = "Line Color";
pub(super) const LINE_TYPE: &str = "Line Type";
pub(super) const WEIGHT: &str = "Line Weight";
pub(super) const SCALE: &str = "Scale value";
/// The basic color with the values 255, 128, 64.
const ORANGE_SWATCH: &str = "basic color 19 (255, 128, 64)";
pub(super) const ORANGE: [u8; 3] = [255, 128, 64];
/// `Block1` of the fixture with two blocks. Block1:2 is at the origin.
pub(super) const TWO_CIRCLES: Shape = Shape {
    corner: [0.0, 0.0],
    size: [10.0, 8.0],
    circles: &[([3.2, 4.0], 0.8), ([6.8, 4.0], 0.8)],
};

/// Look at the block at the origin and at the separate circles on both sides of it.
///
/// # Example
/// `props::look(world)`
pub(super) fn look(world: &mut BddWorld) {
    pick::look_at_area(world, [8.0, 4.0], 32.0);
}

/// Choose Properties in the browser menu of the placed block `row`.
///
/// # Example
/// `props::open(world, "Block1:2")`
pub(super) fn open(world: &mut BddWorld, row: &str) {
    look(world);
    placed_block::choose_in_menu(world, row, "Properties");
    expect::panel_open(world, &[TITLE], true);
}

/// The lists show the color, the type, and the weight of the line.
///
/// # Example
/// `props::shows(world, ["Red", "Default", "Default"])`
pub(super) fn shows(world: &BddWorld, [color, line_type, weight]: [&str; 3]) {
    expect::panel_open(world, &[TITLE], true);
    expect::field_value(world, COLOR, color);
    expect::field_value(world, LINE_TYPE, line_type);
    expect::field_value(world, WEIGHT, weight);
}

/// The box Scale, and the value beside it. The user can change the value only with the box on.
///
/// # Example
/// `props::has_scale(world, false, 1.0)`
pub(super) fn has_scale(world: &BddWorld, on: bool, value: f64) {
    expect::widget_checked(world, &["Scale"], on);
    panel_checks::number_is(world, SCALE, value);
    expect::field_enabled(world, SCALE, on);
}

/// Open `list` and click `choice`.
///
/// # Example
/// `props::choose(world, props::COLOR, "Cyan")`
pub(super) fn choose(world: &mut BddWorld, list: &str, choice: &str) {
    ops::click_ui(world, list);
    click_menu_row(world, choice);
}

/// Type `text` in place of the value of Scale.
///
/// # Example
/// `props::type_scale(world, "0")`
pub(super) fn type_scale(world: &mut BddWorld, text: &str) {
    ops::click_ui(world, SCALE);
    ops::press_ctrl(world, 'a');
    let typed = world.type_text(text);
    typed.unwrap_or_else(|cause| panic!("type {text:?} into {SCALE:?}: {cause}"));
}

/// Click a button of the Geometry Properties window.
///
/// # Example
/// `props::press(world, "Apply")`
pub(super) fn press(world: &mut BddWorld, name: &str) {
    let button = eventually("button", || {
        let all = nodes(world);
        let found = buttons(&all, name).next().cloned();
        found.ok_or_else(|| format!("{name:?}: expected a button"))
    });
    click_node(world, &button);
}

/// Click a button of the Color or the Warning window: it is above Geometry Properties, and both
/// have the same buttons.
///
/// # Example
/// `props::press_above(world, "OK")`
pub(super) fn press_above(world: &mut BddWorld, name: &str) {
    let button = eventually("button of the window in front", || {
        let all = nodes(world);
        let found = buttons(&all, name).nth(1).cloned();
        found.ok_or_else(|| format!("{name:?}: expected the button in two windows"))
    });
    click_node(world, &button);
}

fn buttons<'a>(all: &'a [A11yNode], name: &'a str) -> impl Iterator<Item = &'a A11yNode> {
    let is_button = move |node: &&A11yNode| node.role.contains("button") && node.name == name;
    all.iter().filter(is_button)
}

/// Close the window without a change.
///
/// # Example
/// `props::cancel(world)`
pub(super) fn cancel(world: &mut BddWorld) {
    press(world, "Cancel");
    expect::panel_open(world, &[TITLE], false);
}

/// Click Apply, and see that nothing is left to apply.
///
/// # Example
/// `props::apply(world)`
pub(super) fn apply(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], true);
    press(world, "Apply");
    is_applied(world);
}

/// The window is open, and it has no change to apply.
///
/// # Example
/// `props::is_applied(world)`
pub(super) fn is_applied(world: &BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::widget_enabled(world, &["Apply"], false);
}

/// Choose Select in the list of colors.
///
/// # Example
/// `props::open_colors(world)`
pub(super) fn open_colors(world: &mut BddWorld) {
    choose(world, COLOR, "Select");
    expect::panel_open(world, &[COLOR_TITLE], true);
}

/// Click the orange swatch in the Color window.
///
/// # Example
/// `props::pick_orange(world)`
pub(super) fn pick_orange(world: &mut BddWorld) {
    ops::click_ui(world, ORANGE_SWATCH);
}

/// Answer the Color window with OK or with Cancel.
///
/// # Example
/// `props::close_colors(world, true)`
pub(super) fn close_colors(world: &mut BddWorld, accept: bool) {
    press_above(world, if accept { "OK" } else { "Cancel" });
    expect::panel_open(world, &[COLOR_TITLE], false);
}

/// Give the block the orange color, and close the window.
///
/// # Example
/// `props::apply_orange(world)`
pub(super) fn apply_orange(world: &mut BddWorld) {
    close_colors(world, true);
    apply(world);
}

/// Show the formats of the curves in the sketch. No button of the window does this yet, thus the
/// request goes through the contract.
///
/// # Example
/// `props::show_formats(world)`
pub(super) fn show_formats(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let modes = client.sketch().format_modes();
    let mut modes = modes.expect("sketch.formatModes").modes;
    modes.suppress_format_overrides = false;
    let view = SketchFormatModesView { modes };
    let shown = client.sketch().set_format_modes(&view);
    let shown = shown.expect("sketch.setFormatModes").modes;
    assert!(!shown.suppress_format_overrides, "formats: {shown:?}");
}

/// Without a selection, the view shows the block at the origin in `color`.
///
/// # Example
/// `props::block_is(world, &props::TWO_CIRCLES, view_colors::RED)`
pub(super) fn block_is(world: &mut BddWorld, shape: &Shape, color: [u8; 3]) {
    placed_block::clear_selection(world);
    let places: Vec<Place> = shape.outline([0.0, 0.0]);
    placed_block::places_show(world, &places, color);
}

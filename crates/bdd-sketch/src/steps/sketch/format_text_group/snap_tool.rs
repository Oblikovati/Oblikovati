// SPDX-License-Identifier: GPL-2.0-only
//! Snap to Grid and the grid options in the live window (#4430). Each change comes from a menu or
//! from a panel of the application, thus no option comes from the API.

use super::{curve_format, ops};
use crate::{
    steps::{
        drawing::frame_probe::colors_at,
        expect,
        sketch::{
            dimensions_group::{annotation, round_tool},
            measure_tool,
            patterns_viewport_group::ops::set_field,
            pick::{self, Target},
            primitives_group::rect_tool,
            trace,
            transforms_group::done_button,
        },
    },
    world::BddWorld,
};
pub(crate) use oblikovati_bdd_core::steps::sketch::format_text_group::snap_tool::open_menu;

const ROW: &str = "Snap to Grid";
const OPTIONS: &str = "Sketch Options";
const DOCUMENT: &str = "Document Settings";
pub(super) const GRID: &str = "Show Grid";
pub(super) const MINOR_GRID: &str = "Show Minor Grid Lines";
/// The fields of the grid steps, in the unit of the document.
pub(super) const STEPS: [&str; 2] = ["X Snap Spacing", "Y Snap Spacing"];
/// Four pixels are one micrometer at this scale, in pixels for each millimeter. The place of the
/// pointer is a full pixel, and it must not change the third decimal of a measured position.
const POINTER_SCALE: f64 = 4000.0;
/// The size of the view for the checks of the grid, in centimeters.
const GRID_VIEW: f64 = 6.0;
/// The channels of a grey text differ less than this value.
const COLORED: u8 = 50;

/// The row of the open menu has a check mark, or it has none.
///
/// # Example
/// `snap_tool::row_is(world, true)`
pub(super) fn row_is(world: &BddWorld, on: bool) {
    match on {
        true => curve_format::row_is_checked(world, ROW),
        false => curve_format::row_is_unchecked(world, ROW),
    }
}

/// Choose Snap to Grid in the open menu.
///
/// # Example
/// `snap_tool::choose(world)`
pub(super) fn choose(world: &mut BddWorld) {
    curve_format::choose_row(world, ROW);
}

/// Set Snap to Grid through the sketch menu, and see its check mark.
///
/// # Example
/// `snap_tool::turn(world, false)`
pub(in crate::steps::sketch) fn turn(world: &mut BddWorld, on: bool) {
    open_menu(world);
    if curve_format::menu_row(world, ROW).checked != on {
        // The application saves this option, thus the next scenario must not get this window.
        world.shell.isolated_profile = true;
        choose(world);
        open_menu(world);
    }
    row_is(world, on);
    ops::tap_key(world, "Escape");
    expect::menu_open(world, false);
}

/// The text in the status bar has the color of an active option.
///
/// # Example
/// `snap_tool::status_is_highlighted(world)`
pub(super) fn status_is_highlighted(world: &mut BddWorld) {
    let cell = world
        .find_widget(ROW)
        .expect("the grid text of the status bar");
    let bounds = cell.bounds.expect("bounds of the grid text");
    let colors = colors_at(world, bounds);
    let is_colored = |color: &&[u8; 3]| {
        let [low, high] = [color.iter().min(), color.iter().max()].map(|part| *part.unwrap());
        high - low >= COLORED
    };
    assert!(
        colors.iter().any(|color| is_colored(&color)),
        "status bar {ROW:?}: expected a highlighted text, got only grey colors"
    );
}

/// Look at right angles at an area with many minor lines and some major lines.
///
/// # Example
/// `snap_tool::look_at_grid(world)`
pub(super) fn look_at_grid(world: &BddWorld) {
    pick::look_at_area(world, [0.0; 2], GRID_VIEW);
}

/// Open the panel with the sketch options of the application.
///
/// # Example
/// `snap_tool::open_options(world)`
pub(super) fn open_options(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
    annotation::choose_row(world, "Sketch Options...");
    options_are_open(world, true);
}

/// The panel with the sketch options is open, or it is closed.
///
/// # Example
/// `snap_tool::options_are_open(world, false)`
pub(super) fn options_are_open(world: &mut BddWorld, open: bool) {
    expect::panel_open(world, &[OPTIONS], open);
}

/// Set the check boxes of the open options panel.
///
/// # Example
/// `snap_tool::set_switches(world, &[(snap_tool::GRID, true)])`
pub(super) fn set_switches(world: &mut BddWorld, switches: &[(&str, bool)]) {
    for (name, on) in switches {
        let found = world.find_widget(name);
        let shown = found.unwrap_or_else(|cause| panic!("option {name:?}: {cause}"));
        if shown.checked != *on {
            ops::click_ui(world, name);
        }
        expect::widget_checked(world, &[name], *on);
    }
}

/// Open the options, set the check boxes, and accept the panel.
///
/// # Example
/// `snap_tool::apply_switches(world, &[(snap_tool::GRID, true)])`
pub(super) fn apply_switches(world: &mut BddWorld, switches: &[(&str, bool)]) {
    open_options(world);
    set_switches(world, switches);
    // Without a change, the panel offers Close in place of OK.
    let nodes = world.query_widgets().expect("accessible widgets");
    match nodes
        .iter()
        .any(|node| node.role == "button" && node.name == "OK")
    {
        true => ops::click_ui(world, "OK"),
        false => done_button::close_panel(world),
    }
    options_are_open(world, false);
}

/// Open the settings of the document at the page Sketch.
///
/// # Example
/// `snap_tool::open_document_page(world)`
pub(super) fn open_document_page(world: &mut BddWorld) {
    ops::open_ribbon_tool(world, "Tools", "Document Settings");
    expect::panel_open(world, &[DOCUMENT], true);
    if world.find_widget(STEPS[0]).is_err() {
        world
            .click_widget_with_role("Sketch", "tab")
            .expect("the page Sketch of Document Settings");
    }
    expect::text_shown(world, &STEPS);
}

/// Type the grid steps in the open page, in millimeters.
///
/// # Example
/// `snap_tool::type_steps(world, [5.0, 3.0])`
pub(super) fn type_steps(world: &mut BddWorld, millimeters: [f64; 2]) {
    for (field, step) in STEPS.into_iter().zip(millimeters) {
        set_field(world, field, &step.to_string());
    }
}

/// The open page shows these grid steps, in millimeters with three decimals.
///
/// # Example
/// `snap_tool::steps_are(world, [5.0, 3.0])`
pub(super) fn steps_are(world: &BddWorld, millimeters: [f64; 2]) {
    for (axis, step) in millimeters.into_iter().enumerate() {
        step_is(world, axis, step);
    }
}

/// The field of one axis shows this grid step, in millimeters with three decimals.
///
/// # Example
/// `snap_tool::step_is(world, 0, 5.0)`
pub(super) fn step_is(world: &BddWorld, axis: usize, step: f64) {
    let text = format!("{step:.3} mm");
    expect::text_shown(world, &[&text]);
    expect::field_value(world, STEPS[axis], &text);
}

/// Give the document its grid steps, in millimeters, and accept the settings.
///
/// # Example
/// `snap_tool::apply_steps(world, [5.0, 3.0])`
pub(super) fn apply_steps(world: &mut BddWorld, millimeters: [f64; 2]) {
    open_document_page(world);
    type_steps(world, millimeters);
    ops::click_ui(world, "OK");
    expect::panel_open(world, &[DOCUMENT], false);
}

/// Look at `place`, in centimeters, so that a pixel is less than one micrometer.
///
/// # Example
/// `snap_tool::look_at_pointer(world, [-15.0511, 18.2986])`
pub(super) fn look_at_pointer(world: &mut BddWorld, place: [f64; 2]) {
    let text = serde_json::to_string(&place).expect("a place as JSON");
    world.sketch.kv.insert("snap_pointer".into(), text);
    pick::look_at_scale(world, place, POINTER_SCALE);
}

/// Set Snap to Grid, draw a point at the place of [`look_at_pointer`], and leave Point.
///
/// # Example
/// `snap_tool::draw_point(world, true)`
pub(super) fn draw_point(world: &mut BddWorld, snaps: bool) {
    let place = world.sketch.kv.get("snap_pointer");
    let place = place.expect("the place of an earlier step");
    let place: [f64; 2] = serde_json::from_str(place).expect("a place as JSON");
    turn(world, snaps);
    trace::note_start(world);
    ops::invoke_command(world, "Sketch.Point");
    // The start of a command changes the view, as the click on a free place for the menu does.
    pick::look_at_scale(world, place, POINTER_SCALE);
    pick::click(world, Target::At(place));
    round_tool::leave(world);
    trace::has_new(world, "point", 1);
}

/// Draw a rectangle between two corners in centimeters. The snap puts the corners on the grid.
///
/// # Example
/// `snap_tool::draw_rectangle(world, [[-5.0, -5.0], [-2.0, -3.0]])`
pub(super) fn draw_rectangle(world: &mut BddWorld, corners: [[f64; 2]; 2]) {
    let [first, second] = corners;
    let middle = [0, 1].map(|axis| (first[axis] + second[axis]) * 0.5);
    turn(world, true);
    trace::note_start(world);
    rect_tool::start(world, rect_tool::TWO_POINT);
    pick::look_at_area(world, middle, 2.0 * (second[0] - first[0]).abs());
    for corner in corners {
        pick::click(world, Target::At(corner));
    }
    round_tool::leave(world);
    trace::has_new(world, "line", 4);
}

/// Measure the newest point of the sketch.
///
/// # Example
/// `snap_tool::measure_newest(world)`
pub(super) fn measure_newest(world: &mut BddWorld) {
    let rows = ops::active_sketch_entities(world);
    let newest = rows.iter().filter(|row| row.kind == "point");
    let newest = newest.max_by_key(|row| row.id).expect("a sketch point");
    let place = ops::entity_points_cm(newest)[0];
    pick::look_at_scale(world, place, POINTER_SCALE);
    measure_tool::select(world, &[Target::At(place)]);
}

/// Close Measure and take the point back.
///
/// # Example
/// `snap_tool::remove_point(world)`
pub(super) fn remove_point(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
    trace::went_away(world);
}

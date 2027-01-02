// SPDX-License-Identifier: GPL-2.0-only
//! The Geometry Format window of the live application (#4430): the pointer opens the lists, the
//! color dialog, and the dialogs of the line types.

use super::ops;
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        sketch::{
            pick::{self, Target},
            shared::unfold_tool,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use std::{path::Path, time::Duration};

pub(super) const WINDOW: &str = "Geometry Format";
pub(super) const COLOR: &str = "Line Color";
pub(super) const LINE_TYPE: &str = "Line Type";
pub(super) const WEIGHT: &str = "Line Weight";
pub(super) const SELECT_TYPE: &str = "Select Line Type";
pub(super) const LOAD_TYPES: &str = "Load Line Types";
pub(super) const TYPE_FILE: &str = "Open Line Type File";
pub(super) const LIN_FILE: &str = "fixtures/cad/geometry-format/scenario-lines.lin";
const ROW: &str = "list item";
const TIME: Duration = Duration::from_secs(3);

/// Click the button in the ribbon, if the window is not open.
///
/// # Example
/// `format_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    if !is_open(world) {
        unfold_tool(world, "Format", WINDOW);
        ops::click_ui(world, WINDOW);
    }
    expect::panel_open(world, &[WINDOW], true);
}

/// Close the window with Escape and open it again: it shows what the document holds.
///
/// # Example
/// `format_tool::reopen(world)`
pub(super) fn reopen(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    expect::panel_open(world, &[WINDOW], false);
    open(world);
}

fn is_open(world: &BddWorld) -> bool {
    let nodes = world.query_widgets().expect("widgets of the window");
    nodes
        .iter()
        .any(|node| node.name == COLOR && node.bounds.is_some())
}

/// Select the curve at `target` and open the window.
///
/// # Example
/// `format_tool::open_for(world, Target::At([1.0, 2.0]))`
pub(super) fn open_for(world: &mut BddWorld, target: Target) {
    pick::click(world, target);
    expect::selected(world, 1);
    open(world);
}

/// Open `list`, and leave it open.
///
/// # Example
/// `format_tool::drop_list(world, format_tool::COLOR)`
pub(super) fn drop_list(world: &mut BddWorld, list: &str) {
    open(world);
    ops::click_ui(world, list);
    list_is_open(world, true);
}

/// One of the three lists of the window is open, or none is. Each has the row Default.
///
/// # Example
/// `format_tool::list_is_open(world, false)`
pub(super) fn list_is_open(world: &BddWorld, open: bool) {
    let is_row = |node: &A11yNode| node.role == ROW && node.name == "Default";
    let settled = wait_for(TIME, || {
        let nodes = world.query_widgets().ok()?;
        (nodes.iter().any(is_row) == open).then_some(())
    });
    assert!(settled.is_some(), "list: expected open = {open}");
}

/// Choose `row` in the open list.
///
/// # Example
/// `format_tool::choose_row(world, "Select")`
pub(super) fn choose_row(world: &mut BddWorld, row: &str) {
    let node = row_in_view(world, row);
    let at = node.center().expect("place of the row");
    world.click_at(at).expect("click the row");
}

/// Where the open list shows `row`, after the wheel turns that show it.
///
/// # Example
/// `format_tool::row_place(world, "Dashed")`
pub(super) fn row_place(world: &mut BddWorld, row: &str) -> [i16; 4] {
    row_in_view(world, row).bounds.expect("place of the row")
}

fn row_in_view(world: &mut BddWorld, row: &str) -> A11yNode {
    let found = wait_for(TIME, || {
        let nodes = world.query_widgets().ok()?;
        nodes
            .into_iter()
            .rfind(|node| node.role == ROW && node.name == row)
    });
    let found = found.unwrap_or_else(|| panic!("list: expected the row {row:?}"));
    let shown = world.scroll_into_view(found);
    shown.unwrap_or_else(|cause| panic!("row {row:?}: {cause}"))
}

/// The open list shows each of `rows` when the user turns the wheel.
///
/// # Example
/// `format_tool::offers(world, &["0.05 mm"])`
pub(super) fn offers(world: &mut BddWorld, rows: &[&str]) {
    list_is_open(world, true);
    for row in rows {
        let place = row_in_view(world, row).center();
        assert!(
            place.is_some(),
            "row {row:?}: expected a place on the screen"
        );
    }
}

/// Choose `row` in `list`; the list closes and shows the row.
///
/// # Example
/// `format_tool::choose(world, format_tool::COLOR, "Red")`
pub(in crate::steps::sketch) fn choose(world: &mut BddWorld, list: &str, row: &str) {
    drop_list(world, list);
    choose_row(world, row);
    list_is_open(world, false);
    expect::field_value(world, list, row);
}

/// The three lists show these values.
///
/// # Example
/// `format_tool::shows(world, ["Dashed", "Red", "0.51 mm"])`
pub(super) fn shows(world: &mut BddWorld, [line_type, color, weight]: [&str; 3]) {
    expect::panel_open(world, &[WINDOW], true);
    expect::field_value(world, LINE_TYPE, line_type);
    expect::field_value(world, COLOR, color);
    expect::field_value(world, WEIGHT, weight);
}

/// Click a free place: the selection and the window go away.
///
/// # Example
/// `format_tool::clear(world)`
pub(super) fn clear(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
    expect::selected(world, 0);
    expect::panel_open(world, &[WINDOW], false);
}

/// Open the color dialog with Select in the color list.
///
/// # Example
/// `format_tool::open_colors(world)`
pub(super) fn open_colors(world: &mut BddWorld) {
    drop_list(world, COLOR);
    choose_row(world, "Select");
    expect::panel_open(world, &["Color"], true);
}

/// Show the fields of a new color in the open color dialog.
///
/// # Example
/// `format_tool::define_colors(world)`
pub(super) fn define_colors(world: &mut BddWorld) {
    ops::click_ui(world, "Define Custom Colors");
    expect::text_shown(world, &["Color Field", "Brightness"]);
}

/// Write the three parts of a color, each in its field.
///
/// # Example
/// `format_tool::enter_rgb(world, ["12", "234", "56"])`
pub(super) fn enter_rgb(world: &mut BddWorld, parts: [&str; 3]) {
    for (field, part) in ["Red", "Green", "Blue"].into_iter().zip(parts) {
        fill(world, field, part);
        text_is(world, field, part);
    }
}

/// The field `label` holds exactly `text`.
///
/// # Example
/// `format_tool::text_is(world, "Hue", "088")`
pub(super) fn text_is(world: &BddWorld, label: &str, text: &str) {
    let mut found = String::new();
    let settled = wait_for(TIME, || {
        found = world.find_widget(label).ok()?.value;
        (found == text).then_some(())
    });
    assert!(
        settled.is_some(),
        "field {label:?}: expected {text:?}, got {found:?}"
    );
}

/// The hue, the saturation, and the luminance are these, within the rounding of the parts.
///
/// # Example
/// `format_tool::shows_hsl(world, [88, 217, 118])`
pub(super) fn shows_hsl(world: &BddWorld, parts: [i32; 3]) {
    for (field, expected) in ["Hue", "Saturation", "Luminance"].into_iter().zip(parts) {
        let near = wait_for(TIME, || {
            let found: i32 = world.find_widget(field).ok()?.value.trim().parse().ok()?;
            ((found - expected).abs() <= HSL_ROUNDING).then_some(())
        });
        assert!(near.is_some(), "field {field:?}: expected {expected}");
    }
}

/// Write `text` in the field `label` in the place of its old text.
///
/// # Example
/// `format_tool::fill(world, "Red", "12")`
pub(super) fn fill(world: &mut BddWorld, label: &str, text: &str) {
    let clicked = world.click_widget_with_role(label, "text");
    clicked.unwrap_or_else(|cause| panic!("field {label:?}: {cause}"));
    ops::press_ctrl(world, 'a');
    ops::type_value(world, text);
}

/// Draw a line with two clicks below the curves of the scenarios.
///
/// # Example
/// `format_tool::draw_line(world)`
pub(super) fn draw_line(world: &mut BddWorld) {
    ops::open_ribbon_tool(world, "Sketch", "Line");
    for place in NEW_LINE {
        pick::click(world, Target::At(place));
    }
    expect::sketch_has(world, "line", 2);
}

/// The ends of the new line, in centimeters. It is not horizontal, thus it gets no constraint.
const NEW_LINE: [[f64; 2]; 2] = [[2.4, -1.4], [5.0, -0.6]];

/// Show or hide the formats with the check box of the window.
///
/// # Example
/// `format_tool::show_formats(world, false)`
pub(super) fn show_formats(world: &mut BddWorld, on: bool) {
    open(world);
    expect::widget_checked(world, &["Show Format"], !on);
    ops::click_ui(world, "Show Format");
    expect::widget_checked(world, &["Show Format"], on);
}

/// Open the window that selects a type with Other in the list.
///
/// # Example
/// `format_tool::open_other(world)`
pub(super) fn open_other(world: &mut BddWorld) {
    drop_list(world, LINE_TYPE);
    choose_row(world, "Other");
    expect::panel_open(world, &[SELECT_TYPE], true);
}

/// Open the window that loads types.
///
/// # Example
/// `format_tool::open_load(world)`
pub(super) fn open_load(world: &mut BddWorld) {
    ops::click_ui(world, "Load");
    expect::panel_open(world, &[LOAD_TYPES], true);
}

/// Open the window that finds a definition file.
///
/// # Example
/// `format_tool::browse(world)`
pub(super) fn browse(world: &mut BddWorld) {
    ops::click_ui(world, "Browse");
    expect::panel_open(world, &[TYPE_FILE], true);
}

/// Accept the scenario file `relative` in the open file window.
///
/// # Example
/// `format_tool::open_file(world, format_tool::LIN_FILE)`
pub(super) fn open_file(world: &mut BddWorld, relative: &str) {
    let path = world.copy_pinned_fixture(relative);
    let path = path.unwrap_or_else(|cause| panic!("copy {relative:?}: {cause}"));
    accept_path(world, &path);
}

/// Accept the file at `path` in the open file window. It becomes the definition file.
///
/// # Example
/// `format_tool::accept_path(world, &folder.join("acadiso.lin"))`
pub(super) fn accept_path(world: &mut BddWorld, path: &Path) {
    fill(world, "File name", &path.display().to_string());
    click_front(world, "Open");
    expect::panel_open(world, &[TYPE_FILE], false);
    let name = path.file_name().expect("name of the file");
    expect::text_shown(world, &[&name.to_string_lossy()]);
}

/// The button `name` of the window in front. The windows below it can have the same button.
fn front_button(world: &BddWorld, name: &str) -> A11yNode {
    let found = wait_for(TIME, || {
        let nodes = world.query_widgets().ok()?;
        let is_it =
            |node: &A11yNode| node.role == "button" && node.name == name && node.bounds.is_some();
        nodes.into_iter().rfind(is_it)
    });
    found.unwrap_or_else(|| panic!("button {name:?}: expected on the screen"))
}

/// Click the button `name` of the window in front.
///
/// # Example
/// `format_tool::click_front(world, "Cancel")`
pub(super) fn click_front(world: &mut BddWorld, name: &str) {
    let at = front_button(world, name).center();
    let clicked = world.click_at(at.expect("place of the button"));
    clicked.unwrap_or_else(|cause| panic!("click {name:?}: {cause}"));
}

/// OK of the window in front is available, or it is not.
///
/// # Example
/// `format_tool::can_accept(world, false)`
pub(super) fn can_accept(world: &BddWorld, available: bool) {
    let settled = wait_for(TIME, || {
        (front_button(world, "OK").enabled == available).then_some(())
    });
    assert!(settled.is_some(), "OK: expected available = {available}");
}

/// Load the type `name` of the scenario file and give it to the curve that is selected.
///
/// # Example
/// `format_tool::apply_loaded(world, "BORDER")`
pub(in crate::steps::sketch) fn apply_loaded(world: &mut BddWorld, name: &str) {
    open_other(world);
    open_load(world);
    browse(world);
    open_file(world, LIN_FILE);
    choose_row(world, name);
    click_front(world, "OK");
    expect::panel_open(world, &[LOAD_TYPES], false);
    click_front(world, "OK");
    expect::panel_open(world, &[SELECT_TYPE], false);
    expect::field_value(world, LINE_TYPE, name);
}

/// No list on the screen has the row `name`.
///
/// # Example
/// `format_tool::has_no_row(world, "BORDER")`
pub(super) fn has_no_row(world: &BddWorld, name: &str) {
    let nodes = world.query_widgets().expect("widgets of the window");
    let row = nodes
        .iter()
        .find(|node| node.role == ROW && node.name == name);
    assert_eq!(row, None, "list: expected no row {name:?}");
}

/// The row `name` of the list in front is the selected one.
///
/// # Example
/// `format_tool::row_is_selected(world, "BORDER")`
pub(super) fn row_is_selected(world: &mut BddWorld, name: &str) {
    let selected = wait_for(TIME, || {
        let nodes = world.query_widgets().ok()?;
        let row = nodes
            .iter()
            .rfind(|node| node.role == ROW && node.name == name)?;
        row.checked.then_some(())
    });
    assert!(selected.is_some(), "row {name:?}: expected it selected");
}

/// No row of the list in front is selected.
///
/// # Example
/// `format_tool::no_row_is_selected(world)`
pub(super) fn no_row_is_selected(world: &BddWorld) {
    let nodes = world.query_widgets().expect("widgets of the window");
    let selected = nodes.iter().find(|node| node.role == ROW && node.checked);
    assert_eq!(selected, None, "line types: expected no selected row");
}

/// Turn the wheel over the list of the window in front until its last row is on the screen.
///
/// # Example
/// `format_tool::page_to_end(world, "By Layer")`
pub(super) fn page_to_end(world: &mut BddWorld, first: &str) {
    let at = row_in_view(world, first)
        .center()
        .expect("place of the row");
    for _ in 0..PAGES {
        world.scroll_at(at[0], at[1], PAGE).expect("turn the wheel");
    }
}

/// More pages than the longest list of the scenarios has.
const PAGES: usize = 8;
/// Down: a turn away from the user has a positive number.
const PAGE: i16 = -5;
const HSL_ROUNDING: i32 = 2;

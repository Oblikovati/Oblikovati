// SPDX-License-Identifier: GPL-2.0-only
//! The work of a user with the Text command of a sketch and with its Format Text window (#4429).

use super::canvas;
use crate::{
    steps::{
        drawing::text_ui::{FORMAT_TEXT, focus_text, text_area_holds, wait_for_text, write_text},
        expect,
        shell::{
            live_controls::{click, click_menu_row, control, eventually},
            shared::{press_live_combo, tap_live_key, type_live_text},
        },
    },
    world::BddWorld,
};

const TEXT_TOOL: &str = "Sketch.Text";
/// The places of the texts, as parts of the window: the browser is at the left, and the window
/// for the text is in a lower corner.
const PLACES: [[f64; 2]; 3] = [[0.62, 0.42], [0.78, 0.42], [0.62, 0.62]];
const DRAG_STEPS: usize = 12;
const LAST_PLACE: &str = "place of the last sketch text";

/// The tool that is in use; empty when the sketch is at Ready.
fn active_tool(world: &BddWorld) -> Result<String, String> {
    let state = world.client()?.interaction().state();
    Ok(state.map_err(|cause| cause.to_string())?.active_tool)
}

/// The Text command waits for a place, or the sketch is at Ready.
///
/// # Example
/// `editor::expect_placing(world, true)`
pub(super) fn expect_placing(world: &BddWorld, placing: bool) {
    let wanted = if placing { TEXT_TOOL } else { "" };
    eventually("tool of the sketch", || {
        let tool = active_tool(world)?;
        let message = || format!("expected {wanted:?}, got {tool:?}");
        (tool == wanted).then_some(()).ok_or_else(message)
    });
}

/// Start Text from the ribbon. The command stays in use after a text, thus it can already wait.
pub(super) fn start(world: &mut BddWorld) {
    if active_tool(world).as_deref() != Ok(TEXT_TOOL) {
        click(world, "tab", "Sketch");
        click(world, "button", "Text");
    }
    expect_placing(world, true);
}

fn pixel(world: &BddWorld, nth: usize) -> [i16; 2] {
    let bounds = world.window_bounds().expect("bounds of the main window");
    let along = |axis: usize| {
        let size = f64::from(bounds[axis + 2]);
        bounds[axis] + (PLACES[nth][axis] * size).round() as i16
    };
    [along(0), along(1)]
}

/// Click an empty place for the text number `nth` of the scenario, from zero.
pub(super) fn place(world: &mut BddWorld, nth: usize) {
    let [x, y] = pixel(world, nth);
    world.click_at([x, y]).expect("click the place of the text");
    let memory = &mut world.shell.places_before;
    memory.insert(LAST_PLACE.into(), [x, y, 0, 0]);
}

/// Drag a box for a text, with the place `nth` as its first corner.
pub(super) fn drag_box(world: &mut BddWorld, nth: usize) {
    const BOX: [i16; 2] = [120, 60];
    let [x, y] = pixel(world, nth);
    let end = [x + BOX[0], y + BOX[1]];
    world
        .drag_between([x, y], end, DRAG_STEPS)
        .expect("drag the text box");
    let memory = &mut world.shell.places_before;
    memory.insert(LAST_PLACE.into(), [x, y, 0, 0]);
}

/// Open the window for a text that the file already has.
pub(super) fn open_at(world: &mut BddWorld, [x, y]: [i16; 2]) {
    let memory = &mut world.shell.places_before;
    memory.insert(LAST_PLACE.into(), [x, y, 0, 0]);
    reopen(world);
}

/// The pixel of the last text that the scenario placed.
pub(super) fn last_place(world: &BddWorld) -> [i16; 2] {
    let place = world.shell.places_before.get(LAST_PLACE);
    let [x, y, ..] = *place.expect("a text that the scenario placed before this step");
    [x, y]
}

pub(super) fn place_again(world: &mut BddWorld) {
    let at = last_place(world);
    world.click_at(at).expect("click the same place");
}

/// Start Text and open its window at the place `nth`.
pub(super) fn open_new(world: &mut BddWorld, nth: usize) {
    start(world);
    place(world, nth);
    expect_open(world, true);
}

pub(super) fn expect_open(world: &BddWorld, open: bool) {
    expect::panel_open(world, &[FORMAT_TEXT], open);
    if open {
        // The window takes its size in its first frames, and its widgets have no place before that.
        eventually("text area of the window", || {
            let area = control(world, "text", "Text")?;
            let place = area.center();
            place.ok_or_else(|| "expected a place in the window".into())
        });
    }
}

/// The window is open and its text area has `content`.
pub(super) fn expect_content(world: &BddWorld, content: &str) {
    expect_open(world, true);
    text_area_holds(world, content);
}

/// The upper edge of a row in the formatted text of the window.
///
/// # Example
/// `editor::row_top(world, "ab")`
pub(super) fn row_top(world: &BddWorld, row: &str) -> i16 {
    let [_, top, ..] = wait_for_text(world, true, row, "regular");
    top
}

/// Type at the cursor of the empty text area.
pub(super) fn write(world: &mut BddWorld, content: &str) {
    write_text(world, content);
}

pub(super) fn select_all(world: &mut BddWorld) {
    focus_text(world);
    press_live_combo(world, "Control", "a");
}

/// Select the full text and type `content` in its place.
pub(super) fn replace(world: &mut BddWorld, content: &str) {
    select_all(world);
    type_live_text(world, content);
    text_area_holds(world, content);
}

/// Click a button of the window, such as "Bold".
pub(super) fn press(world: &mut BddWorld, button: &str) {
    expect_open(world, true);
    let is_box = control(world, "check box", button).is_ok();
    click(world, if is_box { "check box" } else { "button" }, button);
}

/// Accept or cancel the text, and wait until the window is closed.
pub(super) fn close(world: &mut BddWorld, accept: bool) {
    press(world, if accept { "OK" } else { "Cancel" });
    expect_open(world, false);
}

/// Leave the Text command.
pub(super) fn leave(world: &mut BddWorld) {
    if active_tool(world).as_deref() == Ok(TEXT_TOOL) {
        tap_live_key(world, "Escape");
    }
    expect_placing(world, false);
}

/// Choose an option of a list of the window.
///
/// # Example
/// `editor::choose(world, "Font", "Arial")`
pub(super) fn choose(world: &mut BddWorld, list: &str, option: &str) {
    open_list(world, list);
    click_menu_row(world, option);
}

pub(super) fn open_list(world: &mut BddWorld, list: &str) {
    expect_open(world, true);
    click(world, "list item", list);
}

/// Replace the value of a field and go to the next field, which applies it.
///
/// # Example
/// `editor::type_in(world, "Width", "50")`
pub(super) fn type_in(world: &mut BddWorld, field: &str, value: &str) {
    expect_open(world, true);
    click(world, "text", field);
    press_live_combo(world, "Control", "a");
    type_live_text(world, value);
    tap_live_key(world, "Tab");
}

/// Open the window for the accepted text at the last place.
pub(super) fn reopen(world: &mut BddWorld) {
    let at = last_place(world);
    canvas::resting_camera(world);
    world.right_click_at(at).expect("right-click the text");
    click_menu_row(world, "Edit Text");
    expect_open(world, true);
}

/// Put the value of a property or a parameter into the text.
///
/// # Example
/// `editor::insert(world, "Parameters - Model", "d0 = 10")`
pub(super) fn insert(world: &mut BddWorld, kind: &str, name: &str) {
    choose(world, "Type", kind);
    let is_parameter = kind.starts_with("Parameters");
    choose(
        world,
        ["Property", "Parameter"][usize::from(is_parameter)],
        name,
    );
    press(world, "Insert");
}

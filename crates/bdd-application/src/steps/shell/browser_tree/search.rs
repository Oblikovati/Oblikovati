// SPDX-License-Identifier: GPL-2.0-only
//! Search the tree of the browser with the field below its tab.

use super::{tree, view_colors};
use crate::{
    input_actions::KEYSYM_CONTROL_L,
    steps::{
        expect,
        shell::live_controls::{await_absent, await_control, click, control},
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

pub(super) const FIELD: &str = "Search";
const CLEAR: &str = "×";
const TIME_OF_A_KEY: Duration = Duration::from_secs(1);
pub(super) const NO_RESULTS: &str = "No matching entries";

pub(super) fn open_field(world: &mut BddWorld) {
    click(world, "button", "Find in Model Browser");
    let _ = await_control(world, "text", FIELD);
}

/// The window draws some frames for each key. The software renderer is slower than the keys, thus
/// a long query needs more time than the other fields.
pub(super) fn write_query(world: &mut BddWorld, query: &str) {
    world.type_text(query).expect("type the query");
    let time = TIME_OF_A_KEY * query.len() as u32;
    let _ = wait_for(time, || {
        (control(world, "text", FIELD).ok()?.value == query).then_some(())
    });
    expect::field_value(world, FIELD, query);
}

#[when(expr = "the user opens browser search and enters {string}")]
fn search_for(world: &mut BddWorld, query: String) {
    open_field(world);
    write_query(world, &query);
}

#[given("the browser search field contains \"axis\"")]
fn field_has_axis(world: &mut BddWorld) {
    search_for(world, "axis".into());
}

#[when(expr = "the user selects all search text and replaces it with {string}")]
fn replace_query(world: &mut BddWorld, query: String) {
    let all = world.key_combo(&[KEYSYM_CONTROL_L], b'a' as u32);
    all.expect("select the text");
    write_query(world, &query);
}

#[when("the user opens browser search")]
fn open_search(world: &mut BddWorld) {
    open_field(world);
}

#[when("the user clears the search text")]
#[when("the user clears the search query")]
#[when("I activate the search field close control")]
#[when("the user activates the search field close control")]
#[when("the user clears the search using the search close control")]
fn clear_query(world: &mut BddWorld) {
    click(world, "button", CLEAR);
    expect::field_value(world, FIELD, "");
}

#[when("the user closes browser search")]
#[when("the user activates the search close control again")]
#[when("I activate the close control again")]
#[when("the user activates the close control again")]
pub(super) fn close_field(world: &mut BddWorld) {
    click(world, "button", CLEAR);
}

#[when("the user clears the search and closes the empty search field")]
#[when("the user clears the query and closes the empty search field")]
fn clear_and_close(world: &mut BddWorld) {
    clear_query(world);
    close_field(world);
    field_is_closed(world);
}

#[then("the search text is cleared")]
fn field_is_empty(world: &mut BddWorld) {
    expect::field_value(world, FIELD, "");
}

#[then("the search query remains visible in the field")]
fn field_keeps_query(world: &mut BddWorld) {
    expect::field_value(world, FIELD, "zzq-nomatch");
}

/// The application keeps an open field from the scenario before: the first click on the close
/// control removes the query, and the second one closes the field.
pub(super) fn start_closed(world: &mut BddWorld) {
    // The browser is away for some frames while a document opens; its field comes back with it.
    let _ = await_control(world, "button", "Find in Model Browser");
    if let Ok(field) = control(world, "text", FIELD) {
        if !field.value.is_empty() {
            clear_query(world);
        }
        close_field(world);
    }
    field_is_closed(world);
}

#[then("the search field disappears")]
#[then("the search field closes")]
pub(super) fn field_is_closed(world: &mut BddWorld) {
    await_absent(world, "text", FIELD);
}

#[then("the browser shows matching extrusion rows and their ancestor hierarchy")]
fn extrusion_is_found(world: &mut BddWorld) {
    tree::expect_rows(world, &["Extrusion", "Features"], true);
}

#[then("unrelated origin rows are absent from the filtered tree")]
fn origin_is_filtered(world: &mut BddWorld) {
    tree::expect_rows(world, &tree::origin_rows(), false);
}

#[given("the model browser shows its normal hierarchy")]
#[then("the normal model hierarchy returns")]
#[then("the normal hierarchy remains visible")]
#[then("the unfiltered browser tree is displayed")]
#[then("the unfiltered browser tree returns")]
fn tree_is_complete(world: &mut BddWorld) {
    let branches = ["Model State", "View", "Solid Bodies", "Origin", "Features"];
    tree::expect_rows(world, &branches, true);
}

#[given("the model browser contains X Axis, Y Axis and Z Axis under Origin")]
#[given("its model browser contains X Axis, Y Axis and Z Axis under Origin")]
fn axes_are_there(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin"], true);
    tree::expect_rows(world, &tree::AXES, true);
}

#[given("X Axis, Y Axis and Z Axis are displayed under Origin")]
#[then("the browser shows the three matching axes under Origin")]
#[then("the browser displays X Axis, Y Axis and Z Axis under Origin")]
fn axes_are_found(world: &mut BddWorld) {
    axes_are_there(world);
    tree::expect_rows(world, &tree::PLANES, false);
}

#[then("the browser displays YZ Plane, XZ Plane and XY Plane under Origin")]
fn planes_are_found(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin"], true);
    tree::expect_rows(world, &tree::PLANES, true);
    tree::expect_rows(world, &tree::AXES, false);
}

#[then("the browser displays a no-results message instead of the axis rows")]
fn nothing_is_found(world: &mut BddWorld) {
    expect::text_shown(world, &[NO_RESULTS]);
    tree::expect_rows(world, &tree::AXES, false);
}

#[when("the user selects X Axis in the filtered results")]
fn choose_x(world: &mut BddWorld) {
    tree::choose(world, "X Axis");
}

#[then("the X Axis row is highlighted")]
fn x_is_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "X Axis", true);
}

#[then("X Axis remains selected and highlighted in the viewport")]
fn x_stays_chosen(world: &mut BddWorld) {
    x_is_chosen(world);
    view_colors::expect_blue(world, true);
}

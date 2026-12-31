// SPDX-License-Identifier: GPL-2.0-only
//! Close Loop on a planar control-vertex spline: its instructions and its first pick (#4430).

use super::{
    super::{
        dimensions_group::annotation,
        pick::{self, Target},
        primitives_group::rect_tool,
        shared_asserts::{active_sketch_entities, entity_points_cm},
    },
    common, spline_draw,
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{then, when};

/// The words that the scenarios quote from the instructions.
const CONNECTED: [&str; 2] = ["connected", "loop"];
/// The names of the message frequencies, as the other dialogs of the application write them.
const ALWAYS: &str = "Always show this message";
const FOREVER: &str = "Suppress permanently";
const PROMPT: [&str; 2] = ["Select sketch geometry", "loop"];

#[when("the user select Close Loop from its context menu")]
#[when("the user choose Close Loop from its menu")]
fn choose_close_loop(world: &mut BddWorld) {
    annotation::note_shape(world);
    spline_draw::choose_curve_menu(world, "Close Loop");
}

#[when("the user choose Close Loop and acknowledge its instructions")]
fn choose_close_loop_and_ok(world: &mut BddWorld) {
    choose_close_loop(world);
    close_loop_instructions(world);
    common::click_ui(world, "OK");
    // The panel of the command has the same title as its instructions.
    expect::no_dialog_except(world, &["Close Loop"]);
    expect::text_absent(world, &CONNECTED[..1]);
}

#[then("instructions request connected curves until the loop is closed")]
#[then("an instruction dialog describes selecting connected curves until closure")]
fn close_loop_instructions(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &CONNECTED);
}

#[then("it describes Ctrl-click to clear selections")]
fn close_loop_ctrl_click(world: &mut BddWorld) {
    expect::text_shown(world, &["Ctrl"]);
}

#[then("the message preference reads Always show this message")]
#[then("Always show this message is the current preference")]
fn close_loop_pref_always(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &[ALWAYS]);
}

#[when("the user expand the message preference list")]
fn expand_close_loop_pref_list(world: &mut BddWorld) {
    common::click_ui(world, ALWAYS);
}

#[then(
    "always, once per operation, suppress this session and suppress forever choices are visible"
)]
fn close_loop_pref_choices_visible(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            ALWAYS,
            "Show once per operation",
            "Suppress for this session",
            FOREVER,
        ],
    );
}

#[then("the list closes with Always show this message retained")]
fn close_loop_list_closed(world: &mut BddWorld) {
    expect::text_absent(world, &[FOREVER]);
    close_loop_pref_always(world);
}

#[then("the dialog closes and the open spline remains unchanged")]
fn close_loop_dialog_closed(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    annotation::shape_unmoved(world);
}

#[then("the instruction dialog closes before curve selection")]
fn close_loop_closed_before_selection(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
}

#[then(regex = r"^Ready shows (\d+) dimensions needed with the open fixture retained$")]
fn ready_with_open_fixture(world: &mut BddWorld, count: i64) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, count);
    annotation::shape_unmoved(world);
}

#[then("the status requests sketch geometry to close the loop")]
fn close_loop_prompt_active(world: &mut BddWorld) {
    expect::status(world, &PROMPT);
}

#[when("the user clicks an edge of the separate rectangle")]
fn click_separate_rectangle_edge(world: &mut BddWorld) {
    let rows = active_sketch_entities(world);
    let edge = rows.iter().find(|row| row.kind == "line");
    let ends = entity_points_cm(edge.expect("a side of the rectangle"));
    let middle = [0, 1].map(|axis| (ends[0][axis] + ends[1][axis]) * 0.5);
    pick::click(world, Target::At(middle));
}

#[then("no visible connection is added and the selection prompt remains")]
fn no_connection_added(world: &mut BddWorld) {
    annotation::shape_unmoved(world);
    expect::status(world, &PROMPT);
}

#[then("Ready returns with the open spline retained")]
fn ready_open_spline_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    annotation::shape_unmoved(world);
    rect_tool::leave(world);
}

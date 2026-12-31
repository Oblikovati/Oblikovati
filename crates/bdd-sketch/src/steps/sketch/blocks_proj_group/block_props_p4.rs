// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306): the window of the application does the
//! work, and the steps look at its result (#4430).

use super::{
    block_props_tool::{self as props, TWO_CIRCLES},
    block_tool, format_tool, ops, placed_block,
};
use crate::{
    steps::{
        expect,
        shell::live_controls::click_menu_row,
        sketch::view_colors::{CYAN, RED},
    },
    world::BddWorld,
};
use cucumber::{then, when};
use oblikovati_bdd_core::KEYSYM_ALT_L;

/// The name for the properties of the placed block in the notes of the scenario.
const INSTANCE_NOTE: &str = "block-properties.instance";
const FIRST_WEIGHT: &str = "0.13 mm";
const LAST_WEIGHT: &str = "3.99 mm";

#[when("the user activate Show Format")]
fn activate_show_format(world: &mut BddWorld) {
    format_tool::activate(world);
}

fn outline_is_broken(world: &mut BddWorld, broken: bool) {
    props::block_is(world, &TWO_CIRCLES, RED);
    placed_block::top_is_broken(world, &TWO_CIRCLES, [0.0, 0.0], broken);
}

#[then("the block rectangle and its circles display interrupted red outlines")]
#[then("the interrupted appearance returns")]
fn block_displays_interrupted_red(world: &mut BddWorld) {
    outline_is_broken(world, true);
}

#[when("the user reopen properties")]
fn reopen_properties(world: &mut BddWorld) {
    props::open(world, "Block1:2");
}

#[then("Dashed and unchecked Scale with disabled 1,00 are retained")]
fn dashed_and_unchecked_scale_retained(world: &mut BddWorld) {
    props::shows(world, ["Red", "Dashed", "Default"]);
    props::has_scale(world, false, 1.0);
}

#[when("the user select Default Line Type, click OK and clear selection")]
fn select_default_line_type_ok_clear(world: &mut BddWorld) {
    props::choose(world, props::LINE_TYPE, "Default");
    props::press(world, "OK");
    placed_block::clear_selection(world);
}

#[then("the block outlines display continuous red lines")]
#[then("the continuous appearance returns")]
fn block_displays_continuous_red(world: &mut BddWorld) {
    outline_is_broken(world, false);
}

/// A click gives the focus to the list and opens it, and the next one closes it again. Escape
/// also closes the window.
#[when("the user focus Line Weight and press Alt+Down")]
fn focus_line_weight_alt_down(world: &mut BddWorld) {
    ops::click_ui(world, props::WEIGHT);
    expect::text_shown(world, &[FIRST_WEIGHT]);
    ops::click_ui(world, props::WEIGHT);
    expect::text_absent(world, &[FIRST_WEIGHT]);
    let down = crate::named_key_keysym("Down").expect("Down");
    let pressed = world.key_combo(&[KEYSYM_ALT_L], down);
    pressed.expect("press Alt+Down");
}

/// The list does not have room for all weights, thus it scrolls.
#[then("line-weight choices and scrollbar are visible")]
fn line_weight_choices_visible(world: &mut BddWorld) {
    expect::text_shown(world, &[FIRST_WEIGHT, "0.25 mm"]);
    expect::text_absent(world, &[LAST_WEIGHT]);
}

#[when("the user select 1,19 mm and click Apply")]
fn select_119_mm_apply(world: &mut BddWorld) {
    click_menu_row(world, "1.19 mm");
    props::apply(world);
}

#[then("1,19 mm is displayed with Apply disabled and the dialog stays open")]
fn weight_119_applied_dialog_open(world: &mut BddWorld) {
    props::shows(world, ["Red", "Default", "1.19 mm"]);
    props::is_applied(world);
}

#[then("Line Weight is Default")]
fn line_weight_is_default(world: &mut BddWorld) {
    expect::field_value(world, props::WEIGHT, "Default");
}

#[then("Line Type is Default, color is Red and Scale remains off")]
fn line_type_default_red_scale_off(world: &mut BddWorld) {
    props::shows(world, ["Red", "Default", "Default"]);
    props::has_scale(world, false, 1.0);
}

const LINE_LOOK: [&str; 3] = ["Default", "Dashed", "0.61 mm"];

#[when("the user inspect the instance Properties and then definition Properties")]
fn inspect_instance_then_definition(world: &mut BddWorld) {
    props::open(world, "Block1:1");
    props::shows(world, LINE_LOOK);
    props::has_scale(world, false, 1.0);
    let notes = &mut world.sketch.kv;
    notes.insert(INSTANCE_NOTE.into(), LINE_LOOK.join(", "));
    props::cancel(world);
    block_tool::open_definition_properties(world);
}

#[then("both show Default color, Dashed, 0.61 mm and Scale off")]
fn both_show_default_dashed_061(world: &mut BddWorld) {
    let instance = world.sketch.kv.get(INSTANCE_NOTE);
    assert_eq!(instance, Some(&LINE_LOOK.join(", ")), "placed block");
    props::shows(world, LINE_LOOK);
    props::has_scale(world, false, 1.0);
}

#[when("the user select Cyan in definition Properties and click Apply")]
fn select_cyan_definition_apply(world: &mut BddWorld) {
    props::choose(world, props::COLOR, "Cyan");
    props::apply(world);
}

#[then("the line becomes cyan and the dialog stays open with Apply disabled")]
fn line_becomes_cyan_dialog_open(world: &mut BddWorld) {
    placed_block::places_show(world, &[super::explode_block_p1::ON_LINE], CYAN);
    props::is_applied(world);
}

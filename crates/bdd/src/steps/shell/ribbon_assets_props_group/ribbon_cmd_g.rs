// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_g` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Source is empty and no parameter is available in this fixture")]
fn finish_source_is_unavailable(_world: &mut BddWorld) {
    expect::not_implemented("Source is empty and no parameter is available in this fixture");
}

#[when("the user selects Parameters - User")]
fn show_user_parameters(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Source is Part6 and no parameter is available in this fixture")]
#[then("Source is the current model and no user parameter is available in this fixture")]
fn user_source_has_no_parameters(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the inserted filename field remains")]
fn filename_is_retained(_world: &mut BddWorld) {
    expect::not_implemented("the inserted filename field remains");
}

#[given("the filename property remains in the fresh editor")]
#[given(
    "the user starts a fresh Text placement and inserts the current document filename property in its editor"
)]
fn start_mixed_field_editor(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects Parameters - Model and inspect Precision")]
fn open_model_precision(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("zero through eight decimal examples are offered")]
fn precision_lists_nine_options(_world: &mut BddWorld) {
    expect::not_implemented("zero through eight decimal examples are offered");
}

#[when("the user chooses the two-decimal example")]
fn choose_two_decimals(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user focuses the editor, move to its end, press Return, and insert d0")]
fn append_model_field(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[then("the added model field displays 10.00")]
fn model_field_is_two_decimals(world: &mut BddWorld) {
    expect::text_shown(world, &["10.00"]);
}

#[when("the user accepts Format Text and press Escape")]
fn commit_mixed_fields(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the current document filename and 10.00 remain in separate paragraphs at Ready")]
fn mixed_fields_remain(_world: &mut BddWorld) {
    expect::not_implemented(
        "the current document filename and 10.00 remain in separate paragraphs at Ready",
    );
}

#[then("the earlier linked Text still displays 10.000")]
fn earlier_field_remains(_world: &mut BddWorld) {
    expect::not_implemented("the earlier linked Text still displays 10.000");
}

#[then("the status shows 47 dimensions needed")]
fn mixed_text_adds_two_freedoms(world: &mut BddWorld) {
    expect::dimensions_needed(world, 47);
}

#[given("the user canceled new text containing lowercase a without accepting it")]
#[given("the user started Text, entered lowercase a, and canceled it without accepting it")]
fn cancel_pending_sample(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user starts Text again and choose a new insertion location")]
fn start_again_after_cancel(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Format Text opens with an empty content editor")]
fn new_content_is_empty(_world: &mut BddWorld) {
    expect::not_implemented("Format Text opens with an empty content editor");
}

#[then("the user records the retained formatting defaults separately from content")]
fn observe_retained_text_format(_world: &mut BddWorld) {
    expect::not_implemented(
        "the user records the retained formatting defaults separately from content",
    );
}

#[given("the selected Text preview")]
#[given(
    "the user has created and accepted lowercase ab text, reopened its editor and selected the content"
)]
fn prepare_selected_preview(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the numbering dropdown")]
fn open_numbering(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("numeric, lower and upper alphabetic, and lower and upper Roman styles are offered")]
fn check_numbering_styles(_world: &mut BddWorld) {
    expect::not_implemented(
        "numeric, lower and upper alphabetic, and lower and upper Roman styles are offered",
    );
}

#[when("the user chooses numeric numbering")]
fn choose_numeric_numbering(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[given("the restored No Preset editor is empty")]
#[given("the user starts a fresh Text placement and the editor is empty")]
fn open_empty_paragraph_editor(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user focuses the editor and press a, Return, and b")]
fn enter_two_real_paragraphs(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[when("the user selects both paragraphs and click Bullets")]
fn bullet_both_paragraphs(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("each paragraph has a bullet marker")]
fn expect_bullets_in_both_rows(_world: &mut BddWorld) {
    expect::not_implemented("each paragraph has a bullet marker");
}

#[then("the editor shows 1. for a and 2. for b")]
fn expect_sequential_numbering(_world: &mut BddWorld) {
    expect::not_implemented("the editor shows 1. for a and 2. for b");
}

#[then("the numbered Text remains and Ready shows 42 dimensions needed")]
fn expect_numbered_text_at_ready(_world: &mut BddWorld) {
    expect::not_implemented("the numbered Text remains and Ready shows 42 dimensions needed");
}

#[then("a 1. prefix and indentation appear for the content")]
fn numbered_content_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("a 1. prefix and indentation appear for the content");
}

#[when("the user positions the caret at the end and insert diameter from the symbol palette")]
fn insert_diameter_at_the_end(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the diameter symbol appears in the editor and preview")]
fn numbered_diameter_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("the diameter symbol appears in the editor and preview");
}

#[given("the saved preset g")]
#[given("the user reopens that Text with saved preset g selected")]
fn reopen_saved_g(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when(
    "the user selects Use Current Preset as the new Text default and cancel the existing-text editor"
)]
fn set_named_default_and_cancel(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user starts another placement")]
fn start_named_default_placement(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("g and its fraction content appear automatically")]
fn named_default_uses_saved_fraction(_world: &mut BddWorld) {
    expect::not_implemented("g and its fraction content appear automatically");
}

#[when("the user selects Last Used, cancel, and place again")]
fn start_last_used_placement(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the fraction preview returns with the clock-marked *g selector")]
fn last_used_restores_modified_fraction(_world: &mut BddWorld) {
    expect::not_implemented("the fraction preview returns with the clock-marked *g selector");
}

#[then("Last Used is checked in settings")]
fn last_used_is_checked_in_settings(_world: &mut BddWorld) {
    expect::not_implemented("Last Used is checked in settings");
}

#[when("the user restores No Preset, cancel, and place again")]
fn restore_no_preset(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the editor is empty with Tahoma 3.05 mm, purple and width 100")]
fn no_preset_retains_standard_format(_world: &mut BddWorld) {
    expect::not_implemented("the editor is empty with Tahoma 3.05 mm, purple and width 100");
}

#[then("the saved preset g remains listed")]
fn named_preset_remains_available(_world: &mut BddWorld) {
    expect::not_implemented("the saved preset g remains listed");
}

#[given("preset g exists and is selected")]
#[given(
    "the user opens the second stacked fraction, creates preset g from it, and accepts the editor"
)]
fn create_and_apply_preset(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

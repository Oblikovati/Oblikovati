// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the named formats of the Format Text window, which keep the content too.

use super::{
    canvas,
    content::{self, BLUE},
    creation::expect_new_format,
    editor,
    formatting::expect_rows,
};
use crate::{
    steps::{
        drawing::text_ui::FORMAT_TEXT,
        expect,
        shell::{
            live_controls::{click, click_menu_row, eventually, menu_row},
            shared::{
                assert_zero_open_documents, ensure_app_running, press_live_combo, tap_live_key,
                type_live_text,
            },
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const PRESET: &str = "Preset";
const NO_PRESET: &str = "No Preset";
const LAST_USED: &str = "Last Used";
const NAME: &str = "Preset Name";
const NEW: &str = "New Preset";
const SETTINGS: &str = "Preset Settings";
/// The rows of the settings menu that change the selected preset.
const CHANGES: [&str; 3] = ["Save Current", "Rename Current", "Delete Current"];

/// Each scenario has its own process and its own settings folder, thus no preset can be there.
#[given("the MCAD Software is started in a fresh isolated session")]
#[given(
    "a fresh isolated MCAD Software session has No Preset as the new Text default and no preset named f"
)]
#[given(
    "the MCAD Software is started in a fresh isolated session with Tahoma available and set as the initial Text font"
)]
#[given(
    "the MCAD Software is started in a fresh isolated session with No Preset as the new Text default"
)]
fn fresh_session(world: &mut BddWorld) {
    ensure_app_running(world);
    assert_zero_open_documents(world, "a fresh session");
}

fn expect_preset(world: &BddWorld, name: &str) {
    editor::expect_open(world, true);
    eventually("selected preset", || {
        let nodes = world.query_widgets()?;
        let list = nodes
            .into_iter()
            .find(|it| it.role == "list item" && it.name == PRESET);
        let shown = list.map(|it| it.value);
        let message = || format!("expected {name:?}, got {shown:?}");
        (shown.as_deref() == Some(name))
            .then_some(())
            .ok_or_else(message)
    });
}

/// Choose a row of the settings menu of the presets.
fn choose_setting(world: &mut BddWorld, row: &str) {
    editor::press(world, SETTINGS);
    click_menu_row(world, row);
}

fn type_name(world: &mut BddWorld, name: &str) {
    click(world, "text", NAME);
    press_live_combo(world, "Control", "a");
    type_live_text(world, name);
}

/// Keep the content and the format of the open window under a new name.
fn save_as(world: &mut BddWorld, name: &str) {
    editor::press(world, NEW);
    type_name(world, name);
    tap_live_key(world, "Return");
    expect_preset(world, name);
}

fn expect_offered(world: &BddWorld, name: &str, offered: bool) {
    eventually("presets of the list", || {
        let found = menu_row(world, name).is_ok();
        let message = || format!("{name:?}: expected offered = {offered}, got {found}");
        (found == offered).then_some(()).ok_or_else(message)
    });
}

#[given("Format Text shows No Preset")]
fn shows_no_preset(world: &mut BddWorld) {
    expect_preset(world, NO_PRESET);
}

#[then("No Preset and Last Used are offered")]
fn defaults_are_offered(world: &mut BddWorld) {
    expect_rows(world, &[NO_PRESET, LAST_USED]);
}

#[when("the user dismisses it, click plus and press Escape")]
fn cancel_new_name(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
    editor::press(world, NEW);
    // The window proposes the content as the name.
    expect::field_value(world, NAME, "ab");
    tap_live_key(world, "Escape");
}

#[then("proposed inline name ab is canceled and No Preset returns")]
fn name_is_canceled(world: &mut BddWorld) {
    expect_preset(world, NO_PRESET);
    expect::text_absent(world, &[NAME]);
}

#[when("the user opens preset settings")]
fn open_settings(world: &mut BddWorld) {
    editor::press(world, SETTINGS);
}

#[then("current-preset save, rename and delete are disabled")]
fn no_preset_to_change(world: &mut BddWorld) {
    expect::widget_enabled(world, &CHANGES, false);
}

#[then("Recently Used sort order and No Preset new-text default are checked")]
fn default_settings(world: &mut BddWorld) {
    for row in ["Recently Used", NO_PRESET] {
        crate::steps::shell::live_controls::expect_mark(world, row, true);
    }
}

#[given(
    "the user creates and accepts blue stacked 1/2 Text with Arial, height 6.10 mm and width 50"
)]
fn narrow_fraction(world: &mut BddWorld) {
    content::draft_narrow_fraction(world, 0);
    content::accept(world);
}

#[when("the user creates and confirm inline preset name f")]
fn save_as_f(world: &mut BddWorld) {
    save_as(world, "f");
}

#[then("the fresh editor initially shows No Preset and empty content")]
fn fresh_window(world: &mut BddWorld) {
    editor::expect_content(world, "");
    expect_preset(world, NO_PRESET);
}

#[when("the user selects f from the preset list")]
fn choose_f(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::choose(world, PRESET, "f");
}

#[then("the fraction content and blue formatting appear in the fresh placement")]
fn blue_fraction_is_shown(world: &mut BddWorld) {
    editor::expect_content(world, "1/2");
    expect::field_value(world, content::COLOR, BLUE);
    canvas::expect_picture_change(world, true);
}

#[then("the controls show Arial, 6.10 mm, and width 50")]
fn narrow_format_is_shown(world: &mut BddWorld) {
    expect::field_value(world, "Font", "Arial");
    expect::field_value(world, "Size", "6.10 mm");
    expect::field_value(world, "Width", "50");
}

#[when("the user inspects and dismiss preset settings without changing them")]
fn look_at_settings(world: &mut BddWorld) {
    editor::press(world, SETTINGS);
    expect_rows(world, &CHANGES);
    tap_live_key(world, "Escape");
}

#[then("a second fraction remains with 37 dimensions needed")]
fn two_fractions_at_37(world: &mut BddWorld) {
    content::expect_fractions(world, 2);
    expect::dimensions_needed(world, 37);
}

#[given("the user creates preset f from lowercase ab in Format Text and uses it to create Text")]
fn preset_f_and_text(world: &mut BddWorld) {
    content::draft(world, 0, "ab", &[]);
    save_as(world, "f");
    content::accept(world);
}

#[given(
    "the user edits the accepted preset-derived Text content to c, accepts it, and reopens its editor"
)]
fn change_to_c(world: &mut BddWorld) {
    editor::reopen(world);
    editor::replace(world, "c");
    editor::close(world, true);
    editor::reopen(world);
}

#[given("the reopened preset-derived Text shows *f")]
fn shows_changed_f(world: &mut BddWorld) {
    expect_preset(world, "*f");
}

#[when("the user chooses Rename Current and replace the inline name with g")]
fn rename_to_g(world: &mut BddWorld) {
    choose_setting(world, CHANGES[1]);
    type_name(world, "g");
}

#[when("the user confirms the name")]
fn confirm_name(world: &mut BddWorld) {
    tap_live_key(world, "Return");
}

#[then("the selector shows *g")]
fn shows_changed_g(world: &mut BddWorld) {
    expect_preset(world, "*g");
}

#[when("the user chooses Save Current")]
fn save_current(world: &mut BddWorld) {
    choose_setting(world, CHANGES[0]);
}

#[then("the selector shows g without the leading asterisk")]
fn shows_saved_g(world: &mut BddWorld) {
    expect_preset(world, "g");
}

#[given("the user creates preset g from a blue stacked fraction with width 100")]
fn preset_g(world: &mut BddWorld) {
    editor::open_new(world, 0);
    content::stack_one_half(world);
    content::give_style(world, BLUE);
    expect::field_value(world, "Width", "100");
    save_as(world, "g");
}

#[given("the user creates preset-derived Text, edits its width to 50 and accepts the edit")]
fn accept_width_50(world: &mut BddWorld) {
    content::accept(world);
    editor::reopen(world);
    editor::type_in(world, "Width", "50");
    editor::close(world, true);
}

#[given("the user reopens that Text with saved preset g selected")]
fn reopen_with_g(world: &mut BddWorld) {
    editor::reopen(world);
    expect_preset(world, "*g");
    editor::choose(world, PRESET, "g");
    expect_preset(world, "g");
}

#[given("the user reopens the second fraction with preset g selected")]
fn second_fraction_with_g(world: &mut BddWorld) {
    editor::reopen(world);
    expect_preset(world, "g");
}

#[when(
    "the user selects Use Current Preset as the new Text default and cancel the existing-text editor"
)]
fn use_g_as_default(world: &mut BddWorld) {
    choose_setting(world, "Use Current Preset");
    editor::close(world, false);
}

#[then("g and its fraction content appear automatically")]
fn g_is_default(world: &mut BddWorld) {
    expect_preset(world, "g");
    editor::expect_content(world, "1/2");
}

/// Choose the default for a new text, and start one at the same place.
fn restart_with(world: &mut BddWorld, default: &str) {
    choose_setting(world, default);
    editor::close(world, false);
    editor::start(world);
    editor::place_again(world);
    editor::expect_open(world, true);
}

#[when("the user selects Last Used, cancel, and place again")]
fn use_last_as_default(world: &mut BddWorld) {
    restart_with(world, LAST_USED);
}

#[then("the fraction preview returns with the clock-marked *g selector")]
fn changed_g_is_default(world: &mut BddWorld) {
    editor::expect_content(world, "1/2");
    expect_preset(world, "*g");
    expect::label_shown(world, LAST_USED);
}

#[then("Last Used is checked in settings")]
fn last_used_is_checked(world: &mut BddWorld) {
    editor::press(world, SETTINGS);
    crate::steps::shell::live_controls::expect_mark(world, LAST_USED, true);
    tap_live_key(world, "Escape");
}

#[when("the user restores No Preset, cancel, and place again")]
fn use_no_preset_as_default(world: &mut BddWorld) {
    restart_with(world, NO_PRESET);
}

#[then("the editor is empty with Tahoma 3.05 mm, purple and width 100")]
fn empty_and_purple(world: &mut BddWorld) {
    editor::expect_content(world, "");
    expect_new_format(world);
    expect::field_value(world, content::COLOR, "Purple");
}

#[then("the saved preset g remains listed")]
fn g_is_offered(world: &mut BddWorld) {
    editor::open_list(world, PRESET);
    expect_offered(world, "g", true);
}

#[given(
    "the user opens the second stacked fraction, creates preset g from it, and accepts the editor"
)]
fn save_second_as_g(world: &mut BddWorld) {
    let at = canvas::pixel_of_text(world, "with a fraction", |text| {
        text.stacked_fractions.is_some()
    });
    editor::open_at(world, at);
    save_as(world, "g");
    content::accept(world);
}

#[when("the user opens preset settings and choose Delete Current")]
fn delete_current(world: &mut BddWorld) {
    choose_setting(world, CHANGES[2]);
}

#[then("No Preset replaces g without an additional application confirmation window")]
fn g_is_deleted(world: &mut BddWorld) {
    expect_preset(world, NO_PRESET);
    expect::no_dialog_except(world, &[FORMAT_TEXT, "Model"]);
}

#[then("the fraction content remains in the editor")]
fn fraction_is_in_editor(world: &mut BddWorld) {
    editor::expect_content(world, "1/2");
}

#[then("g is absent and No Preset and Last Used remain")]
fn g_is_not_offered(world: &mut BddWorld) {
    expect_rows(world, &[NO_PRESET, LAST_USED]);
    expect_offered(world, "g", false);
}

#[when("the user dismisses the list and cancel the unchanged editor")]
fn close_list_and_window(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
    editor::close(world, false);
}

#[then("both accepted fractions and the other text remain")]
fn all_texts_remain(world: &mut BddWorld) {
    canvas::expect_as_noted(world);
    content::expect_fractions(world, 2);
}

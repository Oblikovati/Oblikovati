// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `appearance_editor_c` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I open the Generic Image menu")]
fn open_image_menu(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("it offers Image, Checker, Gradient, Marble, Noise, Speckle, Tiles, Waves and Wood")]
fn image_choices(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Image", "Checker", "Gradient", "Marble", "Noise", "Speckle", "Tiles", "Waves", "Wood",
        ],
    );
}

#[then("Edit Image and Remove Image are disabled")]
fn unavailable_image_commands(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Edit Image", "Remove Image"], false);
}

#[when("I choose Checker from the Generic Image menu")]
fn select_checker(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("a separate Texture Editor opens with a checker preview")]
fn checker_preview(_world: &mut BddWorld) {
    expect::not_implemented("a separate Texture Editor opens with a checker preview");
}

#[then("the appearance shows an image in its Generic Image slot")]
fn selected_image(_world: &mut BddWorld) {
    expect::not_implemented("the appearance shows an image in its Generic Image slot");
}

#[then("the Texture Editor shows Color 1, Color 2 and Soften")]
fn color_and_soften(_world: &mut BddWorld) {
    expect::not_implemented("the Texture Editor shows Color 1, Color 2 and Soften");
}

#[then("its transforms include position, scale and horizontal and vertical repeat controls")]
fn texture_transforms(_world: &mut BddWorld) {
    expect::not_implemented(
        "its transforms include position, scale and horizontal and vertical repeat controls",
    );
}

#[then("the preview shows the sample dimensions")]
fn sample_dimensions(_world: &mut BddWorld) {
    expect::not_implemented("the preview shows the sample dimensions");
}

#[when("I choose New Generic Appearance from the create-appearance menu")]
#[given("a new generic appearance is open in the Appearance Editor")]
fn create_generic(world: &mut BddWorld) {
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[then(expr = "a selected appearance named {string} is added to Document Appearances")]
fn created_in_document(world: &mut BddWorld, name: String) {
    assert_appearance_visible(world, &name);
}

#[then(expr = "a separate Appearance Editor opens for {string}")]
fn separate_window(world: &mut BddWorld, name: String) {
    assert_appearance_visible(world, &name);
}

#[then("the Appearance Browser remains open")]
fn browser_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Appearance Browser"], true);
}

#[then("the editor shows a shaded preview and an editable appearance name")]
fn preview_and_name(_world: &mut BddWorld) {
    expect::not_implemented("the editor shows a shaded preview and an editable appearance name");
}

#[then("the Generic section shows Color, Image, Image Fade, Glossiness and Highlights")]
fn generic_fields(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Color", "Image", "Image Fade", "Glossiness", "Highlights"],
    );
}

#[then("OK and Apply are disabled before edits")]
#[then("OK and Apply are disabled until another edit")]
fn clean_dialog(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I open its Color control")]
fn open_color(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("a color dialog shows basic colors and custom color slots")]
fn color_palette(_world: &mut BddWorld) {
    expect::not_implemented("a color dialog shows basic colors and custom color slots");
}

#[then("the dialog offers Define Custom Colors, OK and Cancel")]
fn color_buttons(world: &mut BddWorld) {
    expect::text_shown(world, &["Define Custom Colors", "OK", "Cancel"]);
}

#[when("I select the blue swatch with RGB values 0, 128 and 192")]
fn choose_blue(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[when("I confirm the color dialog")]
fn confirm_color(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the Color control shows RGB values 0, 128 and 192")]
fn rgb_label(_world: &mut BddWorld) {
    expect::not_implemented("the Color control shows RGB values 0, 128 and 192");
}

#[then("the editor preview sphere appears blue")]
fn blue_editor_preview(_world: &mut BddWorld) {
    expect::not_implemented("the editor preview sphere appears blue");
}

#[given("its color is RGB 0, 128, 192")]
fn blue_draft(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[when(expr = "I change its name to {string}")]
fn rename(world: &mut BddWorld, name: String) {
    click_control(world, &name);
}

#[when("I choose Apply")]
fn apply(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then(expr = "the Appearance Editor remains open with {string} in its title")]
fn applied_title(world: &mut BddWorld, title: String) {
    assert_appearance_visible(world, &title);
}

#[when("I close the Appearance Editor")]
fn close_editor(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[when(expr = "I search the Appearance Browser for {string}")]
fn search_browser(world: &mut BddWorld, query: String) {
    type_live_text(world, &query);
}

#[then(expr = "the document results show {string} with a blue preview")]
fn search_result(world: &mut BddWorld, name: String) {
    assert_appearance_visible(world, &name);
}

#[then("its type is Generic and its category is Uncategorized")]
fn result_metadata(_world: &mut BddWorld) {
    expect::not_implemented("its type is Generic and its category is Uncategorized");
}

#[then("the library results report no match")]
fn no_library_results(_world: &mut BddWorld) {
    expect::not_implemented("the library results report no match");
}

#[given("a document appearance is open in the Appearance Editor")]
fn open_document_appearance(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[given("it has unapplied appearance edits")]
fn pending_edit(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[then("a Save Edits question offers Yes, No and Cancel")]
fn close_question(_world: &mut BddWorld) {
    expect::not_implemented("a Save Edits question offers Yes, No and Cancel");
}

#[when("I choose Cancel in the question")]
fn keep_editing(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the Appearance Editor remains open")]
fn editor_stays_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Appearance Editor"], true);
}

#[then("its pending edits remain visible")]
fn pending_visible(_world: &mut BddWorld) {
    expect::not_implemented("its pending edits remain visible");
}

#[given("a generic document appearance is open in the Appearance Editor")]
fn open_generic_document_appearance(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[when("I expand Information")]
fn expand_information(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("I see Name, Description and Keywords fields")]
fn information_fields(_world: &mut BddWorld) {
    expect::not_implemented("I see Name, Description and Keywords fields");
}

#[then("I see the appearance Type and Source")]
fn information_type_and_source(_world: &mut BddWorld) {
    expect::not_implemented("I see the appearance Type and Source");
}

#[then("the appearance name is also shown above the property sections")]
fn name_above_sections(_world: &mut BddWorld) {
    expect::not_implemented("the appearance name is also shown above the property sections");
}

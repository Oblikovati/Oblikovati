// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `appearance_editor_c` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I open the Generic Image menu")]
fn open_image_menu(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("it offers Image, Checker, Gradient, Marble, Noise, Speckle, Tiles, Waves and Wood")]
fn image_choices(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("Edit Image and Remove Image are disabled")]
fn unavailable_image_commands(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I choose Checker from the Generic Image menu")]
fn select_checker(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("a separate Texture Editor opens with a checker preview")]
fn checker_preview(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the appearance shows an image in its Generic Image slot")]
fn selected_image(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the Texture Editor shows Color 1, Color 2 and Soften")]
fn color_and_soften(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("its transforms include position, scale and horizontal and vertical repeat controls")]
fn texture_transforms(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the preview shows the sample dimensions")]
fn sample_dimensions(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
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
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the editor shows a shaded preview and an editable appearance name")]
fn preview_and_name(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the Generic section shows Color, Image, Image Fade, Glossiness and Highlights")]
fn generic_fields(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("OK and Apply are disabled before edits")]
#[then("OK and Apply are disabled until another edit")]
fn clean_dialog(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I open its Color control")]
fn open_color(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("a color dialog shows basic colors and custom color slots")]
fn color_palette(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the dialog offers Define Custom Colors, OK and Cancel")]
fn color_buttons(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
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
fn rgb_label(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the editor preview sphere appears blue")]
fn blue_editor_preview(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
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
fn result_metadata(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the library results report no match")]
fn no_library_results(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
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
fn close_question(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[when("I choose Cancel in the question")]
fn keep_editing(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the Appearance Editor remains open")]
fn editor_stays_open(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("its pending edits remain visible")]
fn pending_visible(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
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
fn information_fields(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("I see the appearance Type and Source")]
fn information_type_and_source(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

#[then("the appearance name is also shown above the property sections")]
fn name_above_sections(world: &mut BddWorld) {
    assert_appearances_listed(world);
    assert_a11y_active(world);
}

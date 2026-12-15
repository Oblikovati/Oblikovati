// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `appearance_editor_c` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I open the Generic Image menu")]
fn open_image_menu(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "open_image_menu");
}

#[then("it offers Image, Checker, Gradient, Marble, Noise, Speckle, Tiles, Waves and Wood")]
fn image_choices(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "image_choices");
}

#[then("Edit Image and Remove Image are disabled")]
fn unavailable_image_commands(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "unavailable_image_commands");
}

#[when("I choose Checker from the Generic Image menu")]
fn select_checker(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "select_checker");
}

#[then("a separate Texture Editor opens with a checker preview")]
fn checker_preview(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "checker_preview");
}

#[then("the appearance shows an image in its Generic Image slot")]
fn selected_image(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "selected_image");
}

#[then("the Texture Editor shows Color 1, Color 2 and Soften")]
fn color_and_soften(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "color_and_soften");
}

#[then("its transforms include position, scale and horizontal and vertical repeat controls")]
fn texture_transforms(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "texture_transforms");
}

#[then("the preview shows the sample dimensions")]
fn sample_dimensions(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "sample_dimensions");
}

#[when("I choose New Generic Appearance from the create-appearance menu")]
#[given("a new generic appearance is open in the Appearance Editor")]
fn create_generic(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "create_generic");
}

#[then(expr = "a selected appearance named {string} is added to Document Appearances")]
fn created_in_document(world: &mut BddWorld, name: String) {
    set_kv(world, "appearance_editor.created_in_document", name);
    step_check(world, "appearance_editor", "created_in_document");
}

#[then(expr = "a separate Appearance Editor opens for {string}")]
fn separate_window(world: &mut BddWorld, name: String) {
    set_kv(world, "appearance_editor.separate_window", name);
    step_check(world, "appearance_editor", "separate_window");
}

#[then("the Appearance Browser remains open")]
fn browser_open(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "browser_open");
}

#[then("the editor shows a shaded preview and an editable appearance name")]
fn preview_and_name(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "preview_and_name");
}

#[then("the Generic section shows Color, Image, Image Fade, Glossiness and Highlights")]
fn generic_fields(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "generic_fields");
}

#[then("OK and Apply are disabled before edits")]
#[then("OK and Apply are disabled until another edit")]
fn clean_dialog(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "clean_dialog");
}

#[when("I open its Color control")]
fn open_color(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "open_color");
}

#[then("a color dialog shows basic colors and custom color slots")]
fn color_palette(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "color_palette");
}

#[then("the dialog offers Define Custom Colors, OK and Cancel")]
fn color_buttons(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "color_buttons");
}

#[when("I select the blue swatch with RGB values 0, 128 and 192")]
fn choose_blue(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "choose_blue");
}

#[when("I confirm the color dialog")]
fn confirm_color(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "confirm_color");
}

#[then("the Color control shows RGB values 0, 128 and 192")]
fn rgb_label(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "rgb_label");
}

#[then("the editor preview sphere appears blue")]
fn blue_editor_preview(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "blue_editor_preview");
}

#[given("its color is RGB 0, 128, 192")]
fn blue_draft(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "blue_draft");
}

#[when(expr = "I change its name to {string}")]
fn rename(world: &mut BddWorld, name: String) {
    set_kv(world, "appearance_editor.rename", name);
    step_op(world, "appearance_editor", "rename");
}

#[when("I choose Apply")]
fn apply(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "apply");
}

#[then(expr = "the Appearance Editor remains open with {string} in its title")]
fn applied_title(world: &mut BddWorld, title: String) {
    set_kv(world, "appearance_editor.applied_title", title);
    step_check(world, "appearance_editor", "applied_title");
}

#[when("I close the Appearance Editor")]
fn close_editor(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "close_editor");
}

#[when(expr = "I search the Appearance Browser for {string}")]
fn search_browser(world: &mut BddWorld, query: String) {
    set_kv(world, "appearance_editor.search_browser", query);
    step_op(world, "appearance_editor", "search_browser");
}

#[then(expr = "the document results show {string} with a blue preview")]
fn search_result(world: &mut BddWorld, name: String) {
    set_kv(world, "appearance_editor.search_result", name);
    step_check(world, "appearance_editor", "search_result");
}

#[then("its type is Generic and its category is Uncategorized")]
fn result_metadata(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "result_metadata");
}

#[then("the library results report no match")]
fn no_library_results(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "no_library_results");
}

#[given("a document appearance is open in the Appearance Editor")]
fn open_document_appearance(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "open_document_appearance");
}

#[given("it has unapplied appearance edits")]
fn pending_edit(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "pending_edit");
}

#[then("a Save Edits question offers Yes, No and Cancel")]
fn close_question(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "close_question");
}

#[when("I choose Cancel in the question")]
fn keep_editing(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "keep_editing");
}

#[then("the Appearance Editor remains open")]
fn editor_stays_open(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "editor_stays_open");
}

#[then("its pending edits remain visible")]
fn pending_visible(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "pending_visible");
}

#[given("a generic document appearance is open in the Appearance Editor")]
fn open_generic_document_appearance(world: &mut BddWorld) {
    step_op(
        world,
        "appearance_editor",
        "open_generic_document_appearance",
    );
}

#[when("I expand Information")]
fn expand_information(world: &mut BddWorld) {
    step_op(world, "appearance_editor", "expand_information");
}

#[then("I see Name, Description and Keywords fields")]
fn information_fields(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "information_fields");
}

#[then("I see the appearance Type and Source")]
fn information_type_and_source(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "information_type_and_source");
}

#[then("the appearance name is also shown above the property sections")]
fn name_above_sections(world: &mut BddWorld) {
    step_check(world, "appearance_editor", "name_above_sections");
}

// SPDX-License-Identifier: GPL-2.0-only
//! The user changes the display, the layer, and the label of an overlay.

use super::{
    FORESHORTENED, LABEL, PANEL, TANGENT, accept, assert_placed, expect_checked, open_editor,
    set_checked,
};
use crate::{
    steps::{
        drawing::{
            helpers::{click_dialog_button_live, wait_for_widget},
            panel_fields::{choose_option, open_options},
            text_ui::{FORMAT_TEXT, text_area_holds, text_on_sheet},
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const LAYERS: [&str; 2] = ["As Overlay", "As Parts"];
/// The label of an overlay of the primary model state.
const STATE_LABEL: &str = "[Primary]";

fn edges_are_checked(world: &mut BddWorld) {
    for label in [TANGENT, FORESHORTENED] {
        expect_checked(world, label, true);
    }
}

#[given("the user opens the overlay editor from its browser entry")]
#[given("the user opens the overlay editor")]
fn open(world: &mut BddWorld) {
    open_editor(world);
}

#[given("a placed overlay view is open in the Overlay View editor")]
#[given("its Overlay View editor is open")]
#[given("I have started another Overlay command and selected its parent view")]
fn editor_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    assert_placed(world);
}

#[given(
    "a placed overlay with the observed model-state label format is open in the Overlay View editor"
)]
fn editor_has_label(world: &mut BddWorld) {
    editor_is_open(world);
    expect::widget_checked(world, &[LABEL], true);
}

#[when("I enable Tangent Edges and Foreshortened")]
fn enable_edges(world: &mut BddWorld) {
    set_checked(world, TANGENT, true);
    set_checked(world, FORESHORTENED, true);
}

#[when("I open the Layer list")]
fn open_layers(world: &mut BddWorld) {
    open_options(world, "Layer");
}

#[then("the list offers As Overlay and As Parts")]
fn list_has_layers(world: &mut BddWorld) {
    for layer in LAYERS {
        let _ = wait_for_widget(world, layer);
    }
    world.tap_key("Escape").expect("close the list");
}

#[when("I select As Parts and confirm the editor")]
fn choose_parts(world: &mut BddWorld) {
    choose_option(world, "Layer", LAYERS[1]);
    accept(world);
}

#[then("Tangent Edges and Foreshortened are checked")]
#[then("Tangent Edges and Foreshortened remain checked")]
#[given("a placed overlay has Tangent Edges and Foreshortened enabled")]
fn edges_are_on(world: &mut BddWorld) {
    edges_are_checked(world);
}

#[then("the Layer field shows As Parts")]
fn layer_is_parts(world: &mut BddWorld) {
    expect::field_value(world, "Layer", LAYERS[1]);
}

#[given(
    "the user opens the overlay editor, enables Tangent Edges and Foreshortened, confirms, and reopens it"
)]
fn enable_and_reopen(world: &mut BddWorld) {
    open_editor(world);
    enable_edges(world);
    accept(world);
    open_editor(world);
}

#[when("I clear Tangent Edges and choose Cancel")]
fn clear_and_cancel(world: &mut BddWorld) {
    set_checked(world, TANGENT, false);
    cancel(world);
}

#[when("I choose Cancel in the Overlay View form")]
fn cancel(world: &mut BddWorld) {
    click_dialog_button_live(world, "Cancel");
    expect::panel_open(world, &[PANEL], false);
}

#[then("the form closes without adding another overlay browser entry")]
fn no_second_overlay(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], false);
    expect::browser_rows(world, &["VIEW:3"], false);
}

#[given("the user opens the overlay editor, hides its label and confirms")]
#[when("I reopen the overlay editor, disable label visibility and confirm")]
fn hide_label(world: &mut BddWorld) {
    open_editor(world);
    set_checked(world, LABEL, false);
    accept(world);
}

#[given("a placed overlay of the Primary model state has its label hidden")]
#[then("the overlay model state label disappears")]
fn label_is_hidden(world: &mut BddWorld) {
    assert_placed(world);
    expect::text_absent(world, &[STATE_LABEL]);
}

#[when("I open its overlay editor, enable label visibility and confirm")]
fn show_label(world: &mut BddWorld) {
    open_editor(world);
    set_checked(world, LABEL, true);
    accept(world);
}

#[then("the model state label appears beneath the parent view annotation")]
fn label_is_below_annotation(world: &mut BddWorld) {
    let [_, parent, _, height] = text_on_sheet(world, "VIEW:1  SCALE 1:1", "regular");
    let [_, own, ..] = text_on_sheet(world, STATE_LABEL, "regular");
    assert!(own >= parent + height, "{own}: below {parent} + {height}");
}

#[when("I choose Edit View Label")]
fn edit_label(world: &mut BddWorld) {
    click_control(world, "Edit View Label");
}

#[then("the Format Text dialog opens with text formatting and property controls")]
fn format_text_opens(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
    let labels = ["Font", "Size", "Bold", "Italic", "Type", "Property"];
    expect::text_shown(world, &labels);
}

#[then("the label editor contains a model state property token")]
fn editor_has_token(world: &mut BddWorld) {
    text_area_holds(world, "[<MODEL STATE>]");
}

#[then("the Format Text dialog closes and the Overlay View editor remains open")]
fn editor_stays(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], false);
    expect::panel_open(world, &[PANEL], true);
}

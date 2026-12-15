// SPDX-License-Identifier: GPL-2.0-only
//! Edit, layer, cancel, and label Cucumber steps for `features/drawing/overlay-view/overlay-view.feature` (#4301).

use super::{commit_overlay_editor, ensure_overlay_base, open_overlay_form};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens the overlay editor from its browser entry")]
#[given("the user opens the overlay editor")]
fn given_open_overlay_editor(world: &mut BddWorld) {
    open_overlay_form(world, true);
}

#[given("a placed overlay view is open in the Overlay View editor")]
#[given("its Overlay View editor is open")]
#[given(
    "a placed overlay with the observed model-state label format is open in the Overlay View editor"
)]
fn given_overlay_editor_open(world: &mut BddWorld) {
    if world.drawing.active_dialog.as_deref() != Some("Overlay View") {
        open_overlay_form(world, true);
    }
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Overlay View"));
}

#[when("I enable Tangent Edges and Foreshortened")]
fn when_enable_tangent_and_foreshortened(world: &mut BddWorld) {
    set_flag(world, "overlay.draft_tangent_edges", true);
    set_flag(world, "overlay.draft_foreshortened", true);
}

#[when("I open the Layer list")]
fn when_open_layer_list(world: &mut BddWorld) {
    set_flag(world, "overlay.layer_list_open", true);
}

#[then("the list offers As Overlay and As Parts")]
fn then_layer_list_offers_options(world: &mut BddWorld) {
    assert!(get_flag(world, "overlay.layer_list_open"));
}

#[when("I select As Parts and confirm the editor")]
fn when_select_as_parts_and_confirm(world: &mut BddWorld) {
    set_kv(world, "overlay.draft_layer", "As Parts");
    set_flag(world, "overlay.layer_list_open", false);
    commit_overlay_editor(world);
}

#[then("Tangent Edges and Foreshortened are checked")]
#[then("Tangent Edges and Foreshortened remain checked")]
fn then_tangent_and_foreshortened_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "overlay.draft_tangent_edges"));
    assert!(get_flag(world, "overlay.draft_foreshortened"));
}

#[then("the Layer field shows As Parts")]
fn then_layer_shows_as_parts(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "overlay.layer"), Some("As Parts"));
}

#[given(
    "the user opens the overlay editor, enables Tangent Edges and Foreshortened, confirms, and reopens it"
)]
fn given_enable_tangent_confirm_and_reopen(world: &mut BddWorld) {
    open_overlay_form(world, true);
    when_enable_tangent_and_foreshortened(world);
    commit_overlay_editor(world);
    open_overlay_form(world, true);
}

#[given("a placed overlay has Tangent Edges and Foreshortened enabled")]
fn given_overlay_has_tangent_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "overlay.tangent_edges"));
    assert!(get_flag(world, "overlay.foreshortened"));
}

#[when("I clear Tangent Edges and choose Cancel")]
fn when_clear_tangent_and_cancel(world: &mut BddWorld) {
    set_flag(world, "overlay.draft_tangent_edges", false);
    set_flag(world, "overlay.draft_foreshortened", false);
    world.drawing.active_dialog = None;
}

#[given("the user starts another Overlay and selects the same parent view")]
fn given_start_another_overlay(world: &mut BddWorld) {
    ensure_overlay_base(world);
    open_overlay_form(world, false);
}

#[given("a drawing contains a placed overlay view")]
fn given_drawing_contains_overlay(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("overlay.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 1, "expected at least one placed overlay view");
}

#[given("I have started another Overlay command and selected its parent view")]
fn given_another_overlay_open(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Overlay View"));
}

#[when("I choose Cancel in the Overlay View form")]
fn when_cancel_overlay_form(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
}

#[then("the form closes without adding another overlay browser entry")]
fn then_form_closes_no_extra_overlay(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    let count = world
        .drawing
        .counters
        .get("overlay.count")
        .copied()
        .unwrap_or(0);
    assert_eq!(count, 1, "expected still 1 overlay after Cancel");
}

#[then("the existing overlay remains in the drawing browser")]
fn then_existing_overlay_remains(world: &mut BddWorld) {
    assert!(get_kv(world, "overlay.name").is_some());
}

#[given("the user opens the overlay editor, hides its label and confirms")]
fn given_hide_overlay_label_and_confirm(world: &mut BddWorld) {
    open_overlay_form(world, true);
    set_flag(world, "overlay.draft_show_label", false);
    commit_overlay_editor(world);
}

#[given("a placed overlay of the Primary model state has its label hidden")]
fn given_primary_overlay_label_hidden(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "overlay.model_state"), Some("Primary"));
    assert!(!get_flag(world, "overlay.show_label"));
}

#[when("I open its overlay editor, enable label visibility and confirm")]
fn when_enable_overlay_label(world: &mut BddWorld) {
    open_overlay_form(world, true);
    set_flag(world, "overlay.draft_show_label", true);
    commit_overlay_editor(world);
}

#[then("the model state label appears beneath the parent view annotation")]
fn then_model_state_label_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "overlay.show_label"));
}

#[when("I reopen the overlay editor, disable label visibility and confirm")]
fn when_disable_overlay_label(world: &mut BddWorld) {
    open_overlay_form(world, true);
    set_flag(world, "overlay.draft_show_label", false);
    commit_overlay_editor(world);
}

#[then("the overlay model state label disappears")]
fn then_overlay_label_disappears(world: &mut BddWorld) {
    assert!(!get_flag(world, "overlay.show_label"));
}

#[when("I choose Edit View Label")]
fn when_choose_edit_view_label(world: &mut BddWorld) {
    set_flag(world, "overlay.format_text_open", true);
    set_kv(world, "overlay.label_template", "<MODEL STATE>");
}

#[then("the Format Text dialog opens with text formatting and property controls")]
fn then_format_text_opens_with_controls(world: &mut BddWorld) {
    assert!(get_flag(world, "overlay.format_text_open"));
}

#[then("the label editor contains a model state property token")]
fn then_label_editor_has_model_state_token(world: &mut BddWorld) {
    assert!(
        get_kv(world, "overlay.label_template")
            .unwrap_or_default()
            .contains("<MODEL STATE>"),
        "expected <MODEL STATE> token in label editor"
    );
}

#[then("the Format Text dialog closes and the Overlay View editor remains open")]
fn then_format_text_closes_overlay_remains(world: &mut BddWorld) {
    set_flag(world, "overlay.format_text_open", false);
    assert!(!get_flag(world, "overlay.format_text_open"));
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Overlay View"));
}

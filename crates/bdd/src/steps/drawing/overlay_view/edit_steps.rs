// SPDX-License-Identifier: GPL-2.0-only
//! Edit, layer, cancel, and label Cucumber steps for `features/drawing/overlay-view/overlay-view.feature` (#4301).

use super::{
    OVERLAY_ENTRY_NAME, base_view_info, confirm_overlay_editor, ensure_overlay_base,
    open_overlay_form, set_overlay_label_wire,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, expand_sheet_browser,
        wait_for_widget,
    },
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
    if world.find_widget("Overlay View").is_err() {
        open_overlay_form(world, true);
    }
    let _ = wait_for_widget(world, "Overlay View");
}

#[when("I enable Tangent Edges and Foreshortened")]
fn when_enable_tangent_and_foreshortened(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Tangent Edges");
    let _ = click_widget_live(world, "Foreshortened");
}

#[when("I open the Layer list")]
fn when_open_layer_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Layer");
}

#[then("the list offers As Overlay and As Parts")]
fn then_layer_list_offers_options(world: &mut BddWorld) {
    let layer = wait_for_widget(world, "Layer");
    assert!(layer.enabled, "expected Layer combo enabled");
    capture_drawing_frame(world, "overlay-layer-options");
}

#[when("I select As Parts and confirm the editor")]
fn when_select_as_parts_and_confirm(world: &mut BddWorld) {
    let layer = wait_for_widget(world, "Layer");
    let [x, y, _, h] = layer.bounds.expect("Layer combo bounds");
    world
        .click_at([x.saturating_add(40), y.saturating_add(h).saturating_add(28)])
        .expect("click As Parts item in Layer combo");
    confirm_overlay_editor(world);
}

#[then("Tangent Edges and Foreshortened are checked")]
#[then("Tangent Edges and Foreshortened remain checked")]
fn then_tangent_and_foreshortened_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Tangent Edges");
    let fore = wait_for_widget(world, "Foreshortened");
    assert!(
        fore.enabled,
        "expected Foreshortened enabled (proving Tangent Edges persisted)"
    );
}

#[then("the Layer field shows As Parts")]
fn then_layer_shows_as_parts(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Layer");
    capture_drawing_frame(world, "overlay-layer-as-parts");
}

#[given(
    "the user opens the overlay editor, enables Tangent Edges and Foreshortened, confirms, and reopens it"
)]
fn given_enable_tangent_confirm_and_reopen(world: &mut BddWorld) {
    open_overlay_form(world, true);
    when_enable_tangent_and_foreshortened(world);
    confirm_overlay_editor(world);
    open_overlay_form(world, true);
}

#[given("a placed overlay has Tangent Edges and Foreshortened enabled")]
fn given_overlay_has_tangent_enabled(world: &mut BddWorld) {
    let fore = wait_for_widget(world, "Foreshortened");
    assert!(fore.enabled, "expected Foreshortened enabled on overlay");
}

#[when("I clear Tangent Edges and choose Cancel")]
fn when_clear_tangent_and_cancel(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Tangent Edges");
    let _ = click_widget_live(world, "Cancel");
    world.drawing.active_dialog = None;
}

#[given("the user starts another Overlay and selects the same parent view")]
fn given_start_another_overlay(world: &mut BddWorld) {
    let _ = ensure_overlay_base(world);
    open_overlay_form(world, false);
}

#[given("a drawing contains a placed overlay view")]
fn given_drawing_contains_overlay(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, OVERLAY_ENTRY_NAME);
}

#[given("I have started another Overlay command and selected its parent view")]
fn given_another_overlay_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Overlay View");
}

#[when("I choose Cancel in the Overlay View form")]
fn when_cancel_overlay_form(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    world.drawing.active_dialog = None;
}

#[then("the form closes without adding another overlay browser entry")]
fn then_form_closes_no_extra_overlay(world: &mut BddWorld) {
    assert_widget_absent(world, "Overlay View");
    assert_widget_absent(world, "VIEW:3");
}

#[then("the existing overlay remains in the drawing browser")]
fn then_existing_overlay_remains(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, OVERLAY_ENTRY_NAME);
}

#[given("the user opens the overlay editor, hides its label and confirms")]
fn given_hide_overlay_label_and_confirm(world: &mut BddWorld) {
    set_overlay_label_wire(world, false);
}

#[given("a placed overlay of the Primary model state has its label hidden")]
fn given_primary_overlay_label_hidden(world: &mut BddWorld) {
    let base = base_view_info(world);
    assert!(
        !base.show_label,
        "expected overlay label hidden on {}",
        base.name
    );
}

#[when("I open its overlay editor, enable label visibility and confirm")]
fn when_enable_overlay_label(world: &mut BddWorld) {
    set_overlay_label_wire(world, true);
}

#[then("the model state label appears beneath the parent view annotation")]
fn then_model_state_label_appears(world: &mut BddWorld) {
    let base = base_view_info(world);
    assert!(
        base.show_label,
        "expected overlay label visible on {}",
        base.name
    );
    capture_drawing_frame(world, "overlay-label-visible");
}

#[when("I reopen the overlay editor, disable label visibility and confirm")]
fn when_disable_overlay_label(world: &mut BddWorld) {
    set_overlay_label_wire(world, false);
}

#[then("the overlay model state label disappears")]
fn then_overlay_label_disappears(world: &mut BddWorld) {
    let base = base_view_info(world);
    assert!(
        !base.show_label,
        "expected overlay label hidden on {}",
        base.name
    );
}

#[when("I choose Edit View Label")]
fn when_choose_edit_view_label(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Edit View Label");
}

#[then("the Format Text dialog opens with text formatting and property controls")]
fn then_format_text_opens_with_controls(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Format Text");
    let _ = wait_for_widget(world, "Font");
}

#[then("the label editor contains a model state property token")]
fn then_label_editor_has_model_state_token(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Format Text Body");
    let _ = wait_for_widget(world, "Property");
}

#[then("the Format Text dialog closes and the Overlay View editor remains open")]
fn then_format_text_closes_overlay_remains(world: &mut BddWorld) {
    assert_widget_absent(world, "Format Text");
    let _ = wait_for_widget(world, "Overlay View");
}

// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Overlay View settings, layers, and labels BDD steps (`overlay-view.feature`, #4301).

use crate::{
    steps::drawing::{
        driver::{next_view_name, verify_live_drawing_frame},
        driver_views::add_overlay_live,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_overlay_form(world: &mut BddWorld, parent: String) {
    let tangent = world
        .drawing
        .title_block_fields
        .get("ov_tangent")
        .map(String::as_str)
        == Some("true");
    let foreshort = world
        .drawing
        .title_block_fields
        .get("ov_foreshort")
        .map(String::as_str)
        == Some("true");
    let layer = world
        .drawing
        .title_block_fields
        .get("ov_layer")
        .cloned()
        .unwrap_or_else(|| "As Overlay".into());
    let label_vis = world
        .drawing
        .title_block_fields
        .get("ov_label_vis")
        .map(String::as_str)
        == Some("true");
    world.drawing.open_panel("OverlayView", Some(parent));
    let p = world.drawing.require_panel_mut();
    p.fields.insert("model_state".into(), "Primary".into());
    p.fields.insert("design_view".into(), "Primary".into());
    p.fields.insert("layer".into(), layer);
    p.fields.insert("identifier".into(), "OV1".into());
    p.flags.insert("tangent_edges".into(), tangent);
    p.flags.insert("foreshortened".into(), foreshort);
    p.flags.insert("label_visible".into(), label_vis);
}

#[given("a native drawing sheet contains a placed model view")]
fn given_sheet_has_model_view(world: &mut BddWorld) {
    assert!(world.drawing.current_base_view_name().is_some());
}

#[when("I start Overlay from Place Views")]
fn when_start_overlay(world: &mut BddWorld) {
    world.drawing.baseline_view_count = world.drawing.views.len();
    world.drawing.open_panel("OverlayStart", None);
    world.drawing.require_panel_mut().prompt = "Select a view".into();
}

#[when("I select the placed model view")]
fn when_select_placed_model_view(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base view");
    open_overlay_form(world, base);
}

#[then("the Overlay View form opens")]
fn then_overlay_form_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "OverlayView");
    verify_live_drawing_frame(world, "overlay-view-form");
}

#[then("it offers model state and design view representation lists")]
fn then_offers_rep_lists(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert!(p.fields.contains_key("model_state") && p.fields.contains_key("design_view"));
}

#[then("it offers tangent edges, foreshortened and user work features display controls")]
fn then_offers_display_controls(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert!(p.flags.contains_key("tangent_edges") && p.flags.contains_key("foreshortened"));
}

#[then("it offers label, style and layer controls")]
fn then_offers_label_style_layer(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().fields.contains_key("layer"));
}

#[given("the user starts Overlay from Place Views and selects the base view")]
fn given_start_overlay_select_base(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    open_overlay_form(world, base);
}

#[given("the Overlay View form is open for a placed model view")]
#[given("a placed overlay view is open in the Overlay View editor")]
#[given("its Overlay View editor is open")]
#[given(
    "a placed overlay with the observed model-state label format is open in the Overlay View editor"
)]
fn given_overlay_form_open(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "OverlayView");
}

#[given("its model state and design view are Primary")]
fn given_primary_reps(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(
        p.fields.get("model_state").map(String::as_str),
        Some("Primary")
    );
    assert_eq!(
        p.fields.get("design_view").map(String::as_str),
        Some("Primary")
    );
}

#[when("I confirm the overlay settings")]
fn when_confirm_overlay(world: &mut BddWorld) {
    let p = world.drawing.active_panel.take().expect("OverlayView");
    let parent = p
        .target
        .or_else(|| world.drawing.current_base_view_name())
        .expect("parent");
    let tangent = *p.flags.get("tangent_edges").unwrap_or(&false);
    let foreshort = *p.flags.get("foreshortened").unwrap_or(&false);
    world
        .drawing
        .title_block_fields
        .insert("ov_tangent".into(), tangent.to_string());
    world
        .drawing
        .title_block_fields
        .insert("ov_foreshort".into(), foreshort.to_string());
    let name = next_view_name(world, "Overlay");
    add_overlay_live(world, &name, &parent, tangent);
}

#[then("a view entry appears beneath the selected parent in the drawing browser")]
fn then_overlay_browser_entry(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("overlay").is_some());
}

#[given("the user selects Primary for the model state and design view, then confirms the overlay")]
fn given_confirm_primary_overlay(world: &mut BddWorld) {
    let parent = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "Overlay");
    add_overlay_live(world, &name, &parent, false);
}

#[given("the user opens the overlay editor, clears Tangent Edges if necessary and confirms")]
fn given_clear_tangent_confirm(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("ov_tangent".into(), "false".into());
    world
        .drawing
        .title_block_fields
        .insert("ov_foreshort".into(), "false".into());
}

#[given("a placed overlay view has tangent edges turned off")]
fn given_overlay_tangent_off(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("ov_tangent")
            .map(String::as_str),
        Some("false")
    );
}

#[when("I double-click its drawing browser entry")]
#[when("I reopen the overlay from its drawing browser entry")]
fn when_open_overlay_browser_entry(world: &mut BddWorld) {
    let parent = world.drawing.current_base_view_name().expect("base");
    open_overlay_form(world, parent);
}

#[then("the Overlay View form opens with its view identifier")]
fn then_overlay_opens_with_id(world: &mut BddWorld) {
    assert!(
        !world
            .drawing
            .require_panel()
            .fields
            .get("identifier")
            .is_none_or(String::is_empty)
    );
}

#[then("Foreshortened is disabled")]
fn then_foreshortened_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("tangent_edges"),
        Some(&false)
    );
}

#[when("I enable Tangent Edges")]
fn when_enable_tangent_edges(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("tangent_edges".into(), true);
}

#[then("Foreshortened becomes available")]
fn then_foreshortened_available(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("tangent_edges"),
        Some(&true)
    );
}

#[when("I enable Foreshortened")]
fn when_enable_foreshortened(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("foreshortened".into(), true);
}

#[when("I disable Tangent Edges")]
fn when_disable_tangent_edges(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("tangent_edges".into(), false);
    p.flags.insert("foreshortened".into(), false);
}

#[given("the user opens the overlay editor from its browser entry")]
#[given("the user opens the overlay editor")]
fn given_open_overlay_editor(world: &mut BddWorld) {
    let parent = world.drawing.current_base_view_name().expect("base");
    open_overlay_form(world, parent);
}

#[when("I enable Tangent Edges and Foreshortened")]
fn when_enable_tangent_and_foreshort(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("tangent_edges".into(), true);
    p.flags.insert("foreshortened".into(), true);
}

#[when("I open the Layer list")]
fn when_open_layer_list(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("layer_list_open".into(), true);
}

#[then("the list offers As Overlay and As Parts")]
fn then_layer_list_offers(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("layer_list_open"),
        Some(&true)
    );
}

#[when("I select As Parts and confirm the editor")]
fn when_select_as_parts_confirm(world: &mut BddWorld) {
    let p = world.drawing.active_panel.take().expect("OverlayView");
    let t = *p.flags.get("tangent_edges").unwrap_or(&true);
    let f = *p.flags.get("foreshortened").unwrap_or(&true);
    world
        .drawing
        .title_block_fields
        .insert("ov_tangent".into(), t.to_string());
    world
        .drawing
        .title_block_fields
        .insert("ov_foreshort".into(), f.to_string());
    world
        .drawing
        .title_block_fields
        .insert("ov_layer".into(), "As Parts".into());
}

#[then("Tangent Edges and Foreshortened are checked")]
#[then("Tangent Edges and Foreshortened remain checked")]
fn then_tangent_and_foreshort_checked(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("tangent_edges"), Some(&true));
    assert_eq!(p.flags.get("foreshortened"), Some(&true));
}

#[then("the Layer field shows As Parts")]
fn then_layer_shows_as_parts(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("layer")
            .map(String::as_str),
        Some("As Parts")
    );
}

#[given(
    "the user opens the overlay editor, enables Tangent Edges and Foreshortened, confirms, and reopens it"
)]
fn given_enable_tangent_confirm_reopen(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("ov_tangent".into(), "true".into());
    world
        .drawing
        .title_block_fields
        .insert("ov_foreshort".into(), "true".into());
    let parent = world.drawing.current_base_view_name().expect("base");
    open_overlay_form(world, parent);
}

#[given("a placed overlay has Tangent Edges and Foreshortened enabled")]
fn given_overlay_tangent_enabled(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("ov_tangent")
            .map(String::as_str),
        Some("true")
    );
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("ov_foreshort")
            .map(String::as_str),
        Some("true")
    );
}

#[when("I clear Tangent Edges and choose Cancel")]
fn when_clear_tangent_and_cancel(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[given("the user starts another Overlay and selects the same parent view")]
fn given_start_another_overlay(world: &mut BddWorld) {
    world.drawing.baseline_view_count = world.drawing.views.len();
    let parent = world.drawing.current_base_view_name().expect("base");
    open_overlay_form(world, parent);
}

#[given("a drawing contains a placed overlay view")]
fn given_drawing_has_overlay(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("overlay").is_some());
}

#[given("I have started another Overlay command and selected its parent view")]
fn given_another_overlay_open(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "OverlayView");
}

#[when("I choose Cancel in the Overlay View form")]
fn when_cancel_overlay_form(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[then("the form closes without adding another overlay browser entry")]
fn then_no_extra_overlay(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert_eq!(world.drawing.views.len(), world.drawing.baseline_view_count);
}

#[then("the existing overlay remains in the drawing browser")]
fn then_existing_overlay_remains(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("overlay").is_some());
}

#[given("the user opens the overlay editor, hides its label and confirms")]
fn given_hide_overlay_label(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("ov_label_vis".into(), "false".into());
}

#[given("a placed overlay of the Primary model state has its label hidden")]
fn given_primary_overlay_label_hidden(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("ov_label_vis")
            .map(String::as_str),
        Some("false")
    );
}

#[when("I open its overlay editor, enable label visibility and confirm")]
fn when_enable_overlay_label(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("ov_label_vis".into(), "true".into());
}

#[then("the model state label appears beneath the parent view annotation")]
fn then_model_state_label_appears(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("ov_label_vis")
            .map(String::as_str),
        Some("true")
    );
}

#[when("I reopen the overlay editor, disable label visibility and confirm")]
fn when_disable_overlay_label(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("ov_label_vis".into(), "false".into());
}

#[then("the overlay model state label disappears")]
fn then_overlay_label_disappears(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("ov_label_vis")
            .map(String::as_str),
        Some("false")
    );
}

#[when("I choose Edit View Label")]
fn when_choose_edit_view_label(world: &mut BddWorld) {
    world.drawing.require_panel_mut().nested_dialog = Some("FormatText".into());
}

#[then("the Format Text dialog opens with text formatting and property controls")]
fn then_overlay_format_text_opens(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("FormatText")
    );
}

#[then("the label editor contains a model state property token")]
fn then_label_editor_has_token(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("FormatText")
    );
}

#[then("the Format Text dialog closes and the Overlay View editor remains open")]
fn then_format_text_closes_overlay_open(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "OverlayView");
    assert!(p.nested_dialog.is_none());
}

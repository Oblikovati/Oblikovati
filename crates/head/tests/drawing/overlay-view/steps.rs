// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/overlay-view/overlay-view.feature`.
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::DRAWING_VIEW_BASE;
use oblikovati_model::drawing::{DrawingBaseViewDefinition, DrawingOverlayLayer};

pub(in super::super) fn click_dialog_if_open(world: &mut ApplicationWorld, label: &str) -> bool {
    if window_geometry("Overlay View").is_some() {
        click_label_in_window(world, "Overlay View", label);
        world.pump(Vec::new());
        world.pump(Vec::new());
        return true;
    }
    false
}

fn base_view(world: &mut ApplicationWorld) -> DrawingBaseViewDefinition {
    let (_, drawing) = active_drawing(world);
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .rev()
        .find(|v| v.kind == DRAWING_VIEW_BASE)
        .cloned()
        .unwrap_or_else(|| panic!("base view: expected placed on active sheet"))
}

fn view_center_px(world: &mut ApplicationWorld, name: &str) -> [i32; 2] {
    let proj = active_projection(world);
    let [a, b] = proj
        .view_bounds_mm
        .get(name)
        .copied()
        .unwrap_or_else(|| panic!("view {name:?}: expected projected bounds"));
    sheet_mm_to_pixels(world, [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
}

fn first_overlay_name(world: &mut ApplicationWorld) -> String {
    let base = base_view(world);
    base.overlays
        .first()
        .map(|ov| ov.name.clone())
        .unwrap_or_else(|| panic!("base view {:?}: expected at least one overlay", base.name))
}

fn double_click_browser_entry(world: &mut ApplicationWorld, label: &str) {
    let (pos, size) =
        window_geometry("Model").unwrap_or_else(|| panic!("Model browser: expected open"));
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let wanted: String = label.chars().filter(|c| !c.is_whitespace()).collect();
    let frame = diagnostics::rendered_frame();
    let run = frame
        .runs
        .iter()
        .find(|run| {
            let text: String = run.text.chars().filter(|c| !c.is_whitespace()).collect();
            let c = run.center();
            text == wanted && c[0] >= pos[0] && c[0] <= max[0] && c[1] >= pos[1] && c[1] <= max[1]
        })
        .unwrap_or_else(|| {
            panic!(
                "browser entry {label:?}: expected in Model browser; rendered: {:?}",
                world.text()
            )
        });
    let pt = pointer_pixels(run.center());
    double_click_wayland(world, pt);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn confirm_overlay_editor(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Overlay View", "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn set_checkbox(world: &mut ApplicationWorld, label: &str, desired: bool) {
    if world.checked(label) != desired {
        click_label_in_window(world, "Overlay View", label);
        world.pump(Vec::new());
    }
    assert_eq!(
        world.checked(label),
        desired,
        "expected checkbox {label:?} to be {desired}"
    );
}

#[given("a native drawing sheet contains a placed model view")]
fn given_sheet_has_placed_model_view(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let proj = active_projection(world);
    assert!(
        proj.view_bounds_mm.contains_key(&base.name),
        "expected projected bounds for base view {:?}",
        base.name
    );
}

#[when("I start Overlay from Place Views")]
fn when_start_overlay(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Overlay");
    world.pump(Vec::new());
}

#[when("I select the placed model view")]
fn when_select_placed_model_view(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let px = view_center_px(world, &base.name);
    click_wayland(world, px);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Overlay View form opens")]
fn then_overlay_form_opens(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Overlay View").is_some(),
        "expected Overlay View form to open"
    );
    world.expect_text("Representation");
}

#[then("it offers model state and design view representation lists")]
fn then_offers_representation_lists(world: &mut ApplicationWorld) {
    world.expect_text("Model State");
    world.expect_text("Design View");
    world.expect_text("Primary");
}

#[then("it offers tangent edges, foreshortened and user work features display controls")]
fn then_offers_display_controls(world: &mut ApplicationWorld) {
    world.expect_text("Tangent Edges");
    world.expect_text("Foreshortened");
    world.expect_text("User Work Features");
}

#[then("it offers label, style and layer controls")]
fn then_offers_label_style_layer(world: &mut ApplicationWorld) {
    world.expect_text("View Identifier");
    world.expect_text("Toggle Label Visibility");
    world.expect_text("Edit View Label");
    world.expect_text("Style");
    world.expect_text("Layer");
    world.expect_text("As Overlay");
}

#[given("the user starts Overlay from Place Views and selects the base view")]
fn given_start_overlay_and_select_base(world: &mut ApplicationWorld) {
    when_start_overlay(world);
    when_select_placed_model_view(world);
}

#[given("the Overlay View form is open for a placed model view")]
fn given_overlay_form_open(world: &mut ApplicationWorld) {
    then_overlay_form_opens(world);
}

#[given("its model state and design view are Primary")]
fn given_primary_representations(world: &mut ApplicationWorld) {
    world.expect_text("Primary");
}

#[when("I confirm the overlay settings")]
fn when_confirm_overlay(world: &mut ApplicationWorld) {
    confirm_overlay_editor(world);
}

#[then("a view entry appears beneath the selected parent in the drawing browser")]
fn then_overlay_browser_entry_appears(world: &mut ApplicationWorld) {
    let ov_name = first_overlay_name(world);
    let (pos, size) =
        window_geometry("Model").unwrap_or_else(|| panic!("Model browser: expected open"));
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let frame = diagnostics::rendered_frame();
    let found = frame.runs.iter().any(|run| {
        let c = run.center();
        run.text.trim() == ov_name
            && c[0] >= pos[0]
            && c[0] <= max[0]
            && c[1] >= pos[1]
            && c[1] <= max[1]
    });
    assert!(
        found,
        "expected overlay entry {ov_name:?} in Model browser; rendered: {:?}",
        world.text()
    );
}

#[given("the user selects Primary for the model state and design view, then confirms the overlay")]
fn given_confirm_primary_overlay(world: &mut ApplicationWorld) {
    world.expect_text("Primary");
    confirm_overlay_editor(world);
}

#[given("the user opens the overlay editor, clears Tangent Edges if necessary and confirms")]
fn given_clear_tangent_edges_and_confirm(world: &mut ApplicationWorld) {
    let ov_name = first_overlay_name(world);
    double_click_browser_entry(world, &ov_name);
    set_checkbox(world, "Tangent Edges", false);
    confirm_overlay_editor(world);
}

#[given("a placed overlay view has tangent edges turned off")]
fn given_overlay_has_tangent_edges_off(world: &mut ApplicationWorld) {
    let base = base_view(world);
    assert!(!base.overlays[0].tangent_edges);
    assert!(!base.overlays[0].foreshortened);
}

#[when("I double-click its drawing browser entry")]
#[when("I reopen the overlay from its drawing browser entry")]
fn when_double_click_overlay_entry(world: &mut ApplicationWorld) {
    let ov_name = first_overlay_name(world);
    double_click_browser_entry(world, &ov_name);
}

#[then("the Overlay View form opens with its view identifier")]
fn then_overlay_opens_with_identifier(world: &mut ApplicationWorld) {
    then_overlay_form_opens(world);
    let ov_name = first_overlay_name(world);
    world.expect_text(&ov_name);
}

#[then("Foreshortened is disabled")]
fn then_foreshortened_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("Foreshortened"),
        "expected Foreshortened to be disabled"
    );
}

#[when("I enable Tangent Edges")]
fn when_enable_tangent_edges(world: &mut ApplicationWorld) {
    set_checkbox(world, "Tangent Edges", true);
}

#[then("Foreshortened becomes available")]
fn then_foreshortened_available(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("Foreshortened"),
        "expected Foreshortened to become enabled"
    );
}

#[when("I enable Foreshortened")]
fn when_enable_foreshortened(world: &mut ApplicationWorld) {
    set_checkbox(world, "Foreshortened", true);
}

#[when("I disable Tangent Edges")]
fn when_disable_tangent_edges(world: &mut ApplicationWorld) {
    set_checkbox(world, "Tangent Edges", false);
}

#[given("the user opens the overlay editor from its browser entry")]
#[given("the user opens the overlay editor")]
fn given_open_overlay_editor(world: &mut ApplicationWorld) {
    when_double_click_overlay_entry(world);
}

#[given("a placed overlay view is open in the Overlay View editor")]
#[given("its Overlay View editor is open")]
#[given(
    "a placed overlay with the observed model-state label format is open in the Overlay View editor"
)]
fn given_overlay_editor_open(world: &mut ApplicationWorld) {
    then_overlay_form_opens(world);
}

#[when("I enable Tangent Edges and Foreshortened")]
fn when_enable_tangent_and_foreshortened(world: &mut ApplicationWorld) {
    set_checkbox(world, "Tangent Edges", true);
    set_checkbox(world, "Foreshortened", true);
}

#[when("I open the Layer list")]
fn when_open_layer_list(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Overlay View", "As Overlay");
    world.pump(Vec::new());
}

#[then("the list offers As Overlay and As Parts")]
fn then_layer_list_offers_options(world: &mut ApplicationWorld) {
    world.expect_text("As Overlay");
    world.expect_text("As Parts");
}

#[when("I select As Parts and confirm the editor")]
fn when_select_as_parts_and_confirm(world: &mut ApplicationWorld) {
    click_text_wayland(world, "As Parts");
    world.pump(Vec::new());
    confirm_overlay_editor(world);
}

#[then("Tangent Edges and Foreshortened are checked")]
#[then("Tangent Edges and Foreshortened remain checked")]
fn then_tangent_and_foreshortened_checked(world: &mut ApplicationWorld) {
    assert!(
        world.checked("Tangent Edges"),
        "expected Tangent Edges checked"
    );
    assert!(
        world.checked("Foreshortened"),
        "expected Foreshortened checked"
    );
}

#[then("the Layer field shows As Parts")]
fn then_layer_shows_as_parts(world: &mut ApplicationWorld) {
    world.expect_text("As Parts");
    let base = base_view(world);
    assert_eq!(base.overlays[0].layer, DrawingOverlayLayer::AsParts);
}

#[given(
    "the user opens the overlay editor, enables Tangent Edges and Foreshortened, confirms, and reopens it"
)]
fn given_enable_tangent_confirm_and_reopen(world: &mut ApplicationWorld) {
    when_double_click_overlay_entry(world);
    when_enable_tangent_and_foreshortened(world);
    confirm_overlay_editor(world);
    when_double_click_overlay_entry(world);
}

#[given("a placed overlay has Tangent Edges and Foreshortened enabled")]
fn given_overlay_has_tangent_enabled(world: &mut ApplicationWorld) {
    let base = base_view(world);
    assert!(base.overlays[0].tangent_edges);
    assert!(base.overlays[0].foreshortened);
}

#[when("I clear Tangent Edges and choose Cancel")]
fn when_clear_tangent_and_cancel(world: &mut ApplicationWorld) {
    set_checkbox(world, "Tangent Edges", false);
    click_label_in_window(world, "Overlay View", "Cancel");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the user starts another Overlay and selects the same parent view")]
fn given_start_another_overlay(world: &mut ApplicationWorld) {
    when_start_overlay(world);
    when_select_placed_model_view(world);
}

#[given("a drawing contains a placed overlay view")]
fn given_drawing_contains_overlay(world: &mut ApplicationWorld) {
    let base = base_view(world);
    assert_eq!(base.overlays.len(), 1);
}

#[given("I have started another Overlay command and selected its parent view")]
fn given_another_overlay_open(world: &mut ApplicationWorld) {
    then_overlay_form_opens(world);
}

#[when("I choose Cancel in the Overlay View form")]
fn when_cancel_overlay_form(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Overlay View", "Cancel");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the form closes without adding another overlay browser entry")]
fn then_form_closes_no_extra_overlay(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Overlay View").is_none(),
        "expected Overlay View form to close"
    );
    let base = base_view(world);
    assert_eq!(
        base.overlays.len(),
        1,
        "expected still 1 overlay after cancel, found {}",
        base.overlays.len()
    );
}

#[then("the existing overlay remains in the drawing browser")]
fn then_existing_overlay_remains(world: &mut ApplicationWorld) {
    then_overlay_browser_entry_appears(world);
}

#[given("the user opens the overlay editor, hides its label and confirms")]
fn given_hide_overlay_label_and_confirm(world: &mut ApplicationWorld) {
    when_double_click_overlay_entry(world);
    set_checkbox(world, "Toggle Label Visibility", false);
    confirm_overlay_editor(world);
}

#[given("a placed overlay of the Primary model state has its label hidden")]
fn given_primary_overlay_label_hidden(world: &mut ApplicationWorld) {
    let base = base_view(world);
    assert_eq!(base.overlays[0].model_state, "Primary");
    assert!(!base.overlays[0].show_label);
    world.expect_no_text("[Primary]");
}

#[when("I open its overlay editor, enable label visibility and confirm")]
fn when_enable_overlay_label(world: &mut ApplicationWorld) {
    when_double_click_overlay_entry(world);
    set_checkbox(world, "Toggle Label Visibility", true);
    confirm_overlay_editor(world);
}

#[then("the model state label appears beneath the parent view annotation")]
fn then_model_state_label_appears(world: &mut ApplicationWorld) {
    world.expect_text("[Primary]");
    let base = base_view(world);
    assert!(base.overlays[0].show_label);
    let ov_run = world.run("[Primary]").clone();
    let parent_label = base.label();
    if !parent_label.is_empty() {
        let parent_run = world.run(&parent_label);
        assert!(
            ov_run.center()[1] > parent_run.center()[1],
            "expected [Primary] beneath parent view annotation"
        );
    }
}

#[when("I reopen the overlay editor, disable label visibility and confirm")]
fn when_disable_overlay_label(world: &mut ApplicationWorld) {
    when_double_click_overlay_entry(world);
    set_checkbox(world, "Toggle Label Visibility", false);
    confirm_overlay_editor(world);
}

#[then("the overlay model state label disappears")]
fn then_overlay_label_disappears(world: &mut ApplicationWorld) {
    world.expect_no_text("[Primary]");
    let base = base_view(world);
    assert!(!base.overlays[0].show_label);
}

#[when("I choose Edit View Label")]
fn when_choose_edit_view_label(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Overlay View", "Edit View Label");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Format Text dialog opens with text formatting and property controls")]
fn then_format_text_opens_with_controls(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Format Text").is_some(),
        "expected Format Text dialog to open"
    );
    world.expect_text("Text Formatting");
    world.expect_text("Font");
    world.expect_text("Type");
    world.expect_text("Source");
    world.expect_text("Property");
    world.expect_text("Precision");
}

#[then("the label editor contains a model state property token")]
fn then_label_editor_has_model_state_token(world: &mut ApplicationWorld) {
    world.expect_text("<MODEL STATE>");
}

#[then("the Format Text dialog closes and the Overlay View editor remains open")]
fn then_format_text_closes_overlay_remains(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        window_geometry("Format Text").is_none(),
        "expected Format Text dialog to close after Escape"
    );
    assert!(
        window_geometry("Overlay View").is_some(),
        "expected Overlay View editor to remain open"
    );
}

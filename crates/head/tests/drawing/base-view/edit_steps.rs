// SPDX-License-Identifier: GPL-2.0-only
//! Edit, scale, reorientation, label, format-text, and context-menu BDD steps for `base-view.feature`.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_api::types::{
    BASE_VIEW_FRONT, BASE_VIEW_TOP, DRAWING_VIEW_BASE, DRAWING_VIEW_PROJECTED, SHADED_VIEW_STYLE,
};

#[given(
    "the user places a Front base view and an aligned projected view below it, then confirms both"
)]
fn place_base_and_projected_and_confirm(world: &mut ApplicationWorld) {
    place_projected_below(world);
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

#[given("a base view with a projected child is placed on a sheet")]
#[given("a front base view has a projected child")]
fn verify_base_with_projected_child(world: &mut ApplicationWorld) {
    assert_eq!(count_views(world), (1, 1));
    let (_, drawing) = active_drawing(world);
    let base = &drawing.sheets()[drawing.active_sheet()].views[0];
    assert_eq!(base.orientation, BASE_VIEW_FRONT);
}

#[when("I double-click the base view")]
fn double_click_base_view(world: &mut ApplicationWorld) {
    let center = base_view_center_pixels(world);
    double_click_wayland(world, center);
    world.pump(Vec::new());
}

#[then("the Drawing View form reopens with its source, identifier and scale")]
fn verify_form_reopened_with_details(world: &mut ApplicationWorld) {
    super::verify_form_shows_source(world);
    super::verify_form_identifier_and_scale(world);
}

#[then("the source file control is disabled")]
fn verify_source_file_disabled(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Browse...");
    assert!(
        window_geometry("Open Model").is_none(),
        "expected Browse... / source file control to be disabled when editing"
    );
}

#[when("I select the shaded view style and confirm")]
fn select_shaded_style_and_confirm(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Shaded");
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

#[then("the base and projected views are displayed shaded")]
fn verify_views_shaded(world: &mut ApplicationWorld) {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    for view in &sheet.views {
        assert_eq!(view.resolved_style(&sheet.views), SHADED_VIEW_STYLE);
    }
    let proj = active_projection(world);
    assert!(
        !proj.shaded_triangles.is_empty(),
        "expected shaded triangles on the drawing sheet"
    );
}

#[given(
    "the user sets scale to 1:100, places a Front base view and an aligned projected view below it, and confirms both"
)]
fn set_scale_1_100_place_both_and_confirm(world: &mut ApplicationWorld) {
    select_combo_item(world, "Drawing View", "1:1", "1:100");
    place_projected_below(world);
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

#[given(
    "the user starts Base View, selects that model, sets scale to 1:100, and places a Front base view and an aligned projected view"
)]
fn start_select_1_100_place_both(world: &mut ApplicationWorld) {
    start_base_view_and_browse(world);
    set_scale_1_100_place_both_and_confirm(world);
}

#[given("a base view at scale 1 to 100 has a projected child")]
fn verify_base_at_1_100(world: &mut ApplicationWorld) {
    assert_eq!(count_views(world), (1, 1));
    let (_, drawing) = active_drawing(world);
    let base = &drawing.sheets()[drawing.active_sheet()].views[0];
    assert!((base.scale - 0.01).abs() < 1e-6);
}

#[when("I edit the base view and select scale 1 to 4")]
fn edit_base_view_select_1_4(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    let before = bounds_span_mm(*proj.view_bounds_mm.get("VIEW:1").expect("VIEW:1 bounds"));
    world.observed_counts.push((before * 1000.) as usize);
    double_click_base_view(world);
    select_combo_item(world, "Drawing View", "1:100", "1:4");
}

#[then("the base view preview becomes larger")]
fn verify_preview_larger(world: &mut ApplicationWorld) {
    let before = world.observed_counts.last().copied().unwrap_or(0) as f64 / 1000.;
    let proj = active_projection(world);
    let preview = bounds_span_mm(proj.preview_bounds_mm.expect("preview bounds"));
    assert!(
        preview > before * 2.,
        "expected 1:4 preview span ({preview}) to be much larger than 1:100 span ({before})"
    );
}

#[then("the template title-block scale displays 1 to 4")]
fn verify_title_block_1_4(world: &mut ApplicationWorld) {
    world.expect_text("Scale 1:4");
}

#[then("the base view returns to its previous size")]
fn verify_base_returns_to_previous_size(world: &mut ApplicationWorld) {
    let before = world.observed_counts.pop().unwrap_or(0) as f64 / 1000.;
    let proj = active_projection(world);
    let after = bounds_span_mm(*proj.view_bounds_mm.get("VIEW:1").expect("VIEW:1 bounds"));
    assert!(
        (after - before).abs() < 0.5,
        "expected restored span ({after}) to match original ({before})"
    );
}

#[then("the title-block scale returns to 1 to 100")]
fn verify_title_block_1_100(world: &mut ApplicationWorld) {
    world.expect_text("Scale 1:100");
}

#[then("the projected child remains attached to the base view")]
fn verify_projected_remains_attached(world: &mut ApplicationWorld) {
    super::verify_browser_nested_projected_view(world);
}

#[when("I edit the base view and select Top on the orientation control")]
fn edit_base_view_select_top(world: &mut ApplicationWorld) {
    double_click_base_view(world);
    select_combo_item(world, "Drawing View", "Front", "Top");
}

#[then("the base view preview changes to the top projection")]
fn verify_preview_top_projection(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    assert!(proj.preview_bounds_mm.is_some());
    assert!(proj.lines.iter().any(|l| l.preview));
}

#[when("I confirm the edit")]
fn confirm_edit(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

#[then("a warning identifies the projected child as a dependent view to update")]
fn verify_dependent_warning(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Dependent Views").is_some(),
        "expected Dependent Views warning modal"
    );
    world.expect_text("VIEW:2");
}

#[when("I acknowledge the warning")]
fn acknowledge_dependent_warning(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Dependent Views", "OK");
    world.pump(Vec::new());
}

#[then("the base view and its projected child are updated")]
fn verify_reoriented_base_and_child(world: &mut ApplicationWorld) {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let base = sheet
        .views
        .iter()
        .find(|v| v.kind == DRAWING_VIEW_BASE)
        .expect("base view");
    let child = sheet
        .views
        .iter()
        .find(|v| v.kind == DRAWING_VIEW_PROJECTED)
        .expect("projected view");
    assert_eq!(base.orientation, BASE_VIEW_TOP);
    assert_ne!(child.orientation, BASE_VIEW_TOP);
}

#[given("the user places a Front base view on the sheet and confirms it")]
fn place_front_base_and_confirm(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

#[given("the user leaves the base-view label hidden")]
#[given("a base view has no visible label")]
fn verify_base_label_hidden(world: &mut ApplicationWorld) {
    let (_, drawing) = active_drawing(world);
    let base = &drawing.sheets()[drawing.active_sheet()].views[0];
    assert!(!base.show_label());
    world.expect_no_text("VIEW:1  SCALE 1:1");
}

#[when("I edit the base view and enable its label using the visibility control")]
fn edit_base_enable_label(world: &mut ApplicationWorld) {
    double_click_base_view(world);
    click_label_in_window(world, "Drawing View", "Toggle Label Visibility");
}

#[then("the label below the base view shows its identifier and scale")]
fn verify_visible_base_label(world: &mut ApplicationWorld) {
    world.expect_text("VIEW:1  SCALE 1:1");
}

#[given("the user edits the base view, enables its label and confirms the change")]
fn edit_enable_label_and_confirm(world: &mut ApplicationWorld) {
    edit_base_enable_label(world);
    confirm_edit(world);
}

#[given("a base view has a visible label")]
fn verify_has_visible_label(world: &mut ApplicationWorld) {
    verify_visible_base_label(world);
}

#[when("I edit the base view and open its label formatting control")]
fn edit_base_open_format_text(world: &mut ApplicationWorld) {
    double_click_base_view(world);
    click_label_in_window(world, "Drawing View", "Edit View Label");
    world.pump(Vec::new());
}

#[then("the Format Text dialog shows view identifier and scale placeholders")]
fn verify_format_text_placeholders(world: &mut ApplicationWorld) {
    assert!(window_geometry("Format Text").is_some());
    world.expect_text("<VIEW>");
    world.expect_text("<SCALE>");
}

#[then("it offers text formatting and property controls")]
fn verify_format_text_controls(world: &mut ApplicationWorld) {
    world.expect_text("Font");
    world.expect_text("Size");
    world.expect_text("Bold");
    world.expect_text("Property");
}

#[when("I cancel the Format Text dialog")]
fn cancel_format_text(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Format Text", "Cancel");
    world.pump(Vec::new());
}

#[then("I return to the Drawing View form")]
fn verify_returned_to_drawing_view(_world: &mut ApplicationWorld) {
    assert!(window_geometry("Format Text").is_none());
    assert!(window_geometry("Drawing View").is_some());
}

#[given("a base view is placed on a drawing sheet")]
fn verify_single_base_placed(world: &mut ApplicationWorld) {
    assert_eq!(count_views(world).0, 1);
}

#[when("I secondary-click the base view")]
fn secondary_click_base_view(world: &mut ApplicationWorld) {
    let center = base_view_center_pixels(world);
    right_click_wayland(world, center);
    world.pump(Vec::new());
}

#[then("its browser entry is selected")]
fn verify_browser_entry_selected(world: &mut ApplicationWorld) {
    world.expect_text("VIEW:1");
}

#[then("a marking menu offers projected, section, detail, auxiliary and edit view commands")]
fn verify_marking_menu_commands(world: &mut ApplicationWorld) {
    world.expect_text("Projected View");
    world.expect_text("Section View");
    world.expect_text("Detail View");
    world.expect_text("Auxiliary View");
    world.expect_text("Edit View");
}

#[then("a context menu offers alignment, rotation and view label commands")]
fn verify_context_menu_commands(world: &mut ApplicationWorld) {
    world.expect_text("Alignment");
    world.expect_text("Rotate");
    world.expect_text("Show View Label");
}

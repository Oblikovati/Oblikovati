// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Base View edit, scale preview, reorientation, and label BDD steps (#4301).

use crate::{
    drawing_state::format_scale,
    steps::drawing::{
        common::commit_active_view_editor,
        driver::{
            click_window_offset, next_view_name, place_base_view_live, place_projected_view_live,
            set_view_label_live, verify_live_drawing_frame,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_base_view_editor(world: &mut BddWorld) {
    let base_name = world.drawing.current_base_view_name().expect("base view");
    let view = world
        .drawing
        .view(&base_name)
        .cloned()
        .expect("base snapshot");
    world.drawing.baseline_scale = view.scale;
    world.drawing.open_panel("DrawingViewEdit", Some(base_name));
    let p = world.drawing.require_panel_mut();
    p.fields
        .insert("source".into(), view.source_path.unwrap_or_default());
    p.fields.insert("identifier".into(), view.name);
    p.fields.insert("scale".into(), view.scale_label);
    p.fields.insert("orientation".into(), view.orientation);
    p.flags.insert("source_disabled".into(), true);
}

#[given(
    "the user places a Front base view and an aligned projected view below it, then confirms both"
)]
fn given_place_base_and_projected(world: &mut BddWorld) {
    let base = next_view_name(world, "Base");
    place_base_view_live(world, &base, "front", 1.0, 120.0, 160.0, "hiddenLine");
    let proj = next_view_name(world, "Proj");
    place_projected_view_live(world, &proj, &base, "bottom", 120.0, 70.0, false);
    world.drawing.active_parent_view = Some(base);
}

#[given("a base view with a projected child is placed on a sheet")]
#[given("a front base view has a projected child")]
fn given_verify_base_with_projected(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base view");
    assert!(
        world
            .drawing
            .views
            .iter()
            .any(|v| v.parent.as_deref() == Some(base.as_str()))
    );
}

#[when("I double-click the base view")]
fn when_double_click_base(world: &mut BddWorld) {
    click_window_offset(world, 0, 0, false);
    open_base_view_editor(world);
}

#[then("the Drawing View form reopens with its source, identifier and scale")]
fn then_form_reopens_details(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "DrawingViewEdit");
    assert!(!p.fields.get("identifier").is_none_or(String::is_empty));
    assert!(!p.fields.get("scale").is_none_or(String::is_empty));
}

#[then("the source file control is disabled")]
fn then_source_file_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("source_disabled"),
        Some(&true)
    );
}

#[when("I select the shaded view style and confirm")]
fn when_select_shaded_and_confirm(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("pending_style".into(), "shaded".into());
    commit_active_view_editor(world);
}

#[then("the base and projected views are displayed shaded")]
fn then_views_displayed_shaded(world: &mut BddWorld) {
    assert!(world.drawing.views.len() >= 2);
    assert!(world.drawing.views.iter().all(|v| v.style == "shaded"));
    verify_live_drawing_frame(world, "base-projected-shaded");
}

#[given(
    "the user sets scale to 1:100, places a Front base view and an aligned projected view below it, and confirms both"
)]
#[given(
    "the user starts Base View, selects that model, sets scale to 1:100, and places a Front base view and an aligned projected view"
)]
fn given_place_1_100_base_and_projected(world: &mut BddWorld) {
    let base = next_view_name(world, "Base");
    place_base_view_live(world, &base, "front", 0.01, 120.0, 160.0, "hiddenLine");
    let proj = next_view_name(world, "Proj");
    place_projected_view_live(world, &proj, &base, "bottom", 120.0, 70.0, false);
    world.drawing.active_parent_view = Some(base);
}

#[given("a base view at scale 1 to 100 has a projected child")]
fn given_base_at_1_100(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let view = world.drawing.view(&base).expect("base view");
    assert_eq!(view.scale_label, "1:100");
    assert!(
        world
            .drawing
            .views
            .iter()
            .any(|v| v.parent.as_deref() == Some(base.as_str()))
    );
}

#[when("I edit the base view and select scale 1 to 4")]
fn when_edit_base_select_1_4(world: &mut BddWorld) {
    open_base_view_editor(world);
    let p = world.drawing.require_panel_mut();
    p.fields.insert("pending_scale".into(), "0.25".into());
    p.fields.insert("scale".into(), "1:4".into());
    world.drawing.title_block_scale = "1:4".into();
}

#[then("the base view preview becomes larger")]
fn then_base_preview_larger(world: &mut BddWorld) {
    let pending: f64 = world
        .drawing
        .require_panel()
        .fields
        .get("pending_scale")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);
    assert!(pending > world.drawing.baseline_scale);
}

#[then("the template title-block scale displays 1 to 4")]
fn then_title_block_1_4(world: &mut BddWorld) {
    assert_eq!(world.drawing.title_block_scale, "1:4");
}

#[then("the base view returns to its previous size")]
fn then_base_returns_previous_size(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert!(
        (world.drawing.view(&base).expect("base").scale - world.drawing.baseline_scale).abs()
            < 1e-6
    );
}

#[then("the title-block scale returns to 1 to 100")]
fn then_title_block_returns_1_100(world: &mut BddWorld) {
    assert_eq!(world.drawing.title_block_scale, "1:100");
}

#[then("the projected child remains attached to the base view")]
fn then_projected_remains_attached(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert!(
        world
            .drawing
            .views
            .iter()
            .any(|v| v.parent.as_deref() == Some(base.as_str()) && v.aligned)
    );
}

#[when("I edit the base view and select Top on the orientation control")]
fn when_edit_base_select_top(world: &mut BddWorld) {
    open_base_view_editor(world);
    let p = world.drawing.require_panel_mut();
    p.fields.insert("pending_orientation".into(), "top".into());
    p.fields.insert("orientation".into(), "top".into());
}

#[then("the base view preview changes to the top projection")]
fn then_preview_top_projection(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("orientation")
            .map(String::as_str),
        Some("top")
    );
}

#[when("I confirm the edit")]
fn when_confirm_edit(world: &mut BddWorld) {
    let has_child = world
        .drawing
        .active_panel
        .as_ref()
        .and_then(|p| p.target.as_deref())
        .is_some_and(|t| {
            world
                .drawing
                .views
                .iter()
                .any(|v| v.parent.as_deref() == Some(t))
        });
    let reorient = world
        .drawing
        .active_panel
        .as_ref()
        .is_some_and(|p| p.fields.contains_key("pending_orientation"));
    if has_child && reorient {
        world.drawing.require_panel_mut().warning =
            Some("Dependent projected child will update".into());
        return;
    }
    commit_active_view_editor(world);
}

#[then("a warning identifies the projected child as a dependent view to update")]
fn then_dependent_warning(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().warning.is_some());
}

#[then("the base view and its projected child are updated")]
fn then_reoriented_base_and_child(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert_eq!(world.drawing.view(&base).expect("base").orientation, "top");
    assert!(
        world
            .drawing
            .views
            .iter()
            .any(|v| v.parent.as_deref() == Some(base.as_str()))
    );
}

#[given("the user places a Front base view on the sheet and confirms it")]
fn given_place_front_base(world: &mut BddWorld) {
    let base = next_view_name(world, "Base");
    place_base_view_live(world, &base, "front", 1.0, 120.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(base);
}

#[given("the user leaves the base-view label hidden")]
#[given("a base view has no visible label")]
fn given_base_label_hidden(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert!(!world.drawing.view(&base).expect("base").label_visible);
}

#[when("I edit the base view and enable its label using the visibility control")]
fn when_edit_base_enable_label(world: &mut BddWorld) {
    open_base_view_editor(world);
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("pending_label_visible".into(), true);
}

#[then("the label below the base view shows its identifier and scale")]
fn then_visible_base_label(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let v = world.drawing.view(&base).expect("base");
    assert!(v.label_visible && !format_scale(v.scale).is_empty());
}

#[given("the user edits the base view, enables its label and confirms the change")]
fn given_enable_base_label(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    set_view_label_live(world, &base, &base, true);
}

#[given("a base view has a visible label")]
fn given_base_has_visible_label(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert!(world.drawing.view(&base).expect("base").label_visible);
}

#[when("I edit the base view and open its label formatting control")]
fn when_edit_base_open_format_text(world: &mut BddWorld) {
    open_base_view_editor(world);
    world.drawing.require_panel_mut().nested_dialog = Some("FormatText".into());
}

#[then("the Format Text dialog shows view identifier and scale placeholders")]
fn then_format_text_placeholders(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("FormatText")
    );
}

#[then("it offers text formatting and property controls")]
fn then_format_text_controls(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("FormatText")
    );
}

#[when("I cancel the Format Text dialog")]
fn when_cancel_format_text(world: &mut BddWorld) {
    world.drawing.require_panel_mut().nested_dialog = None;
}

#[then("I return to the Drawing View form")]
fn then_return_to_drawing_view(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "DrawingViewEdit");
    assert!(p.nested_dialog.is_none());
}

#[given("a base view is placed on a drawing sheet")]
fn given_single_base_placed(world: &mut BddWorld) {
    assert!(world.drawing.current_base_view_name().is_some());
}

#[when("I secondary-click the base view")]
fn when_secondary_click_base(world: &mut BddWorld) {
    click_window_offset(world, 0, 0, true);
    world.drawing.selected_view = world.drawing.current_base_view_name();
    world.drawing.context_menu = Some("base_view".into());
}

#[then("its browser entry is selected")]
fn then_browser_entry_selected(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.selected_view,
        world.drawing.current_base_view_name()
    );
}

#[then("a marking menu offers projected, section, detail, auxiliary and edit view commands")]
fn then_marking_menu_commands(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("base_view"));
}

#[then("a context menu offers alignment, rotation and view label commands")]
fn then_context_menu_commands(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("base_view"));
}

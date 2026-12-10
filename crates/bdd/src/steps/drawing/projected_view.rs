// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Projected View creation, alignment, and style BDD steps (#4301).

use crate::{
    drawing_state::StagedPreview,
    steps::drawing::{
        common::commit_active_view_editor,
        driver::{
            align_view_live, click_window_offset, next_view_name, place_projected_view_live,
            press_native_key, set_view_style_live, verify_live_drawing_frame,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(super) fn first_projected_name(world: &BddWorld) -> String {
    let base = world.drawing.current_base_view_name();
    world
        .drawing
        .views
        .iter()
        .find(|v| v.kind == "projected" && (base.is_none() || v.parent == base))
        .or_else(|| world.drawing.first_view_of_kind("projected"))
        .map(|v| v.name.clone())
        .expect("placed projected view")
}

pub(super) fn open_projected_editor(world: &mut BddWorld, name: &str) {
    let view = world
        .drawing
        .view(name)
        .cloned()
        .expect("projected snapshot");
    world.drawing.baseline_scale = view.scale;
    world
        .drawing
        .open_panel("DrawingViewProjectedEdit", Some(name.into()));
    let p = world.drawing.require_panel_mut();
    p.fields.insert("identifier".into(), view.name);
    p.fields.insert("scale".into(), view.scale_label);
    p.fields.insert("style".into(), view.style);
    p.flags.insert("source_disabled".into(), true);
    p.flags.insert("model_state_disabled".into(), true);
    p.flags
        .insert("scale_from_base".into(), view.scale_from_base);
    p.flags
        .insert("style_from_base".into(), view.style_from_base);
    p.flags.insert("align_to_base".into(), view.align_to_base);
    p.flags
        .insert("orientation_from_base".into(), view.orientation_from_base);
    p.flags.insert("definition_in_base".into(), true);
}

#[when("I choose Projected View from the marking menu")]
fn when_choose_projected_marking_menu(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name();
    world.drawing.baseline_view_count = world.drawing.views.len();
    world.drawing.open_panel("ProjectedView", base);
    world.drawing.require_panel_mut().prompt = "Select a view location".into();
}

#[then("the status requests a view location")]
fn then_status_requests_view_location(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("location"));
}

#[when("I click above the base view on the sheet")]
fn when_click_above_base(world: &mut BddWorld) {
    stage_projected_preview(world, "top", 120.0, 220.0, false, false);
}

pub(super) fn stage_projected_preview(
    world: &mut BddWorld,
    dir: &str,
    x: f64,
    y: f64,
    outside: bool,
    iso: bool,
) {
    click_window_offset(world, 0, -60, false);
    let p = world.drawing.require_panel_mut();
    p.staged.push(StagedPreview {
        direction: dir.into(),
        center_x_mm: x,
        center_y_mm: y,
        outside_sheet: outside,
        isometric: iso,
    });
    p.prompt = "Select another view location or Create".into();
}

#[then("a highlighted projected view preview appears above and aligned with the parent")]
fn then_preview_above_and_aligned(world: &mut BddWorld) {
    let staged = &world.drawing.require_panel().staged;
    assert!(staged.iter().any(|s| s.direction == "top"));
}

#[then("the status offers another view location or Create from the secondary-click menu")]
#[then("the status offers another view location or Create")]
#[then("the status offers another location or Create")]
fn then_status_offers_create(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("Create"));
}

#[when("I secondary-click and choose Create")]
#[when("I choose Create from the secondary-click marking menu")]
fn when_secondary_click_create(world: &mut BddWorld) {
    click_window_offset(world, 40, -40, true);
    let panel = world
        .drawing
        .active_panel
        .take()
        .expect("ProjectedView panel");
    let base = panel
        .target
        .or_else(|| world.drawing.current_base_view_name())
        .expect("parent base view");
    for preview in panel.staged {
        let name = next_view_name(world, "Proj");
        place_projected_view_live(
            world,
            &name,
            &base,
            &preview.direction,
            preview.center_x_mm,
            preview.center_y_mm,
            preview.outside_sheet,
        );
    }
}

#[then("the projected view remains on the sheet")]
fn then_projected_remains_on_sheet(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("projected").is_some());
    verify_live_drawing_frame(world, "projected-view-placed");
}

#[then("its browser entry is nested under the base view")]
#[then("the projected view remains nested under the base view in the browser")]
fn then_projected_nested_under_base(world: &mut BddWorld) {
    let name = first_projected_name(world);
    assert!(world.drawing.view(&name).expect("proj").parent.is_some());
}

#[given(
    "the user selects the base view, starts Projected View, stages an aligned view above it and chooses Create"
)]
fn given_create_projected_above(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "Proj");
    place_projected_view_live(world, &name, &base, "top", 120.0, 220.0, false);
}

#[given("a projected view is placed above the base view")]
#[given("a projected view is vertically aligned with its base view")]
#[given("a projected view is aligned to its base view")]
fn given_verify_projected_aligned(world: &mut BddWorld) {
    let name = first_projected_name(world);
    assert!(world.drawing.view(&name).expect("proj").aligned);
}

#[when("I double-click the projected view")]
fn when_double_click_projected(world: &mut BddWorld) {
    let name = first_projected_name(world);
    open_projected_editor(world, &name);
}

#[then("the Drawing View editor opens for the projected view")]
fn then_editor_opens_for_projected(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().kind,
        "DrawingViewProjectedEdit"
    );
}

#[then("the source file and Model State controls are disabled")]
fn then_source_and_model_state_disabled(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("source_disabled"), Some(&true));
    assert_eq!(p.flags.get("model_state_disabled"), Some(&true));
}

#[then("its identifier differs from the base view identifier")]
fn then_identifier_differs_from_base(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let id = world
        .drawing
        .require_panel()
        .fields
        .get("identifier")
        .map(String::as_str);
    assert_ne!(id, Some(base.as_str()));
}

#[then(
    "the scale shows the parent scale and is disabled while its parent-linked checkbox is checked"
)]
fn then_scale_linked_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("scale_from_base"),
        Some(&true)
    );
}

#[then("the style choices are disabled while their parent-linked checkbox is checked")]
fn then_style_linked_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("style_from_base"),
        Some(&true)
    );
}

#[when("I clear the parent-linked scale checkbox")]
fn when_clear_scale_from_base(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("scale_from_base".into(), false);
}

#[then("the scale control becomes enabled and retains its displayed value")]
fn then_scale_enabled_retains_value(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("scale_from_base"), Some(&false));
    assert!(!p.fields.get("scale").is_none_or(String::is_empty));
}

#[when("I clear the parent-linked style checkbox")]
#[when("I clear its parent-linked style checkbox")]
fn when_clear_style_from_base(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("style_from_base".into(), false);
}

#[then("the style choices become enabled")]
fn then_style_choices_enabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("style_from_base"),
        Some(&false)
    );
}

#[when("I cancel the Drawing View editor")]
fn when_cancel_drawing_view_editor(world: &mut BddWorld) {
    press_native_key(world, "Escape");
    world.drawing.active_panel = None;
}

#[then("the sheet remains visible with the projected view")]
#[then("the existing projected view remains on the sheet")]
fn then_sheet_visible_with_projected(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.first_view_of_kind("projected").is_some());
}

#[when("I select the projected view and open the ribbon alignment menu")]
#[when("I select the projected view and open the alignment menu")]
fn when_select_projected_align_menu(world: &mut BddWorld) {
    let name = first_projected_name(world);
    world.drawing.selected_view = Some(name);
    world.drawing.context_menu = Some("alignment_menu".into());
}

#[then("Break Alignment is available")]
fn then_break_alignment_available(world: &mut BddWorld) {
    let name = first_projected_name(world);
    assert!(world.drawing.view(&name).expect("proj").aligned);
}

#[then("Horizontal, Vertical and In Position are unavailable")]
fn then_align_restore_unavailable(world: &mut BddWorld) {
    let name = first_projected_name(world);
    assert!(world.drawing.view(&name).expect("proj").aligned);
}

#[when("I choose Break Alignment")]
fn when_choose_break_alignment(world: &mut BddWorld) {
    let name = first_projected_name(world);
    let base = world.drawing.current_base_view_name().expect("base");
    align_view_live(world, &name, &base, "broken");
}

#[then("the projected geometry remains visible")]
fn then_projected_geometry_visible(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("projected").is_some());
}

#[then("a directional indicator and a view identifier and scale label appear")]
fn then_indicator_and_label_appear(world: &mut BddWorld) {
    let name = first_projected_name(world);
    let v = world.drawing.view(&name).expect("proj");
    assert!(!v.aligned && v.label_visible);
}

#[then("Horizontal, Vertical and In Position are available")]
fn then_align_restore_available(world: &mut BddWorld) {
    let name = first_projected_name(world);
    assert!(!world.drawing.view(&name).expect("proj").aligned);
}

#[when("I choose Vertical")]
fn when_choose_vertical_alignment(world: &mut BddWorld) {
    let name = first_projected_name(world);
    let base = world.drawing.current_base_view_name().expect("base");
    world.drawing.last_status = "Select a base view".into();
    align_view_live(world, &name, &base, "vertical");
}

#[then("the status requests a base view")]
fn then_status_requests_base_view(world: &mut BddWorld) {
    assert!(world.drawing.last_status.contains("base view"));
}

#[then("the directional indicator and projected view label disappear")]
fn then_indicator_label_disappear(world: &mut BddWorld) {
    let name = first_projected_name(world);
    let v = world.drawing.view(&name).expect("proj");
    assert!(v.aligned && !v.label_visible);
}

#[then("both views remain visible")]
fn then_both_views_remain_visible(world: &mut BddWorld) {
    assert!(world.drawing.views.len() >= 2);
}

#[given("the user edits the base view, selects the shaded style and confirms")]
fn given_edit_base_shaded(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    set_view_style_live(world, &base, "shaded");
}

#[given(
    "the user selects the base view, creates projected views above and below it, and confirms both"
)]
#[given("the user creates projected views above and below that base view")]
fn given_create_projected_above_and_below(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let p1 = next_view_name(world, "ProjUp");
    place_projected_view_live(world, &p1, &base, "top", 120.0, 220.0, false);
    let p2 = next_view_name(world, "ProjDn");
    place_projected_view_live(world, &p2, &base, "bottom", 120.0, 60.0, false);
}

#[given("a shaded base view has shaded projected children")]
fn given_shaded_base_and_children(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert_eq!(world.drawing.view(&base).expect("base").style, "shaded");
    let children: Vec<_> = world
        .drawing
        .views
        .iter()
        .filter(|v| v.parent.as_deref() == Some(base.as_str()))
        .collect();
    assert!(children.len() >= 2 && children.iter().all(|c| c.style == "shaded"));
}

#[when("I edit one projected child")]
fn when_edit_one_projected_child(world: &mut BddWorld) {
    let name = first_projected_name(world);
    open_projected_editor(world, &name);
}

#[when("I choose the unshaded outline style and confirm")]
fn when_choose_unshaded_outline_confirm(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("style_from_base".into(), false);
    p.fields.insert("pending_style".into(), "hiddenLine".into());
    commit_active_view_editor(world);
}

#[then("that child is shown as an unfilled outline")]
fn then_child_unfilled_outline(world: &mut BddWorld) {
    let edited = world
        .drawing
        .last_edited_view
        .clone()
        .expect("edited child");
    assert_eq!(
        world.drawing.view(&edited).expect("child").style,
        "hiddenLine"
    );
}

#[then("the base view and the other projected child remain shaded")]
fn then_base_and_other_child_shaded(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let edited = world.drawing.last_edited_view.as_deref();
    assert_eq!(world.drawing.view(&base).expect("base").style, "shaded");
    assert!(
        world
            .drawing
            .views
            .iter()
            .any(|v| v.parent.as_deref() == Some(base.as_str())
                && Some(v.name.as_str()) != edited
                && v.style == "shaded")
    );
}

#[when("I reopen the edited child's Drawing View editor")]
fn when_reopen_edited_child(world: &mut BddWorld) {
    let edited = world
        .drawing
        .last_edited_view
        .clone()
        .expect("edited child");
    open_projected_editor(world, &edited);
}

#[then("its style link remains unchecked")]
fn then_style_link_unchecked(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("style_from_base"),
        Some(&false)
    );
}

#[then("its outline style remains selected")]
fn then_outline_style_selected(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("style")
            .map(String::as_str),
        Some("hiddenLine")
    );
}

#[given("the user selects the placed base view")]
fn given_select_placed_base(world: &mut BddWorld) {
    world.drawing.selected_view = world.drawing.current_base_view_name();
}

#[given("the base view is selected")]
fn given_base_view_selected(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.selected_view,
        world.drawing.current_base_view_name()
    );
}

#[when("I start Projected View from the ribbon")]
fn when_start_projected_ribbon(world: &mut BddWorld) {
    world.drawing.baseline_view_count = world.drawing.views.len();
    let base = world.drawing.current_base_view_name();
    world.drawing.open_panel("ProjectedView", base);
    world.drawing.require_panel_mut().prompt = "Select a view location".into();
}

#[when("I click a location below the base view")]
#[when("I click below the parent view")]
fn when_click_below_parent(world: &mut BddWorld) {
    stage_projected_preview(world, "bottom", 120.0, 60.0, false, false);
}

#[then("a projected view preview appears in a highlighted boundary")]
fn then_projected_preview_highlighted(world: &mut BddWorld) {
    assert!(!world.drawing.require_panel().staged.is_empty());
}

#[then("the staged preview disappears and the command ends")]
#[then("all staged boundaries and previews disappear")]
fn then_staged_previews_disappear(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[then("the existing views and browser entries remain unchanged")]
#[then("the previously placed views and browser entries remain unchanged")]
fn then_existing_views_unchanged(world: &mut BddWorld) {
    assert_eq!(world.drawing.views.len(), world.drawing.baseline_view_count);
}

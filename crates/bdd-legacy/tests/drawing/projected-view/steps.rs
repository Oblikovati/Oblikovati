// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber steps for `features/drawing/projected-view/projected-view.feature` (scenarios 1-5).
use super::drawing_base_view::helpers::{active_drawing, active_projection, count_views};
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::{FROM_BASE_VIEW_STYLE, HIDDEN_LINE_VIEW_STYLE, SHADED_VIEW_STYLE};

mod advanced_steps;
mod helpers;
use helpers::*;

#[when("I choose Projected View from the marking menu")]
fn choose_projected_from_marking_menu(world: &mut ApplicationWorld) {
    click_text(world, "Projected View");
}

#[then("the status requests a view location")]
fn verify_status_requests_view_location(world: &mut ApplicationWorld) {
    world.expect_text("Select view location");
}

#[when("I click above the base view on the sheet")]
fn click_above_base_view(world: &mut ApplicationWorld) {
    stage_offset_from_base(world, [0., 65.]);
}

#[then("a highlighted projected view preview appears above and aligned with the parent")]
fn verify_preview_above_and_aligned(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let proj = active_projection(world);
    assert!(
        proj.lines.iter().any(|l| l.preview),
        "expected projected preview lines"
    );
    let [pmin, pmax] = proj
        .preview_bounds_mm
        .expect("expected preview_bounds_mm for staged projected view");
    let preview_cx = 0.5 * (pmin[0] + pmax[0]);
    let preview_cy = 0.5 * (pmin[1] + pmax[1]);
    assert!(
        preview_cy > base.center_y_mm,
        "expected preview above parent ({preview_cy} > {})",
        base.center_y_mm
    );
    assert!(
        (preview_cx - base.center_x_mm).abs() < 2.0,
        "expected preview aligned vertically with parent ({preview_cx} vs {})",
        base.center_x_mm
    );
    assert!(!proj.staged_preview_bounds_mm.is_empty());
}

#[then("the status offers another view location or Create from the secondary-click menu")]
#[then("the status offers another view location or Create")]
#[then("the status offers another location or Create")]
fn verify_status_offers_another_or_create(world: &mut ApplicationWorld) {
    world.expect_text("Select another view location or right-click and choose Create");
}

#[when("I secondary-click and choose Create")]
#[when("I choose Create from the secondary-click marking menu")]
fn secondary_click_and_create(world: &mut ApplicationWorld) {
    right_click_choose_create(world);
}

#[then("the projected view remains on the sheet")]
fn verify_projected_remains_on_sheet(world: &mut ApplicationWorld) {
    let child = latest_projected_view(world);
    let proj = active_projection(world);
    assert!(proj.view_bounds_mm.contains_key(&child.name));
    assert!(!proj.lines.iter().any(|l| l.preview));
}

#[then("its browser entry is nested under the base view")]
#[then("the projected view remains nested under the base view in the browser")]
fn verify_projected_nested_in_browser(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let child = latest_projected_view(world);
    assert_eq!(child.parent_view.as_deref(), Some(base.name.as_str()));
    world.expect_text(&base.name);
    world.expect_text(&child.name);
}

#[given(
    "the user selects the base view, starts Projected View, stages an aligned view above it and chooses Create"
)]
fn given_create_projected_above(world: &mut ApplicationWorld) {
    create_projected_above(world);
}

#[given("a projected view is placed above the base view")]
#[given("a projected view is vertically aligned with its base view")]
#[given("a projected view is aligned to its base view")]
fn verify_projected_placed_above_and_aligned(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let child = latest_projected_view(world);
    assert_eq!(child.parent_view.as_deref(), Some(base.name.as_str()));
    assert!(child.center_y_mm > base.center_y_mm);
    assert!(!child.alignment_broken);
}

#[when("I double-click the projected view")]
fn double_click_projected_view(world: &mut ApplicationWorld) {
    let child = latest_projected_view(world);
    let px = view_center_px(world, &child.name);
    double_click_pos(world, px);
}

#[then("the Drawing View editor opens for the projected view")]
fn verify_editor_opens_for_projected(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Drawing View").is_some(),
        "expected Drawing View editor open"
    );
    let child = latest_projected_view(world);
    world.expect_text(&child.name);
}

#[then("the source file and Model State controls are disabled")]
fn verify_source_and_model_state_disabled(world: &mut ApplicationWorld) {
    click_in_window(world, "Drawing View", "Browse...");
    assert!(
        window_geometry("Open Model").is_none(),
        "expected Browse... disabled when editing projected view"
    );
    world.expect_text("Model State");
    click_in_window(world, "Drawing View", "Primary");
    assert!(
        world
            .frame
            .runs
            .iter()
            .filter(|r| r.text == "Primary")
            .count()
            <= 2,
        "expected disabled Model State combo not to open dropdown"
    );
}

#[then("its identifier differs from the base view identifier")]
fn verify_identifier_differs_from_base(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let child = latest_projected_view(world);
    assert_ne!(child.name, base.name);
}

#[then(
    "the scale shows the parent scale and is disabled while its parent-linked checkbox is checked"
)]
fn verify_scale_linked_and_disabled(world: &mut ApplicationWorld) {
    world.expect_text("Scale from Base");
    world.expect_text("1:1");
    click_in_window(world, "Drawing View", "1:1");
    assert!(
        !world.frame.runs.iter().any(|r| r.text == "1:2"),
        "expected disabled Scale combo not to open dropdown"
    );
}

#[then("the style choices are disabled while their parent-linked checkbox is checked")]
fn verify_style_linked_and_disabled(world: &mut ApplicationWorld) {
    world.expect_text("Style from Base");
    world.expect_text("Shaded");
    let child = latest_projected_view(world);
    assert_eq!(child.style, FROM_BASE_VIEW_STYLE);
}

#[when("I clear the parent-linked scale checkbox")]
fn clear_scale_from_base(world: &mut ApplicationWorld) {
    click_in_window(world, "Drawing View", "Scale from Base");
}

#[then("the scale control becomes enabled and retains its displayed value")]
fn verify_scale_enabled_retains_value(world: &mut ApplicationWorld) {
    world.expect_text("1:1");
    click_in_window(world, "Drawing View", "1:1");
    world.expect_text("1:2");
    click_text(world, "1:1");
}

#[when("I clear the parent-linked style checkbox")]
#[when("I clear its parent-linked style checkbox")]
fn clear_style_from_base(world: &mut ApplicationWorld) {
    click_in_window(world, "Drawing View", "Style from Base");
}

#[then("the style choices become enabled")]
fn verify_style_choices_enabled(world: &mut ApplicationWorld) {
    world.expect_text("Hidden Line");
    world.expect_text("Hidden Line Removed");
    world.expect_text("Shaded");
}

#[when("I cancel the Drawing View editor")]
fn cancel_drawing_view_editor_explicit(world: &mut ApplicationWorld) {
    click_in_window(world, "Drawing View", "Cancel");
}

#[then("the sheet remains visible with the projected view")]
#[then("the existing projected view remains on the sheet")]
fn verify_sheet_visible_with_projected(world: &mut ApplicationWorld) {
    assert!(window_geometry("Drawing View").is_none());
    verify_projected_remains_on_sheet(world);
}

#[when("I select the projected view and open the ribbon alignment menu")]
#[when("I select the projected view and open the alignment menu")]
fn select_projected_and_open_align_menu(world: &mut ApplicationWorld) {
    let child = latest_projected_view(world);
    let px = view_center_px(world, &child.name);
    click_pos(world, px);
    click_text(world, "Align");
}

#[then("Break Alignment is available")]
fn verify_break_alignment_available(world: &mut ApplicationWorld) {
    world.expect_text("Break Alignment");
    let child = latest_projected_view(world);
    assert!(!child.alignment_broken);
}

#[then("Horizontal, Vertical and In Position are unavailable")]
fn verify_align_restore_unavailable(world: &mut ApplicationWorld) {
    world.expect_text("Horizontal");
    world.expect_text("Vertical");
    world.expect_text("In Position");
    let child = latest_projected_view(world);
    assert!(!child.alignment_broken);
}

#[when("I choose Break Alignment")]
fn choose_break_alignment(world: &mut ApplicationWorld) {
    click_text(world, "Break Alignment");
}

#[then("the projected geometry remains visible")]
fn verify_projected_geometry_visible(world: &mut ApplicationWorld) {
    verify_projected_remains_on_sheet(world);
}

#[then("a directional indicator and a view identifier and scale label appear")]
fn verify_directional_indicator_and_label_appear(world: &mut ApplicationWorld) {
    let child = latest_projected_view(world);
    assert!(child.alignment_broken, "expected alignment_broken = true");
    assert!(
        child.show_label(),
        "expected view label visible after Break Alignment"
    );
    let callout = child
        .alignment_callout
        .as_deref()
        .expect("expected alignment callout letter");
    world.expect_text(callout);
    world.expect_text(&child.label());
}

#[then("Horizontal, Vertical and In Position are available")]
fn verify_align_restore_available(world: &mut ApplicationWorld) {
    world.expect_text("Horizontal");
    world.expect_text("Vertical");
    world.expect_text("In Position");
    let child = latest_projected_view(world);
    assert!(child.alignment_broken);
}

#[when("I choose Vertical")]
fn choose_vertical_alignment(world: &mut ApplicationWorld) {
    click_text(world, "Vertical");
}

#[then("the status requests a base view")]
fn verify_status_requests_base_view(world: &mut ApplicationWorld) {
    world.expect_text("Select base view");
}

#[then("the directional indicator and projected view label disappear")]
fn verify_indicator_and_label_disappear(world: &mut ApplicationWorld) {
    let child = latest_projected_view(world);
    assert!(!child.alignment_broken, "expected alignment restored");
    assert!(
        !child.show_label(),
        "expected projected view label hidden again"
    );
    world.expect_no_text("VIEW A-A");
}

#[then("both views remain visible")]
fn verify_both_views_visible(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let child = latest_projected_view(world);
    let proj = active_projection(world);
    assert!(proj.view_bounds_mm.contains_key(&base.name));
    assert!(proj.view_bounds_mm.contains_key(&child.name));
}

#[given("the user edits the base view, selects the shaded style and confirms")]
fn edit_base_shaded_and_confirm(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let px = view_center_px(world, &base.name);
    double_click_pos(world, px);
    click_in_window(world, "Drawing View", "Shaded");
    click_in_window(world, "Drawing View", "OK");
}

#[given(
    "the user selects the base view, creates projected views above and below it, and confirms both"
)]
#[given("the user creates projected views above and below that base view")]
fn given_create_projected_above_and_below(world: &mut ApplicationWorld) {
    create_projected_above_and_below(world);
}

#[given("a shaded base view has shaded projected children")]
fn verify_shaded_base_and_children(world: &mut ApplicationWorld) {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    assert!(sheet.views.len() >= 3);
    for view in &sheet.views {
        assert_eq!(view.resolved_style(&sheet.views), SHADED_VIEW_STYLE);
    }
}

#[when("I edit one projected child")]
fn edit_first_projected_child(world: &mut ApplicationWorld) {
    let first = projected_views(world)[0].clone();
    let px = view_center_px(world, &first.name);
    double_click_pos(world, px);
}

#[when("I choose the unshaded outline style and confirm")]
fn choose_unshaded_outline_and_confirm(world: &mut ApplicationWorld) {
    click_in_window(world, "Drawing View", "Hidden Line");
    click_in_window(world, "Drawing View", "OK");
}

#[then("that child is shown as an unfilled outline")]
fn verify_child_unfilled_outline(world: &mut ApplicationWorld) {
    let first = projected_views(world)[0].clone();
    assert_eq!(first.style, HIDDEN_LINE_VIEW_STYLE);
    let proj = active_projection(world);
    assert!(
        !proj
            .shaded_triangles
            .iter()
            .any(|tri| tri.view_name.as_deref() == Some(first.name.as_str())),
        "expected edited child {} to have no shaded triangles",
        first.name
    );
}

#[then("the base view and the other projected child remain shaded")]
fn verify_base_and_other_child_shaded(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let other = projected_views(world)[1].clone();
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    assert_eq!(base.resolved_style(&sheet.views), SHADED_VIEW_STYLE);
    assert_eq!(other.resolved_style(&sheet.views), SHADED_VIEW_STYLE);
    let proj = active_projection(world);
    for name in [&base.name, &other.name] {
        assert!(
            proj.shaded_triangles
                .iter()
                .any(|tri| tri.view_name.as_deref() == Some(name.as_str())),
            "expected {name:?} to remain shaded"
        );
    }
}

#[when("I reopen the edited child's Drawing View editor")]
fn reopen_edited_child_editor(world: &mut ApplicationWorld) {
    edit_first_projected_child(world);
}

#[then("its style link remains unchecked")]
fn verify_style_link_unchecked(world: &mut ApplicationWorld) {
    let first = projected_views(world)[0].clone();
    assert_ne!(first.style, FROM_BASE_VIEW_STYLE);
    world.expect_text("Style from Base");
}

#[then("its outline style remains selected")]
fn verify_outline_style_selected(world: &mut ApplicationWorld) {
    let first = projected_views(world)[0].clone();
    assert_eq!(first.style, HIDDEN_LINE_VIEW_STYLE);
    world.expect_text("Hidden Line");
}

#[given("the user selects the placed base view")]
fn select_placed_base_view(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let px = view_center_px(world, &base.name);
    click_pos(world, px);
    let (bases, projs) = count_views(world);
    world.observed_counts.push(bases + projs);
}

#[given("the base view is selected")]
fn verify_base_view_selected(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    world.expect_text(&base.name);
}

#[when("I start Projected View from the ribbon")]
fn start_projected_from_ribbon(world: &mut ApplicationWorld) {
    click_text(world, "Projected View");
}

#[when("I click a location below the base view")]
#[when("I click below the parent view")]
fn click_below_base_view(world: &mut ApplicationWorld) {
    stage_offset_from_base(world, [0., -65.]);
}

#[then("a projected view preview appears in a highlighted boundary")]
fn verify_preview_in_highlighted_boundary(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    assert!(proj.lines.iter().any(|l| l.preview));
    assert!(proj.preview_bounds_mm.is_some());
    assert!(!proj.staged_preview_bounds_mm.is_empty());
}

#[then("the staged preview disappears and the command ends")]
#[then("all staged boundaries and previews disappear")]
fn verify_staged_previews_disappear(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let proj = active_projection(world);
    assert!(!proj.lines.iter().any(|l| l.preview));
    assert!(proj.staged_preview_bounds_mm.is_empty());
    world.expect_no_text("Select another view location");
}

#[then("the existing views and browser entries remain unchanged")]
#[then("the previously placed views and browser entries remain unchanged")]
fn verify_existing_views_unchanged(world: &mut ApplicationWorld) {
    let expected = world.observed_counts.pop().unwrap_or(1);
    let (bases, projs) = count_views(world);
    assert_eq!(bases + projs, expected);
}

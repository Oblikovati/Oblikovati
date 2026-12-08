// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber steps for `features/drawing/projected-view/projected-view.feature` (scenarios 6-11).
use super::super::drawing_base_view::helpers::{active_drawing, active_projection};
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_api::types::BASE_VIEW_ISO;

#[given("a projected view has its scale linked to the base view")]
fn verify_projected_scale_linked(world: &mut ApplicationWorld) {
    let child = latest_projected_view(world);
    assert!(child.scale_from_base());
    let span = view_span_mm(world, &child.name);
    world.observed_counts.push((span * 1000.) as usize);
}

#[when("I edit the projected view and clear its parent-linked scale checkbox")]
fn edit_projected_and_clear_scale_link(world: &mut ApplicationWorld) {
    let child = projected_views(world)[0].clone();
    let px = view_center_px(world, &child.name);
    double_click_pos(world, px);
    click_in_window(world, "Drawing View", "Scale from Base");
}

#[when("I select a different scale")]
fn select_different_scale(world: &mut ApplicationWorld) {
    select_combo(world, "Drawing View", "1:1", "1:2");
}

#[then("the existing projected view remains at its previous displayed size")]
fn verify_projected_size_unchanged(world: &mut ApplicationWorld) {
    let before = world.observed_counts.pop().unwrap_or(0) as f64 / 1000.;
    let child = latest_projected_view(world);
    let after = view_span_mm(world, &child.name);
    assert!(
        (after - before).abs() < 0.5,
        "expected canceled scale edit size ({after}) to match original ({before})"
    );
}

#[when("I edit the projected view and open Display Options")]
#[when("I reopen Display Options for the projected view")]
fn edit_projected_open_display_options(world: &mut ApplicationWorld) {
    let child = latest_projected_view(world);
    let px = view_center_px(world, &child.name);
    double_click_pos(world, px);
    click_in_window(world, "Drawing View", "Display Options");
}

#[then("Align to Base and Orientation from Base are checked")]
#[then("Align to Base and Orientation from Base are checked again")]
fn verify_align_and_orientation_checked(world: &mut ApplicationWorld) {
    world.expect_text("Align to Base");
    world.expect_text("Orientation from Base");
    let child = latest_projected_view(world);
    assert!(!child.alignment_broken);
}

#[then("Definition in Base View and View Justification are disabled")]
fn verify_definition_and_justification_disabled(world: &mut ApplicationWorld) {
    world.expect_text("Definition in Base View");
    world.expect_text("View Justification");
    click_in_window(world, "Drawing View", "Centered");
    assert!(
        !world.frame.runs.iter().any(|r| r.text == "Fixed"),
        "expected disabled View Justification combo not to open"
    );
}

#[when("I clear Align to Base")]
fn clear_align_to_base(world: &mut ApplicationWorld) {
    click_in_window(world, "Drawing View", "Align to Base");
}

#[then("Definition in Base View becomes enabled and checked")]
fn verify_definition_enabled_and_checked(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("Definition in Base View"),
        "expected Definition in Base View to be enabled"
    );
    assert!(
        world.checked("Definition in Base View"),
        "expected Definition in Base View to be checked"
    );
}

#[then("View Justification becomes enabled")]
fn verify_view_justification_enabled(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("View Justification"),
        "expected View Justification to be enabled"
    );
}

#[then("View Justification offers Centered and Fixed")]
fn verify_view_justification_offers_centered_and_fixed(world: &mut ApplicationWorld) {
    click_in_window(world, "Drawing View", "Centered");
    world.expect_text("Centered");
    world.expect_text("Fixed");
    click_text(world, "Centered");
}

#[when("I clear Orientation from Base")]
fn clear_orientation_from_base(world: &mut ApplicationWorld) {
    click_in_window(world, "Drawing View", "Orientation from Base");
}

#[when("I click to the right of the parent view")]
fn click_right_of_parent(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    let count = proj.lines.iter().filter(|l| l.preview).count();
    world.observed_counts.push(count);
    stage_offset_from_base(world, [95., 0.]);
}

#[when("I click diagonally below and to the right of the parent view")]
fn click_diagonal_below_right(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    let ortho_lines = proj.lines.iter().filter(|l| l.preview).count();
    world.observed_counts.push(ortho_lines);
    stage_offset_from_base(world, [85., -75.]);
}

#[then("a highlighted boundary remains at each staged location")]
fn verify_three_staged_boundaries(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    assert_eq!(
        proj.staged_preview_bounds_mm.len(),
        3,
        "expected 3 staged preview boundaries, got {} (error={:?}, lines={}, preview_bounds={:?})",
        proj.staged_preview_bounds_mm.len(),
        proj.error,
        proj.lines.len(),
        proj.preview_bounds_mm
    );
}

#[then("the most recent location displays the projected geometry preview")]
fn verify_most_recent_displays_preview(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    assert!(proj.lines.iter().any(|l| l.preview));
    let last = *proj
        .staged_preview_bounds_mm
        .last()
        .expect("last staged boundary");
    assert_eq!(proj.preview_bounds_mm, Some(last));
}

#[then("the diagonal preview has a different orientation from the orthographic previews")]
fn verify_diagonal_differs_from_ortho(world: &mut ApplicationWorld) {
    let ortho_lines = world.observed_counts.pop().unwrap_or(0);
    let _ = world.observed_counts.pop();
    let proj = active_projection(world);
    let diag_lines = proj.lines.iter().filter(|l| l.preview).count();
    assert_ne!(
        diag_lines, ortho_lines,
        "expected diagonal isometric preview ({diag_lines} lines) to differ from orthographic ({ortho_lines} lines)"
    );
    let _ = BASE_VIEW_ISO;
}

#[when("I stage one projection below the base view inside the sheet")]
fn stage_below_inside_sheet(world: &mut ApplicationWorld) {
    stage_offset_from_base(world, [0., -65.]);
}

#[when("I stage another projection to the right outside the sheet")]
fn stage_right_outside_sheet(world: &mut ApplicationWorld) {
    let [_, top, right, bottom] = world.viewport_bounds();
    let outside_px = [(right as i32) - 10, ((top + bottom) / 2) as i32];
    click_pos(world, outside_px);
}

#[then("both projected views are placed")]
fn verify_both_projected_placed(world: &mut ApplicationWorld) {
    assert_eq!(projected_views(world).len(), 2);
}

#[then("two new projected view entries appear under the base view in the browser")]
fn verify_two_projected_in_browser(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let views = projected_views(world);
    assert_eq!(views.len(), 2);
    for view in &views {
        assert_eq!(view.parent_view.as_deref(), Some(base.name.as_str()));
        world.expect_text(&view.name);
    }
}

#[then("the outside view remains visible outside the sheet boundary in the workspace")]
fn verify_outside_view_visible(world: &mut ApplicationWorld) {
    let (_, drawing) = active_drawing(world);
    let dims = drawing.sheets()[drawing.active_sheet()]
        .dimensions_mm()
        .expect("sheet dims");
    let views = projected_views(world);
    let outside = views
        .iter()
        .find(|v| {
            v.center_x_mm > dims[0]
                || v.center_x_mm < 0.
                || v.center_y_mm < 0.
                || v.center_y_mm > dims[1]
        })
        .expect("expected one projected view placed outside sheet bounds");
    let proj = active_projection(world);
    assert!(proj.view_bounds_mm.contains_key(&outside.name));
}

#[then("the command ends")]
fn verify_projected_command_ends(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    assert!(proj.staged_preview_bounds_mm.is_empty());
    world.expect_no_text("Select another view location");
}

#[given("a projected view inherits scale 1 to 100 from its base view")]
fn verify_projected_inherits_1_100(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let views = projected_views(world);
    assert_eq!(views.len(), 2);
    assert!(views[0].scale_from_base());
    assert!((views[0].scale - 0.01).abs() < 1e-6);
    let child0_span = view_span_mm(world, &views[0].name);
    let child1_span = view_span_mm(world, &views[1].name);
    let base_span = view_span_mm(world, &base.name);
    world.observed_counts.push((base_span * 1000.) as usize);
    world.observed_counts.push((child1_span * 1000.) as usize);
    world.observed_counts.push((child0_span * 1000.) as usize);
}

#[when("I select scale 1 to 4 and confirm")]
fn select_scale_1_4_and_confirm(world: &mut ApplicationWorld) {
    select_combo(world, "Drawing View", "1:100", "1:4");
    click_in_window(world, "Drawing View", "OK");
}

#[when(
    "I edit a projected view, clear its parent-linked scale checkbox, select scale 1 to 4 and confirm"
)]
fn edit_projected_scale_1_4_all_in_one(world: &mut ApplicationWorld) {
    verify_projected_inherits_1_100(world);
    edit_projected_and_clear_scale_link(world);
    select_scale_1_4_and_confirm(world);
}

#[then("that projected view becomes larger")]
fn verify_projected_became_larger(world: &mut ApplicationWorld) {
    let before = *world.observed_counts.last().expect("recorded child0 span") as f64 / 1000.;
    let child0 = projected_views(world)[0].clone();
    let after = view_span_mm(world, &child0.name);
    assert!(
        after > before * 5.0,
        "expected 1:4 projected view ({after}) to be much larger than 1:100 ({before})"
    );
}

#[then("the base view and other projected views retain their displayed size")]
#[then("the base view and the other projected view retain their displayed size")]
fn verify_base_and_other_projected_retain_size(world: &mut ApplicationWorld) {
    let n = world.observed_counts.len();
    let child1_before = world.observed_counts[n - 2] as f64 / 1000.;
    let base_before = world.observed_counts[n - 3] as f64 / 1000.;
    let base = active_base_view(world);
    let child1 = projected_views(world)[1].clone();
    assert!((view_span_mm(world, &base.name) - base_before).abs() < 0.5);
    assert!((view_span_mm(world, &child1.name) - child1_before).abs() < 0.5);
}

#[then("the sheet title-block scale remains 1 to 100")]
fn verify_sheet_title_block_1_100(world: &mut ApplicationWorld) {
    world.expect_text("Scale 1:100");
}

#[when("I reopen the projected view editor from its browser entry")]
fn reopen_projected_from_browser(world: &mut ApplicationWorld) {
    let child0 = projected_views(world)[0].clone();
    double_click_browser_view(world, &child0.name);
}

#[then("the scale is 1 to 4 and its parent link is unchecked")]
fn verify_scale_1_4_and_unlinked(world: &mut ApplicationWorld) {
    assert!(window_geometry("Drawing View").is_some());
    let child0 = projected_views(world)[0].clone();
    assert!(!child0.scale_from_base());
    assert!((child0.scale - 0.25).abs() < 1e-6);
    world.expect_text("1:4");
}

#[when("I check the parent-linked scale checkbox")]
fn check_scale_from_base(world: &mut ApplicationWorld) {
    click_in_window(world, "Drawing View", "Scale from Base");
}

#[then("the scale displays 1 to 100 and its control is disabled")]
fn verify_scale_restored_1_100_disabled(world: &mut ApplicationWorld) {
    world.expect_text("1:100");
    click_in_window(world, "Drawing View", "1:100");
    assert!(
        !world.frame.runs.iter().any(|r| r.text == "1:50"),
        "expected disabled Scale combo not to open dropdown"
    );
}

#[then("the projected view returns to its previous size")]
fn verify_projected_returns_to_previous_size(world: &mut ApplicationWorld) {
    let before = world.observed_counts.pop().unwrap_or(0) as f64 / 1000.;
    let child0 = projected_views(world)[0].clone();
    let after = view_span_mm(world, &child0.name);
    assert!(
        (after - before).abs() < 0.5,
        "expected restored projected view span ({after}) to match original ({before})"
    );
}

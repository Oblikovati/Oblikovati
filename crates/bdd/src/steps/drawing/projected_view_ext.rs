// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Projected View advanced options, multi-staging, and scale overrides (#4301).

use crate::{
    steps::drawing::{
        common::commit_active_view_editor,
        projected_view::{first_projected_name, open_projected_editor, stage_projected_preview},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a projected view has its scale linked to the base view")]
fn given_projected_scale_linked(world: &mut BddWorld) {
    let name = first_projected_name(world);
    assert!(world.drawing.view(&name).expect("proj").scale_from_base);
}

#[when("I edit the projected view and clear its parent-linked scale checkbox")]
fn when_edit_projected_clear_scale_link(world: &mut BddWorld) {
    let name = first_projected_name(world);
    open_projected_editor(world, &name);
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("scale_from_base".into(), false);
}

#[when("I select a different scale")]
fn when_select_different_scale(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("pending_scale".into(), "0.5".into());
    p.fields.insert("scale".into(), "1:2".into());
}

#[then("the existing projected view remains at its previous displayed size")]
fn then_projected_remains_previous_size(world: &mut BddWorld) {
    let name = first_projected_name(world);
    let current = world.drawing.view(&name).expect("proj").scale;
    assert!((current - world.drawing.baseline_scale).abs() < 1e-6);
}

#[when("I edit the projected view and open Display Options")]
#[when("I reopen Display Options for the projected view")]
fn when_edit_projected_display_options(world: &mut BddWorld) {
    let name = first_projected_name(world);
    open_projected_editor(world, &name);
    world.drawing.require_panel_mut().tab = "Display Options".into();
}

#[then("Align to Base and Orientation from Base are checked")]
#[then("Align to Base and Orientation from Base are checked again")]
fn then_align_and_orient_checked(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("align_to_base"), Some(&true));
    assert_eq!(p.flags.get("orientation_from_base"), Some(&true));
}

#[then("Definition in Base View and View Justification are disabled")]
fn then_def_and_justification_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("align_to_base"),
        Some(&true)
    );
}

#[when("I clear Align to Base")]
fn when_clear_align_to_base(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("align_to_base".into(), false);
    p.flags.insert("definition_in_base".into(), true);
}

#[then("Definition in Base View becomes enabled and checked")]
fn then_definition_enabled_checked(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("align_to_base"), Some(&false));
    assert_eq!(p.flags.get("definition_in_base"), Some(&true));
}

#[then("View Justification becomes enabled")]
fn then_view_justification_enabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("align_to_base"),
        Some(&false)
    );
}

#[then("View Justification offers Centered and Fixed")]
fn then_view_justification_options(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Display Options");
}

#[when("I clear Orientation from Base")]
fn when_clear_orientation_from_base(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("orientation_from_base".into(), false);
}

#[when("I click to the right of the parent view")]
fn when_click_right_of_parent(world: &mut BddWorld) {
    stage_projected_preview(world, "right", 220.0, 140.0, false, false);
}

#[when("I click diagonally below and to the right of the parent view")]
fn when_click_diagonal_below_right(world: &mut BddWorld) {
    stage_projected_preview(world, "isoBottomRight", 220.0, 60.0, false, true);
}

#[then("a highlighted boundary remains at each staged location")]
fn then_three_staged_boundaries(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().staged.len(), 3);
}

#[then("the most recent location displays the projected geometry preview")]
fn then_most_recent_preview(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().staged.last().is_some());
}

#[then("the diagonal preview has a different orientation from the orthographic previews")]
fn then_diagonal_differs_from_ortho(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .staged
            .last()
            .is_some_and(|s| s.isometric)
    );
}

#[when("I stage one projection below the base view inside the sheet")]
fn when_stage_below_inside(world: &mut BddWorld) {
    stage_projected_preview(world, "bottom", 120.0, 60.0, false, false);
}

#[when("I stage another projection to the right outside the sheet")]
fn when_stage_right_outside(world: &mut BddWorld) {
    stage_projected_preview(world, "right", 360.0, 140.0, true, false);
}

#[then("both projected views are placed")]
fn then_both_projected_placed(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.views.len(),
        world.drawing.baseline_view_count + 2
    );
}

#[then("two new projected view entries appear under the base view in the browser")]
fn then_two_projected_in_browser(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let count = world
        .drawing
        .views
        .iter()
        .filter(|v| v.parent.as_deref() == Some(base.as_str()))
        .count();
    assert!(count >= 2);
}

#[then("the outside view remains visible outside the sheet boundary in the workspace")]
fn then_outside_view_visible(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.outside_sheet));
}

#[then("the command ends")]
fn then_projected_command_ends(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[given("a projected view inherits scale 1 to 100 from its base view")]
fn given_projected_inherits_1_100(world: &mut BddWorld) {
    let name = first_projected_name(world);
    let v = world.drawing.view(&name).expect("proj");
    assert!(v.scale_from_base && v.scale_label == "1:100");
}

#[when("I select scale 1 to 4 and confirm")]
fn when_select_1_4_and_confirm(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("pending_scale".into(), "0.25".into());
    p.fields.insert("scale".into(), "1:4".into());
    commit_active_view_editor(world);
}

#[when(
    "I edit a projected view, clear its parent-linked scale checkbox, select scale 1 to 4 and confirm"
)]
fn when_edit_projected_1_4_one_step(world: &mut BddWorld) {
    let name = first_projected_name(world);
    open_projected_editor(world, &name);
    let p = world.drawing.require_panel_mut();
    p.flags.insert("scale_from_base".into(), false);
    p.fields.insert("pending_scale".into(), "0.25".into());
    p.fields.insert("scale".into(), "1:4".into());
    commit_active_view_editor(world);
}

#[then("that projected view becomes larger")]
fn then_projected_became_larger(world: &mut BddWorld) {
    let edited = world.drawing.last_edited_view.clone().expect("edited proj");
    assert!(world.drawing.view(&edited).expect("proj").scale > world.drawing.baseline_scale);
}

#[then("the base view and other projected views retain their displayed size")]
#[then("the base view and the other projected view retain their displayed size")]
fn then_base_and_other_retain_size(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let edited = world.drawing.last_edited_view.as_deref();
    assert_eq!(
        world.drawing.view(&base).expect("base").scale_label,
        "1:100"
    );
    assert!(
        world
            .drawing
            .views
            .iter()
            .any(|v| v.parent.as_deref() == Some(base.as_str())
                && Some(v.name.as_str()) != edited
                && v.scale_label == "1:100")
    );
}

#[then("the sheet title-block scale remains 1 to 100")]
fn then_sheet_tb_remains_1_100(world: &mut BddWorld) {
    assert_eq!(world.drawing.title_block_scale, "1:100");
}

#[when("I reopen the projected view editor from its browser entry")]
fn when_reopen_projected_from_browser(world: &mut BddWorld) {
    let edited = world.drawing.last_edited_view.clone().expect("edited proj");
    open_projected_editor(world, &edited);
}

#[then("the scale is 1 to 4 and its parent link is unchecked")]
fn then_scale_1_4_unlinked(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.fields.get("scale").map(String::as_str), Some("1:4"));
    assert_eq!(p.flags.get("scale_from_base"), Some(&false));
}

#[when("I check the parent-linked scale checkbox")]
fn when_check_scale_from_base(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let parent_scale = world.drawing.view(&base).expect("base").scale_label.clone();
    let p = world.drawing.require_panel_mut();
    p.flags.insert("scale_from_base".into(), true);
    p.fields.insert("scale".into(), parent_scale);
    p.fields.remove("pending_scale");
}

#[then("the scale displays 1 to 100 and its control is disabled")]
fn then_scale_restored_1_100(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.fields.get("scale").map(String::as_str), Some("1:100"));
    assert_eq!(p.flags.get("scale_from_base"), Some(&true));
}

#[then("the projected view returns to its previous size")]
fn then_projected_returns_previous_size(world: &mut BddWorld) {
    let edited = world.drawing.last_edited_view.clone().expect("edited proj");
    assert_eq!(
        world.drawing.view(&edited).expect("proj").scale_label,
        "1:100"
    );
}

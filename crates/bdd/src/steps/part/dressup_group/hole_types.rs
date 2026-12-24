// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Hole types, threads, drill point, and layout (`solid-model/hole`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{click_part_widget, ensure_live_solid_box, open_part_panel},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user reopens Hole1 for editing")]
fn reopen_hole1_for_editing(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Hole", "Hole");
}

#[when("the user selects the second Hole type and choose Loose fit and size #4")]
fn select_clearance_loose_4(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
}

#[then("the displayed hole and seat dimensions change")]
fn displayed_hole_and_seat_dimensions_change(_world: &mut BddWorld) {
    expect::not_implemented("the displayed hole and seat dimensions change");
}

#[then("size #4 and Loose fit remain selected")]
fn size_4_and_loose_retained(_world: &mut BddWorld) {
    expect::not_implemented("size #4 and Loose fit remain selected");
}

#[when("the user selects the third Hole type and ISO Metric profile")]
fn select_tapped_iso_metric(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
}

#[when("the user enables Full Depth and select the left direction icon")]
fn enable_full_depth_and_left_direction(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
}

#[then("the ISO profile, Full Depth and left direction remain selected")]
fn iso_full_depth_left_retained(_world: &mut BddWorld) {
    expect::not_implemented("the ISO profile, Full Depth and left direction remain selected");
}

#[given("the user edits Hole1 to use an ISO Metric thread and a 6 mm, 90-degree conical seat")]
fn edit_hole1_iso_and_csink(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the user accepts and reopens Hole1 for editing")]
fn accept_and_reopen_hole1_given(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Hole", "Hole");
}

#[when("the user selects the fourth Hole type")]
fn select_fourth_hole_type(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
}

#[when("the user selects no seat")]
fn select_no_seat(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
}

#[then("the 1/16–27 NPT designation remains displayed")]
fn npt_designation_retained(_world: &mut BddWorld) {
    expect::not_implemented("the 1/16–27 NPT designation remains displayed");
}

#[given(
    "the user reopens Hole1, sets an 8 mm distance termination, accepts it and reopens it for editing"
)]
fn set_8mm_distance_and_reopen(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Hole", "Hole");
}

#[when("the user selects the third Seat icon and enable Extend Start")]
fn select_spotface_and_extend_start(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
}

#[then("the third Seat icon remains selected")]
fn spotface_remains_selected(_world: &mut BddWorld) {
    expect::not_implemented("the third Seat icon remains selected");
}

#[then("Extend Start remains checked")]
fn extend_start_remains_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Extend Start"], true);
}

#[given(
    "the user reopens Hole1, sets an 8 mm distance termination and selects an angled drill point"
)]
fn set_8mm_and_angled_drill_point(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Hole", "Hole");
}

#[when("the user selects the flat Drill Point icon")]
fn select_flat_drill_point(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
}

#[then("the diagram shows a flat end without a point angle")]
fn diagram_shows_flat_end(_world: &mut BddWorld) {
    expect::not_implemented("the diagram shows a flat end without a point angle");
}

#[given("a Part document with a visible solid is open")]
fn part_with_visible_solid_open(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Hole", "Hole");
}

#[given("no saved floating dialog position overrides the default placement")]
fn no_saved_floating_override(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Hole", "Hole");
}

#[when("the user starts Hole")]
fn start_hole_command(world: &mut BddWorld) {
    open_part_panel(world, "Part.Hole", "Hole");
}

#[then(
    "the Hole Properties panel opens at 280px width anchored upper-left at 14px viewport inset clear of the ViewCube, Navigation Bar, and XYZ Triad"
)]
fn hole_panel_layout_contract(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Hole Properties panel opens at 280px width anchored upper-left at 14px viewport inset clear of the ViewCube, Navigation Bar, and XYZ Triad",
    );
}

#[then(
    "face/position selection renders as a Teal selection pill alongside 1px-bordered 40/60 numeric inputs with consistent unit precision"
)]
fn hole_panel_pill_and_inputs_contract(_world: &mut BddWorld) {
    expect::not_implemented(
        "face/position selection renders as a Teal selection pill alongside 1px-bordered 40/60 numeric inputs with consistent unit precision",
    );
}

#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+)"
)]
fn hole_panel_footer_contract(_world: &mut BddWorld) {
    expect::not_implemented(
        "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+)",
    );
}

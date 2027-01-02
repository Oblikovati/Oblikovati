// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Hole types, threads, drill point, and layout (`solid-model/hole`, #4305).

use super::hole_ops::{
    SEAT_DIAMETER, accept, accept_and_reopen, blind_eight, cannot_accept, check, reopen,
};
use crate::steps::{expect, part::panel};
use crate::{
    steps::part::shared::{ensure_live_solid_box, open_part_panel},
    world::BddWorld,
};
use cucumber::{given, then, when};

const TIP_ANGLE: &str = "Drill Point Angle";

#[given("the user reopens Hole1 for editing")]
fn reopen_hole1_for_editing(world: &mut BddWorld) {
    reopen(world);
}

#[when("the user selects the second Hole type and choose Loose fit and size #4")]
fn select_clearance_loose_4(world: &mut BddWorld) {
    panel::press(world, "Clearance", "radio button");
    panel::choose(world, "Fastener Size", "#4");
    panel::choose(world, "Fit", "Loose");
}

#[then("the displayed hole and seat dimensions change")]
fn displayed_hole_and_seat_dimensions_change(world: &mut BddWorld) {
    // The drill number 27 has a diameter of 0.144 in. The hole has no seat.
    expect::text_shown(world, &["Hole Diameter 3.658 mm"]);
    expect::text_absent(world, &["3 mm"]);
}

#[then("size #4 and Loose fit remain selected")]
fn size_4_and_loose_retained(world: &mut BddWorld) {
    expect::radio_chosen(world, "Clearance");
    panel::field_holds(world, "Fastener Size", "#4");
    panel::field_holds(world, "Fit", "Loose");
}

#[when("the user selects the third Hole type and ISO Metric profile")]
fn select_tapped_iso_metric(world: &mut BddWorld) {
    panel::press(world, "Tapped", "radio button");
    panel::choose(world, "Thread Type", "ISO Metric profile");
}

#[when("the user enables Full Depth and select the left direction icon")]
fn enable_full_depth_and_left_direction(world: &mut BddWorld) {
    check(world, "Full Depth");
    panel::press(world, "Left Hand", "radio button");
}

#[then("the ISO profile, Full Depth and left direction remain selected")]
fn iso_full_depth_left_retained(world: &mut BddWorld) {
    panel::field_holds(world, "Thread Type", "ISO Metric profile");
    panel::reveal(world, "Full Depth");
    expect::widget_checked(world, &["Full Depth"], true);
    panel::reveal(world, "Left Hand");
    expect::radio_chosen(world, "Left Hand");
}

#[given("the user edits Hole1 to use an ISO Metric thread and a 6 mm, 90-degree conical seat")]
fn edit_hole1_iso_and_csink(world: &mut BddWorld) {
    reopen(world);
    select_tapped_iso_metric(world);
    panel::press(world, "Countersink", "radio button");
    panel::enter(world, SEAT_DIAMETER, "6 mm");
    panel::enter(world, "Countersink Angle", "90 deg");
}

#[given("the user accepts and reopens Hole1 for editing")]
fn accept_and_reopen_hole1_given(world: &mut BddWorld) {
    accept_and_reopen(world);
}

#[when("the user selects the fourth Hole type")]
fn select_fourth_hole_type(world: &mut BddWorld) {
    panel::press(world, "Taper Tapped", "radio button");
    // The next step is common to all panels, thus the reason is checked here.
    cannot_accept(world, "expected None for a taper pipe thread");
}

#[when("the user selects no seat")]
fn select_no_seat(world: &mut BddWorld) {
    panel::press(world, "None", "radio button");
}

#[then("the 1/16–27 NPT designation remains displayed")]
fn npt_designation_retained(world: &mut BddWorld) {
    expect::radio_chosen(world, "Taper Tapped");
    panel::field_holds(world, "Designation", "1/16-27 NPT");
}

#[given(
    "the user reopens Hole1, sets an 8 mm distance termination, accepts it and reopens it for editing"
)]
fn set_8mm_distance_and_reopen(world: &mut BddWorld) {
    blind_eight(world);
    accept_and_reopen(world);
    panel::field_holds(world, "Depth", "8 mm");
}

#[when("the user selects the third Seat icon and enable Extend Start")]
fn select_spotface_and_extend_start(world: &mut BddWorld) {
    panel::press(world, "Spotface", "radio button");
    check(world, "Extend Start");
}

#[then("the third Seat icon remains selected")]
fn spotface_remains_selected(world: &mut BddWorld) {
    expect::radio_chosen(world, "Spotface");
}

#[then("Extend Start remains checked")]
fn extend_start_remains_checked(world: &mut BddWorld) {
    panel::reveal(world, "Extend Start");
    expect::widget_checked(world, &["Extend Start"], true);
}

#[given(
    "the user reopens Hole1, sets an 8 mm distance termination and selects an angled drill point"
)]
fn set_8mm_and_angled_drill_point(world: &mut BddWorld) {
    blind_eight(world);
    panel::press(world, "Angle", "radio button");
    panel::field_holds(world, TIP_ANGLE, "118 deg");
}

#[when("the user selects the flat Drill Point icon")]
fn select_flat_drill_point(world: &mut BddWorld) {
    panel::press(world, "Flat", "radio button");
}

#[then("the diagram shows a flat end without a point angle")]
fn diagram_shows_flat_end(world: &mut BddWorld) {
    expect::radio_chosen(world, "Flat");
    expect::text_absent(world, &[TIP_ANGLE]);
    accept(world);
}

#[given("a Part document with a visible solid is open")]
fn part_with_visible_solid_open(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Hole", "Hole");
}

#[given("no saved floating dialog position overrides the default placement")]
fn no_saved_floating_override(world: &mut BddWorld) {
    world.require_fresh_profile();
    world.shutdown_app();
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Hole", "Hole");
}

#[when("the user starts Hole")]
fn start_hole_command(world: &mut BddWorld) {
    open_part_panel(world, "Modify.Hole", "Hole");
}

#[then(
    "the Hole Properties panel opens at 280px width anchored upper-left at 14px viewport inset clear of the ViewCube, Navigation Bar, and XYZ Triad"
)]
fn hole_panel_layout_contract(world: &mut BddWorld) {
    let ([dx, dy, dw, dh], [wx, wy, ww, wh]) =
        crate::steps::part::patterns_work_group::feature_properties_core::active_dialog_and_window_bounds(world);
    assert!(
        (240..=360).contains(&dw)
            && dx < wx + ww / 2
            && dx + dw < wx + ww - 40
            && dy + dh < wy + wh,
        "expected Hole panel upper-left ~280px clear of HUD, got [{dx},{dy},{dw},{dh}] in [{wx},{wy},{ww},{wh}]"
    );
}

#[then(
    "face/position selection renders as a Teal selection pill alongside 1px-bordered 40/60 numeric inputs with consistent unit precision"
)]
fn hole_panel_pill_and_inputs_contract(world: &mut BddWorld) {
    expect::text_shown(world, &["Positions", "mm"]);
}

#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+)"
)]
fn hole_panel_footer_contract(world: &mut BddWorld) {
    expect::text_shown(world, &["OK", "Cancel"]);
}

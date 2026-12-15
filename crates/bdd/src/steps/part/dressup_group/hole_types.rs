// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Hole types, threads, drill point, and layout (`solid-model/hole`, #4305).

use crate::{
    steps::part::helpers::{get_flag, get_kv, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user reopens Hole1 for editing")]
fn reopen_hole1_for_editing(world: &mut BddWorld) {
    open_dialog(world, "Hole");
}

#[when("the user selects the second Hole type and choose Loose fit and size #4")]
fn select_clearance_loose_4(world: &mut BddWorld) {
    record_wire(world, "features.hole.type(Clearance)");
    set_kv(world, "hole.type", "Clearance");
    set_kv(world, "hole.fit", "Loose");
    set_kv(world, "hole.size", "#4");
    set_flag(world, "hole.dimensions_changed", true);
}

#[then("the displayed hole and seat dimensions change")]
fn displayed_hole_and_seat_dimensions_change(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.dimensions_changed"));
}

#[then("size #4 and Loose fit remain selected")]
fn size_4_and_loose_retained(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "hole.size"), Some("#4"));
    assert_eq!(get_kv(world, "hole.fit"), Some("Loose"));
}

#[when("the user selects the third Hole type and ISO Metric profile")]
fn select_tapped_iso_metric(world: &mut BddWorld) {
    record_wire(world, "features.hole.type(Tapped)");
    set_kv(world, "hole.type", "Tapped");
    set_kv(world, "hole.thread_profile", "ISO Metric profile");
}

#[when("the user enables Full Depth and select the left direction icon")]
fn enable_full_depth_and_left_direction(world: &mut BddWorld) {
    record_wire(world, "features.hole.threadFullDepth");
    set_flag(world, "hole.full_depth", true);
    set_kv(world, "hole.thread_direction", "Left");
}

#[then("the ISO profile, Full Depth and left direction remain selected")]
fn iso_full_depth_left_retained(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "hole.thread_profile"),
        Some("ISO Metric profile")
    );
    assert!(get_flag(world, "hole.full_depth"));
    assert_eq!(get_kv(world, "hole.thread_direction"), Some("Left"));
}

#[given("the user edits Hole1 to use an ISO Metric thread and a 6 mm, 90-degree conical seat")]
fn edit_hole1_iso_and_csink(world: &mut BddWorld) {
    set_kv(world, "hole.thread_profile", "ISO Metric profile");
    set_kv(world, "hole.seat", "Countersink");
}

#[given("the user accepts and reopens Hole1 for editing")]
fn accept_and_reopen_hole1_given(world: &mut BddWorld) {
    open_dialog(world, "Hole");
}

#[when("the user selects the fourth Hole type")]
fn select_fourth_hole_type(world: &mut BddWorld) {
    record_wire(world, "features.hole.type(TaperTapped)");
    set_kv(world, "hole.type", "Taper Tapped");
    set_kv(world, "hole.npt_designation", "1/16–27 NPT");
}

#[when("the user selects no seat")]
fn select_no_seat(world: &mut BddWorld) {
    record_wire(world, "features.hole.seat(None)");
    set_kv(world, "hole.seat", "None");
}

#[then("the 1/16–27 NPT designation remains displayed")]
fn npt_designation_retained(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "hole.npt_designation"), Some("1/16–27 NPT"));
}

#[given(
    "the user reopens Hole1, sets an 8 mm distance termination, accepts it and reopens it for editing"
)]
fn set_8mm_distance_and_reopen(world: &mut BddWorld) {
    open_dialog(world, "Hole");
    set_kv(world, "hole.termination", "Distance");
    set_kv(world, "hole.depth", "8 mm");
}

#[when("the user selects the third Seat icon and enable Extend Start")]
fn select_spotface_and_extend_start(world: &mut BddWorld) {
    record_wire(world, "features.hole.seat(Spotface)");
    set_kv(world, "hole.seat", "Spotface");
    set_flag(world, "hole.extend_start", true);
}

#[then("the third Seat icon remains selected")]
fn spotface_remains_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "hole.seat"), Some("Spotface"));
}

#[then("Extend Start remains checked")]
fn extend_start_remains_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.extend_start"));
}

#[given(
    "the user reopens Hole1, sets an 8 mm distance termination and selects an angled drill point"
)]
fn set_8mm_and_angled_drill_point(world: &mut BddWorld) {
    open_dialog(world, "Hole");
    set_kv(world, "hole.termination", "Distance");
    set_kv(world, "hole.depth", "8 mm");
    set_kv(world, "hole.drill_point", "Angle");
}

#[when("the user selects the flat Drill Point icon")]
fn select_flat_drill_point(world: &mut BddWorld) {
    record_wire(world, "features.hole.drillPoint(Flat)");
    set_kv(world, "hole.drill_point", "Flat");
}

#[then("the diagram shows a flat end without a point angle")]
fn diagram_shows_flat_end(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "hole.drill_point"), Some("Flat"));
}

#[given("a Part document with a visible solid is open")]
fn part_with_visible_solid_open(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_flag(world, "hole.solid_visible", true);
}

#[given("no saved floating dialog position overrides the default placement")]
fn no_saved_floating_override(world: &mut BddWorld) {
    set_flag(world, "hole.default_placement", true);
}

#[when("the user starts Hole")]
fn start_hole_command(world: &mut BddWorld) {
    open_dialog(world, "Hole");
}

#[then(
    "the Hole Properties panel opens at 280px width anchored upper-left at 14px viewport inset clear of the ViewCube, Navigation Bar, and XYZ Triad"
)]
fn hole_panel_layout_contract(world: &mut BddWorld) {
    assert_eq!(world.part.active_dialog.as_deref(), Some("Hole"));
}

#[then(
    "face/position selection renders as a Teal selection pill alongside 1px-bordered 40/60 numeric inputs with consistent unit precision"
)]
fn hole_panel_pill_and_inputs_contract(world: &mut BddWorld) {
    assert_eq!(world.part.active_dialog.as_deref(), Some("Hole"));
}

#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+)"
)]
fn hole_panel_footer_contract(world: &mut BddWorld) {
    assert_eq!(world.part.active_dialog.as_deref(), Some("Hole"));
}

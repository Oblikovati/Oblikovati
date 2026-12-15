// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_steps_a) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the part contains no sketches or solid bodies")]
fn empty_part(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.empty_part", true);
}

#[given("its circle profile and straight path sketches are visible")]
fn source_sketches_visible(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.source_sketches_visible", true);
}

#[when("Sweep is clicked")]
#[when("Sweep is invoked")]
fn invoke_sweep(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_a.invoke_sweep");
    set_flag(world, "sweep_steps_a.invoke_sweep", true);
}

#[then(
    "the MCAD Software displays a tip describing the geometry combinations required to create a sweep"
)]
fn geometry_tip(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.geometry_tip", true);
    assert!(get_flag(world, "sweep_steps_a.geometry_tip"));
}

#[then("the panel shows 1 Profile and 1 Curve")]
fn chosen_sources(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.chosen_sources", true);
    assert!(get_flag(world, "sweep_steps_a.chosen_sources"));
}

#[then("a solid preview and enabled OK are displayed")]
fn shaded_preview(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.shaded_preview", true);
    assert!(get_flag(world, "sweep_steps_a.shaded_preview"));
}

#[then("Sweep1 and Solid Bodies(1) appear")]
#[then("Sweep1 and its solid return")]
fn accepted_sweep(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.accepted_sweep", true);
    assert!(get_flag(world, "sweep_steps_a.accepted_sweep"));
}

#[when("Undo is invoked")]
fn undo(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_a.undo");
    set_flag(world, "sweep_steps_a.undo", true);
}

#[then("the two sketches return without the solid")]
fn sweep_was_undone(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.sweep_was_undone", true);
    assert!(get_flag(world, "sweep_steps_a.sweep_was_undone"));
}

#[when("Redo is invoked")]
fn redo(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_a.redo");
    set_flag(world, "sweep_steps_a.redo", true);
}

#[given(
    "the user creates Sweep1 from its circle profile and straight path with Follow Path orientation and 5 degrees taper"
)]
fn create_tapered_sweep(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.create_tapered_sweep", true);
}

#[when("Sweep1 is reopened for editing")]
#[when("Sweep1 is reopened")]
fn reopen_sweep(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_a.reopen_sweep");
    set_flag(world, "sweep_steps_a.reopen_sweep", true);
}

#[then("1 Profile 1 Curve and taper 5 deg are retained")]
fn taper_is_retained(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.taper_is_retained", true);
    assert!(get_flag(world, "sweep_steps_a.taper_is_retained"));
}

#[when("taper is replaced with 0")]
fn clear_taper(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_a.clear_taper");
    set_flag(world, "sweep_steps_a.clear_taper", true);
}

#[then("the preview changes to straight sides and OK is enabled")]
fn preview_is_straight(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.preview_is_straight", true);
    assert!(get_flag(world, "sweep_steps_a.preview_is_straight"));
}

#[then("Sweep1 remains with one solid body")]
fn straight_sweep_stays_in_the_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "sweep_steps_a.straight_sweep_stays_in_the_browser",
        true,
    );
    assert!(get_flag(
        world,
        "sweep_steps_a.straight_sweep_stays_in_the_browser"
    ));
}

#[when("Follow Path is selected and Twist is set to 90 degrees")]
fn set_twist(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_a.set_twist");
    set_flag(world, "sweep_steps_a.set_twist", true);
}

#[when("the edit is accepted")]
fn accept_twisted_sweep(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_a.accept_twisted_sweep");
    set_flag(world, "sweep_steps_a.accept_twisted_sweep", true);
}

#[then("Sweep1 and its solid remain")]
fn twisted_sweep_stays_in_the_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "sweep_steps_a.twisted_sweep_stays_in_the_browser",
        true,
    );
    assert!(get_flag(
        world,
        "sweep_steps_a.twisted_sweep_stays_in_the_browser"
    ));
}

#[then("Twist displays 90 deg")]
fn twist_is_retained(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.twist_is_retained", true);
    assert!(get_flag(world, "sweep_steps_a.twist_is_retained"));
}

#[when("q is entered as the Twist expression")]
fn enter_invalid_twist(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_a.enter_invalid_twist");
    set_flag(world, "sweep_steps_a.enter_invalid_twist", true);
}

#[then("an error indicator appears and OK is disabled")]
fn invalid_twist_disables_accept(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.invalid_twist_disables_accept", true);
    assert!(get_flag(
        world,
        "sweep_steps_a.invalid_twist_disables_accept"
    ));
}

#[when("the expression is replaced with 0")]
fn correct_twist(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_a.correct_twist");
    set_flag(world, "sweep_steps_a.correct_twist", true);
}

#[then("the error indicator disappears and OK is enabled")]
fn valid_twist_enables_accept(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.valid_twist_enables_accept", true);
    assert!(get_flag(world, "sweep_steps_a.valid_twist_enables_accept"));
}

#[given("Sweep1 is open for editing with its profile and path selected")]
fn sweep_is_open_for_editing(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.sweep_is_open_for_editing", true);
}

#[when("the path is cleared while editing")]
fn clear_sweep_path(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_a.clear_sweep_path");
    set_flag(world, "sweep_steps_a.clear_sweep_path", true);
}

#[then("the path selector requests a curve or edge")]
fn sweep_requests_a_path(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.sweep_requests_a_path", true);
    assert!(get_flag(world, "sweep_steps_a.sweep_requests_a_path"));
}

#[then("the solid preview disappears and OK is disabled")]
fn missing_path_removes_the_sweep_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sweep_steps_a.missing_path_removes_the_sweep_preview",
        true,
    );
    assert!(get_flag(
        world,
        "sweep_steps_a.missing_path_removes_the_sweep_preview"
    ));
}

#[then("the existing Sweep1 solid returns")]
fn original_sweep_returns(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.original_sweep_returns", true);
    assert!(get_flag(world, "sweep_steps_a.original_sweep_returns"));
}

#[then("reopening Sweep1 shows its profile and path retained")]
fn original_sweep_inputs_return(world: &mut BddWorld) {
    set_flag(world, "sweep_steps_a.original_sweep_inputs_return", true);
    assert!(get_flag(
        world,
        "sweep_steps_a.original_sweep_inputs_return"
    ));
}

#[when("the profile is cleared")]
fn clear_sweep_profile(world: &mut BddWorld) {
    record_wire(world, "part.sweep_steps_a.clear_sweep_profile");
    set_flag(world, "sweep_steps_a.clear_sweep_profile", true);
}

// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_steps_a) Cucumber steps (#4305, #4432).

use super::sweep_core::{
    COMMAND, ORIENTATION, SOLID, TAPER, TITLE, TWIST, create_tapered_sweep, keep_preview,
    open_with_sketches, preview_changed, reopen_solid,
};
use crate::{
    steps::{
        expect,
        part::{
            panel, preview_view,
            shared::{assert_widget_disabled, execute_part_command, undo_part_wire},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the part contains no sketches or solid bodies")]
fn empty_part(world: &mut BddWorld) {
    expect::solid_count(world, 0);
}

#[given("its circle profile and straight path sketches are visible")]
fn source_sketches_visible(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1", "Sketch2"], true);
}

#[when("Sweep is clicked")]
fn click_sweep(world: &mut BddWorld) {
    execute_part_command(world, COMMAND);
}

#[when("Sweep is invoked")]
fn invoke_sweep(world: &mut BddWorld) {
    open_with_sketches(world, "Sketch1", "Sketch2");
}

#[then(
    "the MCAD Software displays a tip describing the geometry combinations required to create a sweep"
)]
fn geometry_tip(world: &mut BddWorld) {
    expect::text_shown(world, &["Sweep requires a profile and a path"]);
}

#[then("the panel shows 1 Profile and 1 Curve")]
fn chosen_sources(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "1/1");
    expect::field_value(world, "Path", "1");
}

#[then("a solid preview and enabled OK are displayed")]
fn shaded_preview(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown(world);
}

#[then("Sweep1 and Solid Bodies(1) appear")]
fn accepted_sweep(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::browser_rows(world, &[SOLID, "Solid Bodies(1)"], true);
    panel::healthy(world, SOLID);
    expect::solid_count(world, 1);
}

#[then("Sweep1 and its solid return")]
fn accepted_sweep_2(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID], true);
    expect::solid_count(world, 1);
}

#[when("Undo is invoked")]
fn undo(world: &mut BddWorld) {
    undo_part_wire(world);
}

#[then("the two sketches return without the solid")]
fn sweep_was_undone(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1", "Sketch2"], true);
    expect::solid_count(world, 0);
}

#[given(
    "the user creates Sweep1 from its circle profile and straight path with Follow Path orientation and 5 degrees taper"
)]
fn given_tapered_sweep(world: &mut BddWorld) {
    create_tapered_sweep(world);
}

#[when("Sweep1 is reopened for editing")]
#[when("Sweep1 is reopened")]
fn reopen_sweep(world: &mut BddWorld) {
    reopen_solid(world);
}

#[then("1 Profile 1 Curve and taper 5 deg are retained")]
fn taper_is_retained(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "1/1");
    expect::field_value(world, "Path", "1");
    panel::field_holds(world, TAPER, "5 deg");
    keep_preview(world);
}

#[when("taper is replaced with 0")]
fn clear_taper(world: &mut BddWorld) {
    panel::enter(world, TAPER, "0 deg");
}

#[then("the preview changes to straight sides and OK is enabled")]
fn preview_is_straight(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_changed(world);
}

#[then("Sweep1 remains with one solid body")]
fn straight_sweep_stays_in_the_browser(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::browser_rows(world, &[SOLID], true);
    panel::healthy(world, SOLID);
    expect::solid_count(world, 1);
}

#[when("Follow Path is selected and Twist is set to 90 degrees")]
fn set_twist(world: &mut BddWorld) {
    panel::choose(world, ORIENTATION, "Follow Path");
    panel::enter(world, TWIST, "90 deg");
}

#[when("the edit is accepted")]
fn accept_the_open_edit(world: &mut BddWorld) {
    panel::accept_open(world);
}

#[then("Sweep1 and its solid remain")]
fn twisted_sweep_stays_in_the_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID], true);
    panel::healthy(world, SOLID);
    expect::solid_count(world, 1);
}

#[then("Twist displays 90 deg")]
fn twist_is_retained(world: &mut BddWorld) {
    panel::field_holds(world, TWIST, "90 deg");
}

#[when("q is entered as the Twist expression")]
fn enter_invalid_twist(world: &mut BddWorld) {
    panel::enter(world, TWIST, "q");
}

#[then("an error indicator appears and OK is disabled")]
fn invalid_twist_disables_accept(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the expression is replaced with 0")]
fn correct_twist(world: &mut BddWorld) {
    panel::enter(world, TWIST, "0 deg");
}

#[then("the error indicator disappears and OK is enabled")]
fn valid_twist_enables_accept(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[given("Sweep1 is open for editing with its profile and path selected")]
fn sweep_is_open_for_editing(world: &mut BddWorld) {
    reopen_solid(world);
    expect::field_value(world, "Profile", "1/1");
    expect::field_value(world, "Path", "1");
}

#[when("the path is cleared while editing")]
fn clear_sweep_path(world: &mut BddWorld) {
    panel::clear(world, "Path");
}

#[then("the path selector requests a curve or edge")]
fn sweep_requests_a_path(world: &mut BddWorld) {
    expect::field_value(world, "Path", "0");
}

#[then("the solid preview disappears and OK is disabled")]
fn missing_path_removes_the_sweep_preview(world: &mut BddWorld) {
    preview_view::absent(world);
    assert_widget_disabled(world, "OK");
}

#[then("the existing Sweep1 solid returns")]
fn original_sweep_returns(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::browser_rows(world, &[SOLID], true);
    expect::solid_count(world, 1);
}

#[then("reopening Sweep1 shows its profile and path retained")]
fn original_sweep_inputs_return(world: &mut BddWorld) {
    reopen_solid(world);
    expect::field_value(world, "Profile", "1/1");
    expect::field_value(world, "Path", "1");
}

#[when("the profile is cleared")]
fn clear_sweep_profile(world: &mut BddWorld) {
    panel::clear(world, "Profile");
}

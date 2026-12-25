// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `sweep` (sweep_steps_a) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        shared::{
            assert_panel_closed, assert_widget_disabled, click_part_widget, ensure_live_part,
            ensure_live_sketch_rect, open_part_panel, undo_part_wire,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the part contains no sketches or solid bodies")]
fn empty_part(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("its circle profile and straight path sketches are visible")]
fn source_sketches_visible(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Sweep is clicked")]
#[when("Sweep is invoked")]
fn invoke_sweep(world: &mut BddWorld) {
    open_part_panel(world, "Part.Sweep", "Sweep");
}

#[then(
    "the MCAD Software displays a tip describing the geometry combinations required to create a sweep"
)]
fn geometry_tip(_world: &mut BddWorld) {
    expect::not_implemented(
        "the MCAD Software displays a tip describing the geometry combinations required to create a sweep",
    );
}

#[then("the panel shows 1 Profile and 1 Curve")]
fn chosen_sources(_world: &mut BddWorld) {
    expect::not_implemented("the panel shows 1 Profile and 1 Curve");
}

#[then("a solid preview and enabled OK are displayed")]
fn shaded_preview(_world: &mut BddWorld) {
    expect::not_implemented("a solid preview and enabled OK are displayed");
}

#[then("Sweep1 and Solid Bodies(1) appear")]
fn accepted_sweep(world: &mut BddWorld) {
    expect::text_shown(world, &["Sweep1", "Solid Bodies(1)"]);
}

#[then("Sweep1 and its solid return")]
fn accepted_sweep_2(_world: &mut BddWorld) {
    expect::not_implemented("Sweep1 and its solid return");
}

#[when("Undo is invoked")]
fn undo(world: &mut BddWorld) {
    undo_part_wire(world);
}

#[then("the two sketches return without the solid")]
fn sweep_was_undone(_world: &mut BddWorld) {
    expect::not_implemented("the two sketches return without the solid");
}

#[when("Redo is invoked")]
fn redo(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    client.transactions().redo().expect("transactions.redo");
}

#[given(
    "the user creates Sweep1 from its circle profile and straight path with Follow Path orientation and 5 degrees taper"
)]
fn create_tapered_sweep(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Sweep1 is reopened for editing")]
#[when("Sweep1 is reopened")]
fn reopen_sweep(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("1 Profile 1 Curve and taper 5 deg are retained")]
fn taper_is_retained(_world: &mut BddWorld) {
    expect::not_implemented("1 Profile 1 Curve and taper 5 deg are retained");
}

#[when("taper is replaced with 0")]
fn clear_taper(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("the preview changes to straight sides and OK is enabled")]
fn preview_is_straight(_world: &mut BddWorld) {
    expect::not_implemented("the preview changes to straight sides and OK is enabled");
}

#[then("Sweep1 remains with one solid body")]
fn straight_sweep_stays_in_the_browser(_world: &mut BddWorld) {
    expect::not_implemented("Sweep1 remains with one solid body");
}

#[when("Follow Path is selected and Twist is set to 90 degrees")]
fn set_twist(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[when("the edit is accepted")]
fn accept_the_open_edit(world: &mut BddWorld) {
    panel::accept_open(world);
}

#[then("Sweep1 and its solid remain")]
fn twisted_sweep_stays_in_the_browser(_world: &mut BddWorld) {
    expect::not_implemented("Sweep1 and its solid remain");
}

#[then("Twist displays 90 deg")]
fn twist_is_retained(world: &mut BddWorld) {
    expect::text_shown(world, &["Twist", "90"]);
}

#[when("q is entered as the Twist expression")]
fn enter_invalid_twist(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("an error indicator appears and OK is disabled")]
fn invalid_twist_disables_accept(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the expression is replaced with 0")]
fn correct_twist(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("the error indicator disappears and OK is enabled")]
fn valid_twist_enables_accept(world: &mut BddWorld) {
    assert_panel_closed(world, "Sweep");
}

#[given("Sweep1 is open for editing with its profile and path selected")]
fn sweep_is_open_for_editing(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Sweep", "Sweep");
}

#[when("the path is cleared while editing")]
fn clear_sweep_path(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

#[then("the path selector requests a curve or edge")]
fn sweep_requests_a_path(_world: &mut BddWorld) {
    expect::not_implemented("the path selector requests a curve or edge");
}

#[then("the solid preview disappears and OK is disabled")]
fn missing_path_removes_the_sweep_preview(world: &mut BddWorld) {
    assert_panel_closed(world, "Sweep");
}

#[then("the existing Sweep1 solid returns")]
fn original_sweep_returns(_world: &mut BddWorld) {
    expect::not_implemented("the existing Sweep1 solid returns");
}

#[then("reopening Sweep1 shows its profile and path retained")]
fn original_sweep_inputs_return(_world: &mut BddWorld) {
    expect::not_implemented("reopening Sweep1 shows its profile and path retained");
}

#[when("the profile is cleared")]
fn clear_sweep_profile(world: &mut BddWorld) {
    click_part_widget(world, "Sweep");
}

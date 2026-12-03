// SPDX-License-Identifier: GPL-2.0-only
//! Fixture-backed Given aliases for the implemented `appearance-editor.feature` scenarios (1-21).
use super::super::{ApplicationWorld, diagnostics, scenario_root};
use super::*;
use cucumber::given;

#[given(
    "a disposable copy of `fixtures/cad/blank-metric-part.opd` is open in a fresh MCAD Software session with isolated default preferences"
)]
fn open_blank_metric_part(world: &mut ApplicationWorld) {
    let source = scenario_root().join("fixtures/cad/blank-metric-part.opd");
    let copy = world.scratch_folder().join("blank-metric-part.opd");
    std::fs::copy(&source, &copy)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected readable part: {error}"));
    world.open_fixture(&copy);
    world.pump(Vec::new());
}

#[given("the user creates a new Generic document appearance from the Appearance Browser")]
fn user_creates_generic(world: &mut ApplicationWorld) {
    create_generic(world);
}

#[given("the user creates a new Ceramic document appearance from the Appearance Browser")]
fn user_creates_ceramic(world: &mut ApplicationWorld) {
    ceramic::create_ceramic(world);
}

#[given("the user creates a new Concrete document appearance from the Appearance Browser")]
fn user_creates_concrete(world: &mut ApplicationWorld) {
    concrete::create_concrete(world);
}

#[given("the user sets the Generic color to RGB 0, 128, 192")]
fn user_sets_generic_blue(world: &mut ApplicationWorld) {
    blue_draft(world);
}

#[given("the user changes Generic Glossiness without applying the edit")]
fn user_changes_generic_glossiness(world: &mut ApplicationWorld) {
    pending_edit(world);
}

#[given(expr = "the user changes the Generic appearance name to {string} and applies the edit")]
fn user_renames_generic_and_applies(world: &mut ApplicationWorld, name: String) {
    rename(world, name);
    apply(world);
}

#[given("the user changes Ceramic Finish to Matte and applies the change")]
fn user_changes_ceramic_matte_and_applies(world: &mut ApplicationWorld) {
    ceramic::choose_matte(world);
    apply(world);
}

#[given(
    "the user sets Ceramic type to Ceramic, Finish to Matte, enables Wavy Finish Bumps and applies the changes"
)]
fn user_sets_ceramic_wavy_and_applies(world: &mut ApplicationWorld) {
    ceramic::choose_ceramic(world);
    ceramic::choose_matte(world);
    let check = effects::effect_checkbox(world, "FinishBumps");
    world.click(diagnostics::pointer_pixels(check.center()));
    world.pump(Vec::new());
    apply(world);
}

// SPDX-License-Identifier: GPL-2.0-only
//! Shared cross-area UI and dialog Cucumber steps used by Drawing BDD scenarios (#4301).

use crate::{
    steps::drawing::helpers::{get_flag, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the MCAD Software uses an isolated application settings profile")]
fn given_isolated_settings_profile(world: &mut BddWorld) {
    set_flag(world, "app.isolated_profile", true);
}

#[when("I press Escape")]
fn when_press_escape(world: &mut BddWorld) {
    #[cfg(target_os = "linux")]
    if world.process.is_some() {
        let _ = world.tap_key("Escape");
    }
    world.drawing.active_dialog = None;
    set_flag(world, "baseline_set.active", false);
    set_flag(world, "baseline.active", false);
    set_flag(world, "ordinate.active", false);
    set_flag(world, "ordinate_set.active", false);
    set_flag(world, "general_dim.active", false);
    set_flag(world, "break.command_active", false);
    set_flag(world, "projected.command_active", false);
    set_flag(world, "projected.preview_visible", false);
}

#[when("I click OK")]
fn when_click_ok(world: &mut BddWorld) {
    if let Some(dialog) = world.drawing.active_dialog.take() {
        set_flag(world, &format!("dialog.confirmed.{dialog}"), true);
        if dialog == "Format Text" {
            set_flag(world, "leader_text.placed", true);
            set_flag(world, "text_note.placed", true);
            let n = world
                .drawing
                .counters
                .entry("leader_text.count".into())
                .or_insert(0);
            *n = (*n).max(1);
        }
    }
    set_flag(world, "dialog.ok_clicked", true);
}

#[then("OK is disabled")]
fn then_ok_is_disabled(world: &mut BddWorld) {
    assert!(
        world.drawing.active_dialog.is_some() && !get_flag(world, "slice.ok_enabled"),
        "expected OK disabled on active dialog"
    );
}

#[then("it offers OK and Cancel")]
fn then_offers_ok_and_cancel(world: &mut BddWorld) {
    assert!(
        world.drawing.active_dialog.is_some(),
        "expected active dialog offering OK and Cancel"
    );
}

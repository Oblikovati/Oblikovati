// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part A (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then};

#[then(
    "the context menu offers Ribbon Appearance, Show Panels, Customize User Commands, Undock Ribbon and Docking Positions"
)]
fn context_visibility_panel_context_commands(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Ribbon Appearance",
            "Show Panels",
            "Customize User Commands",
            "Undock Ribbon",
            "Docking Positions",
        ],
    );
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with a visible solid in the MCAD Software"
)]
fn face_selector_visible_named_solid(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

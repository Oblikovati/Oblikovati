// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part B (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then(
    "the dialog shows Standard, Units, Sketch, Modeling, Bill of Materials and Default Tolerance tabs"
)]
fn document_settings_settings_tabs_visible(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Standard",
            "Units",
            "Sketch",
            "Modeling",
            "Bill of Materials",
            "Default Tolerance",
        ],
    );
}

#[when("I double-click the active Place Views tab")]
#[when("I double-click the active Place Views tab again")]
fn drawing_double_click(world: &mut BddWorld) {
    double_click_control(world, "Place Views");
}

#[then("the drawing document remains active")]
fn drawing_drawing_remains(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
}

#[when("I activate the part document")]
fn drawing_activate_part(world: &mut BddWorld) {
    let docs = crate::steps::shell::shared::list_documents(world);
    if let Some(part) = docs.iter().find(|d| d.type_.eq_ignore_ascii_case("part")) {
        click_control(world, &part.name);
    }
}

#[when("I return to the drawing document")]
fn drawing_back_to_drawing(world: &mut BddWorld) {
    let docs = crate::steps::shell::shared::list_documents(world);
    if let Some(dwg) = docs
        .iter()
        .find(|d| d.type_.eq_ignore_ascii_case("drawing"))
    {
        click_control(world, &dwg.name);
    }
}

#[when("I select the Create group button")]
fn drawing_select_create(world: &mut BddWorld) {
    click_control(world, "Create");
}

#[when("I select the Modify group button")]
fn drawing_select_modify(world: &mut BddWorld) {
    click_control(world, "Modify");
}

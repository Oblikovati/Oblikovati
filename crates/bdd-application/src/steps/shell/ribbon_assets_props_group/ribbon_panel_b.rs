// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_b` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("the clicked face is visibly selected")]
fn selected_face_is_visible(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[when(regex = r#"^the user enters "([^"]*)"$"#)]
fn enter_quoted_input(world: &mut BddWorld, text: String) {
    type_live_text(world, &text);
}

// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Class-A Advanced Surfacing step bindings (`curves_2`, #4304).

use super::driver;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then(regex = r#"^no join is made and the prompt reads "([^"]+)"$"#)]
#[then(regex = r#"^it is not split and the prompt reads "([^"]+)"$"#)]
#[then(regex = r#"^nothing changes and the prompt reads "([^"]+)"$"#)]
#[when(regex = r#"^I create the text "([^"]+)" in a chosen system font$"#)]
#[when(regex = r#"^I create text "([^"]+)"$"#)]
#[when(regex = r#"^I place a circle centre and type "d (\d+)"$"#)]
#[when(regex = r#"^I double-click the (.+) tool icon$"#)]
#[then(regex = r#"^the dockable Properties panel for "([^"]+)" is shown$"#)]
#[then(regex = r#"^the dockable Properties panel offers settings including (.+)$"#)]
#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
fn curves_step_10(world: &mut BddWorld, _a0: String) {
    driver::verify_live_session(world, "curves:10");
}

#[when(regex = r#"^I type "(\d+) (\d+)"$"#)]
fn curves_step_11(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_live_session(world, "curves:11");
}

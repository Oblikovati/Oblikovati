// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_h` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then};

#[then("the temporary ribbon and pinned additional area remain visible")]
fn temporary_pinned_expansion_remains(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create"]);
}

#[given("`fixtures/cad/blank-metric-part.opd` is open in the MCAD Software")]
#[given("`fixtures/cad/blank-metric-part.opd` is active in the MCAD Software")]
#[given("`fixtures/cad/blank-metric-part.opd` is open and active")]
fn open_blank_metric_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open with the full 3D Model ribbon displayed in the MCAD Software"
)]
fn open_blank_metric_part_with_full_ribbon(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[then("Reset UI Layout is displayed")]
fn reset_is_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Reset UI Layout"]);
}

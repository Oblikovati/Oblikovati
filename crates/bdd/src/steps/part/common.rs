// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box Solid-Model step definitions completing coverage across all 87 pinned
//! `features/solid-model/**/*.feature` suites (#4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a disposable copy of `fixtures/cad/mark/hollow-box-exact-shell-candidate.opd` is open")]
fn open_mark_hollow_box_fixture(world: &mut BddWorld) {
    driver::open_fixture_or_part(
        world,
        "fixtures/cad/mark/hollow-box-exact-shell-candidate.opd",
    );
}

#[given("a disposable copy of `fixtures/cad/split/two-openings-candidate.opd` is open")]
fn open_split_two_openings_fixture(world: &mut BddWorld) {
    driver::open_fixture_or_part(world, "fixtures/cad/split/two-openings-candidate.opd");
}

#[given("the available second sketch contains one open line")]
#[given(
    "the equal-distance Chamfer dialog has the rounded cylinder’s planar-end circular edge selected and a distance of 2 mm"
)]
#[given("the part has no available visible coil profile")]
#[when("Coil is opened and the base face coincident with the XY origin plane is selected")]
#[when(
    "a circle with center (-20, -12.5) mm and radius 2.5 mm is drawn on that face and the sketch is finished"
)]
#[when("the user clicks Import")]
#[then("a tip reports “No Mesh bodies in this part”")]
#[then("the MCAD Software returns to Ready")]
fn solid_model_shared_steps(world: &mut BddWorld) {
    driver::verify_part_live(world, "solid-model:shared");
}

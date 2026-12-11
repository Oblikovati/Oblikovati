// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box Application fixture step completing coverage across all 44 pinned
//! `features/application/**/*.feature` suites (#4307).

use super::driver;
use crate::world::BddWorld;
use cucumber::given;

#[given("a disposable copy of `fixtures/cad/material-editor/solid-generic-appearance.opd` is open")]
fn open_material_editor_fixture(world: &mut BddWorld) {
    driver::open_fixture_or_app(
        world,
        "fixtures/cad/material-editor/solid-generic-appearance.opd",
    );
}

// SPDX-License-Identifier: GPL-2.0-only
//! Pinned `MCAD-Scenarios` `(feature_rel, scenario_name)` tables ported to `oblikovati-bdd` (#4298).

mod assembly;
mod drawing;
mod sketch3d;

use crate::areas::{BddArea, PortedScenario};

const APPLICATION: &[PortedScenario] = &[PortedScenario {
    feature_rel: "body-properties/body-properties.feature",
    scenario_name: "Update unavailable physical properties for a solid body",
}];

const SKETCH: &[PortedScenario] = &[PortedScenario {
    feature_rel: "degrees-of-freedom/scenario.feature",
    scenario_name: "degrees-of-freedom-01 Show indicators on a rectangle",
}];

const SOLID_MODEL: &[PortedScenario] = &[PortedScenario {
    feature_rel: "projection-fixtures/projection-fixtures.feature",
    scenario_name: "solid-projection-fixture-01 Prepare a rectangular source",
}];

/// Return the ported pinned scenarios for `area`.
pub const fn for_area(area: BddArea) -> &'static [PortedScenario] {
    match area {
        BddArea::Application => APPLICATION,
        BddArea::Sketch => SKETCH,
        BddArea::SolidModel => SOLID_MODEL,
        BddArea::Assembly => assembly::SCENARIOS,
        BddArea::Drawing => drawing::SCENARIOS,
        BddArea::Sketch3d => sketch3d::SCENARIOS,
    }
}

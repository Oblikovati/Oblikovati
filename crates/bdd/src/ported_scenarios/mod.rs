// SPDX-License-Identifier: GPL-2.0-only
//! Pinned `MCAD-Scenarios` `(feature_rel, scenario_name)` tables ported to `oblikovati-bdd` (#4298).

mod assembly;
mod drawing;
mod sketch;
mod sketch3d;
mod solid_model;

use crate::areas::{BddArea, PortedScenario};

const APPLICATION: &[PortedScenario] = &[PortedScenario {
    feature_rel: "body-properties/body-properties.feature",
    scenario_name: "Update unavailable physical properties for a solid body",
}];

/// Return the ported pinned scenarios for `area`.
pub const fn for_area(area: BddArea) -> &'static [PortedScenario] {
    match area {
        BddArea::Application => APPLICATION,
        BddArea::Sketch => sketch::SCENARIOS,
        BddArea::SolidModel => solid_model::SCENARIOS,
        BddArea::Assembly => assembly::SCENARIOS,
        BddArea::Drawing => drawing::SCENARIOS,
        BddArea::Sketch3d => sketch3d::SCENARIOS,
    }
}

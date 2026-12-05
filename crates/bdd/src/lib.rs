// SPDX-License-Identifier: GPL-2.0-only
//! Dedicated black-box Tier-3 Cucumber BDD runner (`oblikovati-bdd`, T11 #4274).
//! Strictly prohibited from depending on internal workspace crates (depends only on `oblikovati-api`).

mod areas;
mod steps;
mod world;

pub use areas::{BddArea, discover_area_features, selected_areas_from_env};
pub use steps::run_blackbox_cucumber;
pub use world::{
    AssemblyBddState, BddWorld, DrawingBddState, InputProvenance, PartBddState, ShellBddState,
    SketchBddState, pump_until,
};

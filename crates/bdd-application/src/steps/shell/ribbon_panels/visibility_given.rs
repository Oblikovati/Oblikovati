// SPDX-License-Identifier: GPL-2.0-only
//! The states of the ribbon that the feature "ribbon panel visibility" starts from.

use super::claims::Claim;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given};

#[given("Measure, Material and Appearance, Options, Clipboard, Find and Team Web are checked")]
#[given("Modify is checked and Primitives is unchecked")]
#[given("Modify is visible and Parameters is hidden")]
#[given("Modify is visible while Parameters is hidden")]
#[given("Primitives is hidden and Create and Modify are visible")]
#[given("Tutorials is unchecked")]
#[given("the 3D Model ribbon is active and docked at the left side")]
#[given("the 3D Model ribbon is docked at the top with Modify visible")]
#[given("the 3D Model ribbon is docked on the left")]
#[given("the 3D Model ribbon is docked on the left with Modify visible")]
#[given("the 3D Model ribbon is docked on the left with the Modify panel visible")]
#[given("the 3D Model ribbon is docked on the right with Modify visible")]
#[given("the 3D Model ribbon is expanded and docked at the top")]
#[given("the 3D Model ribbon shows compact group buttons")]
#[given("the Create and Modify panels are visible, with Create before Modify")]
#[given("the Find and Tutorials panels are both visible")]
#[given("the Layout panel is hidden")]
#[given("the Modify additional command area is open")]
#[given("the Modify additional command area is open and pinned")]
#[given("the Modify additional command area is open and unpinned")]
#[given("the Modify group is visible")]
#[given("the Modify panel is visible and Parameters is hidden")]
#[given("the Modify panel is visible with its additional command area open and unpinned")]
#[given("the Modify panel is visible with its additional commands expanded and pinned")]
#[given("the Parameters group button is visible")]
#[given("the Parameters panel is hidden")]
#[given("the Parameters panel is visible")]
#[given("the Primitives panel is hidden")]
#[given("the Primitives panel is hidden and the Modify panel is visible")]
#[given("the Sketch tab is active")]
#[given("the Team Web panel is visible")]
#[given("the Tools panel selector is open")]
#[given("the Tutorials panel is visible")]
#[given("the Tutorials panel is visible after Team Web")]
#[given("the View ribbon is expanded with Visibility, Appearance, Windows and Navigate visible")]
#[given("the direct panel selector is open")]
#[given("the direct panel visibility list is open")]
#[given("the expanded 3D Model ribbon is docked at the top")]
#[given("the expanded 3D Model ribbon shows the Modify panel")]
#[given("the first part is active with the 3D Model ribbon expanded")]
#[given("the floating 3D Model ribbon shows the Modify group")]
#[given("the full 3D Model ribbon displays the Modify panel")]
#[given("the full 3D Model ribbon is at the top")]
#[given("the full 3D Model ribbon is docked at the top")]
#[given("the full 3D Model ribbon shows the Modify panel")]
#[given("the full Manage ribbon is active")]
#[given("the full Sketch ribbon displays the Pattern panel")]
#[given("the full Sketch ribbon displays the Pattern panel and the Finish action")]
#[given("the full Tools ribbon and its panel selector are open")]
#[given("the full top-docked 3D Model ribbon is visible")]
#[given("the part is active with the full Tools ribbon visible")]
#[given("the ribbon panel selector is open")]
#[given("the top-docked ribbon is minimized to tabs with 3D Model active")]
fn make_ribbon(world: &mut BddWorld, step: &Step) {
    super::setup::establish_step(world, step);
}

/// The recorded session of these two scenarios had Tutorials on the Tools ribbon (FUNCTIONAL.md of
/// the feature). A new installation hides that panel, thus the user must show it first.
#[given("the Find panel is visible")]
#[given("the full Tools ribbon is active")]
fn make_recorded_tools_ribbon(world: &mut BddWorld, step: &Step) {
    super::setup::establish_step(world, step);
    let recorded = vec![Claim::Tab("Tools", true), Claim::Panel("Tutorials", true)];
    super::setup::establish_claims(world, recorded);
}

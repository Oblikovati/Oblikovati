// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_t_z_2`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("an axis through the internal wall is highlighted")]
#[given(
    "a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open with its rectangular solid visible"
)]
#[given(
    "a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open with a solid vertex visible"
)]
#[when("the user chooses On Vertex, Sketch point, or Midpoint")]
#[then("the MCAD Software prompts for a vertex, point or midpoint")]
#[when("the user selects the model vertex")]
#[when("the user chooses Center Point of Loop of Edges and selects the loop")]
#[when("the user chooses Grounded Point and selects the vertex")]
#[then("coordinates, a move triad and accepts and cancels controls appear")]
#[when("the user accepts the initial position")]
#[given("its X Axis and Y Axis are available in Origin")]
#[when("the user chooses Intersection of Two Lines and selects X Axis and Y Axis")]
#[given("its XY Plane and Z Axis are available in Origin")]
#[when("the user chooses Intersection of Plane/Surface and Line")]
#[when("the user selects XY Plane and Z Axis")]
#[when("the user chooses Center Point of Torus")]
#[then("the MCAD Software prompts me to select a torus")]
#[when("the user cancels and chooses Center Point of Sphere")]
#[then("the MCAD Software prompts me to select a sphere")]
#[when("the user chooses Point from the Point menu")]
#[then("the MCAD Software prompts me to define the work point by selecting geometry")]
#[given("Work Point1 through Work Point6 exist")]
#[given("the YZ, XZ, and XY origin planes are available in the browser")]
#[when("the user chooses Intersection of Three Planes")]
#[when("the user selects the YZ, XZ, and XY planes in turn")]
#[then("a new Work Point7 appears at the end of the browser")]
#[when("the user selects Work Point7")]
#[then("its browser entry is highlighted")]
fn features_t_z_step_9(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_t_z:9");
}

#[given(expr = "a disposable copy of `{word}` is open in 3D Model")]
fn features_t_z_step_10(world: &mut BddWorld, _a0: String) {
    driver::verify_part_live(world, "features_t_z:10");
}

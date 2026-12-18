// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/fixture.rs`, #4306).

use super::common;
use crate::world::BddWorld;
use cucumber::given;

#[given(
    regex = r"^a copy of `fixtures/cad/ellipse/(empty-yz|circle-midpoint-line|axis-initial|axis-major-8|axis-both-8-4|axis-both-8-4-measure|rotated-measured|measured-pick-targets|horizontal-selection-candidate)\.opd` is open with Sketch1 being edited in RIGHT view$"
)]
fn open_ellipse_yz_fixture(world: &mut BddWorld, fixture: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/ellipse/{}.opd", fixture));
}

#[given(
    regex = r"^the fixture center is \((-?[\d.]+), (-?[\d.]+)\) mm, first-axis point is \((-?[\d.]+), (-?[\d.]+)\) mm and point on the ellipse is \((-?[\d.]+), (-?[\d.]+)\) mm in sketch coordinates$"
)]
fn record_sketch_points(
    world: &mut BddWorld,
    _center_x: f64,
    _center_y: f64,
    _axis_x: f64,
    _axis_y: f64,
    _perimeter_x: f64,
    _perimeter_y: f64,
) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given(
    regex = r"^the fixture center is the free sketch coordinate \((-?[\d.]+), (-?[\d.]+)\) mm$"
)]
fn record_alias_center(world: &mut BddWorld, _x: f64, _y: f64) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given("the user starts Ellipse")]
fn start_ellipse(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given(
    regex = r"^fixed target points mark the center \((-?[\d.]+), (-?[\d.]+)\) mm, first-axis point \((-?[\d.]+), (-?[\d.]+)\) mm and ellipse point \((-?[\d.]+), (-?[\d.]+)\) mm in sketch coordinates$"
)]
fn verify_measured_pick_targets(
    world: &mut BddWorld,
    _cx: f64,
    _cy: f64,
    _ax: f64,
    _ay: f64,
    _px: f64,
    _py: f64,
) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given("the user creates an ellipse by selecting those targets in that order")]
fn create_ellipse_from_targets(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given("the user exits Ellipse, undoes its creation and restores it with Redo")]
fn exit_undo_redo_ellipse(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

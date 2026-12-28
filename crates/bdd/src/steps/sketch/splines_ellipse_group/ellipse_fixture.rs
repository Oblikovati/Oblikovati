// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/fixture.rs`, #4306).

use super::super::dimensions_group::round_tool;
use super::common;
use super::ellipse_draw;
use crate::world::BddWorld;
use cucumber::given;

#[given(
    regex = r"^a copy of `fixtures/cad/ellipse/(empty-yz|circle-midpoint-line|axis-initial|axis-major-8|axis-both-8-4|axis-both-8-4-measure|rotated-measured|measured-pick-targets|horizontal-selection-candidate)\.opd` is open with Sketch1 being edited in RIGHT view$"
)]
fn open_ellipse_yz_fixture(world: &mut BddWorld, fixture: String) {
    open(world, &fixture);
}

/// Open a fixture of the feature; its name tells the size of its ellipse.
pub(in crate::steps::sketch) fn open(world: &mut BddWorld, fixture: &str) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/ellipse/{fixture}.opd"));
    super::super::primitives_group::rect_shape::note_lines(world);
    let kv = &mut world.sketch.kv;
    kv.insert(ellipse_draw::FIXTURE.into(), fixture.to_owned());
}

#[given(
    regex = r"^the fixture center is \((-?[\d.]+), (-?[\d.]+)\) mm, first-axis point is \((-?[\d.]+), (-?[\d.]+)\) mm and point on the ellipse is \((-?[\d.]+), (-?[\d.]+)\) mm in sketch coordinates$"
)]
fn record_sketch_points(
    world: &mut BddWorld,
    center_x: f64,
    center_y: f64,
    axis_x: f64,
    axis_y: f64,
    perimeter_x: f64,
    perimeter_y: f64,
) {
    // The step names where the user will pick; it does not create geometry.
    record_target(world, "ellipse.center_mm", [center_x, center_y]);
    record_target(world, "ellipse.axis_mm", [axis_x, axis_y]);
    record_target(world, "ellipse.perimeter_mm", [perimeter_x, perimeter_y]);
}

fn record_target(world: &mut BddWorld, key: &str, mm: [f64; 2]) {
    world
        .sketch
        .kv
        .insert(key.to_owned(), format!("{},{}", mm[0], mm[1]));
}

#[given(
    regex = r"^the fixture center is the free sketch coordinate \((-?[\d.]+), (-?[\d.]+)\) mm$"
)]
fn record_alias_center(world: &mut BddWorld, x: f64, y: f64) {
    record_target(world, "ellipse.center_mm", [x, y]);
}

#[given("the user starts Ellipse")]
fn start_ellipse(world: &mut BddWorld) {
    ellipse_draw::start(world);
}

#[given(
    regex = r"^fixed target points mark the center \((-?[\d.]+), (-?[\d.]+)\) mm, first-axis point \((-?[\d.]+), (-?[\d.]+)\) mm and ellipse point \((-?[\d.]+), (-?[\d.]+)\) mm in sketch coordinates$"
)]
fn verify_measured_pick_targets(
    world: &mut BddWorld,
    cx: f64,
    cy: f64,
    ax: f64,
    ay: f64,
    px: f64,
    py: f64,
) {
    for (key, mm) in [
        ("ellipse.center_mm", [cx, cy]),
        ("ellipse.axis_mm", [ax, ay]),
        ("ellipse.perimeter_mm", [px, py]),
    ] {
        common::assert_point_at_mm(world, mm);
        record_target(world, key, mm);
    }
}

#[given("the user creates an ellipse by selecting those targets in that order")]
fn create_ellipse_from_targets(world: &mut BddWorld) {
    ellipse_draw::draw(world, 3);
    ellipse_draw::added(world, 1);
}

#[given("the user exits Ellipse, undoes its creation and restores it with Redo")]
fn exit_undo_redo_ellipse(world: &mut BddWorld) {
    round_tool::leave(world);
    common::undo_step(world);
    ellipse_draw::added(world, 0);
    common::redo_step(world);
    ellipse_draw::added(world, 1);
}

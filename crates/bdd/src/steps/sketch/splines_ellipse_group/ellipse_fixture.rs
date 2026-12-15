// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/fixture.rs`, #4306).

use crate::{
    steps::sketch::helpers::{set_flag, set_kv},
    world::BddWorld,
};
use cucumber::given;
#[given(
    regex = r"^a copy of `fixtures/cad/ellipse/(empty-yz|circle-midpoint-line|axis-initial|axis-major-8|axis-both-8-4|axis-both-8-4-measure|rotated-measured|measured-pick-targets|horizontal-selection-candidate)\.opd` is open with Sketch1 being edited in RIGHT view$"
)]
fn open_ellipse_yz_fixture(world: &mut BddWorld, fixture: String) {
    set_kv(
        world,
        "seg.ellipse.fixture.open_ellipse_yz_fixture.fixture",
        fixture,
    );
    set_flag(world, "seg.ellipse.fixture.open_ellipse_yz_fixture", true);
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
    set_kv(
        world,
        "seg.ellipse.fixture.record_sketch_points.center_x",
        format!("{center_x}"),
    );
    set_kv(
        world,
        "seg.ellipse.fixture.record_sketch_points.center_y",
        format!("{center_y}"),
    );
    set_kv(
        world,
        "seg.ellipse.fixture.record_sketch_points.axis_x",
        format!("{axis_x}"),
    );
    set_kv(
        world,
        "seg.ellipse.fixture.record_sketch_points.axis_y",
        format!("{axis_y}"),
    );
    set_kv(
        world,
        "seg.ellipse.fixture.record_sketch_points.perimeter_x",
        format!("{perimeter_x}"),
    );
    set_kv(
        world,
        "seg.ellipse.fixture.record_sketch_points.perimeter_y",
        format!("{perimeter_y}"),
    );
    set_flag(world, "seg.ellipse.fixture.record_sketch_points", true);
}

#[given(
    regex = r"^the fixture center is the free sketch coordinate \((-?[\d.]+), (-?[\d.]+)\) mm$"
)]
fn record_alias_center(world: &mut BddWorld, x: f64, y: f64) {
    set_kv(
        world,
        "seg.ellipse.fixture.record_alias_center.x",
        format!("{x}"),
    );
    set_kv(
        world,
        "seg.ellipse.fixture.record_alias_center.y",
        format!("{y}"),
    );
    set_flag(world, "seg.ellipse.fixture.record_alias_center", true);
}

#[given("the user starts Ellipse")]
fn start_ellipse(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.fixture.start_ellipse", true);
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
    set_kv(
        world,
        "seg.ellipse.fixture.verify_measured_pick_targets.cx",
        format!("{cx}"),
    );
    set_kv(
        world,
        "seg.ellipse.fixture.verify_measured_pick_targets.cy",
        format!("{cy}"),
    );
    set_kv(
        world,
        "seg.ellipse.fixture.verify_measured_pick_targets.ax",
        format!("{ax}"),
    );
    set_kv(
        world,
        "seg.ellipse.fixture.verify_measured_pick_targets.ay",
        format!("{ay}"),
    );
    set_kv(
        world,
        "seg.ellipse.fixture.verify_measured_pick_targets.px",
        format!("{px}"),
    );
    set_kv(
        world,
        "seg.ellipse.fixture.verify_measured_pick_targets.py",
        format!("{py}"),
    );
    set_flag(
        world,
        "seg.ellipse.fixture.verify_measured_pick_targets",
        true,
    );
}

#[given("the user creates an ellipse by selecting those targets in that order")]
fn create_ellipse_from_targets(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.fixture.create_ellipse_from_targets",
        true,
    );
}

#[given("the user exits Ellipse, undoes its creation and restores it with Redo")]
fn exit_undo_redo_ellipse(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.fixture.exit_undo_redo_ellipse", true);
}

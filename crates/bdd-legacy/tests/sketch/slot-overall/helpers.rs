// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for `features/sketch/slot-overall` BDD scenarios.
use super::super::ApplicationWorld;
use super::slot_center_to_center_helpers as c2c;
use cucumber::given;
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) const START_POINT: [i32; 2] = [800, 520];
pub(super) const END_POINT: [i32; 2] = [980, 440];
pub(super) const WIDTH_POINT: [i32; 2] = [1010, 520];
pub(super) const CLEAR_POINTER: [i32; 2] = [1200, 760];

pub(super) fn sync_baseline(world: &mut ApplicationWorld) {
    c2c::record_baseline(world);
}

pub(super) fn start_overall_slot(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Slot", "Overall Slot");
    world.pump(Vec::new());
    world.expect_status("Select start point");
}

pub(super) fn type_digits_separately(world: &mut ApplicationWorld, text: &str) {
    c2c::type_digits_separately(world, text);
}

pub(super) fn press_enter(world: &mut ApplicationWorld) {
    c2c::press_enter(world);
}

pub(super) fn press_tab(world: &mut ApplicationWorld) {
    c2c::press_tab(world);
}

pub(super) fn press_ctrl_a(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
}

pub(super) fn create_numeric_overall_slot(
    world: &mut ApplicationWorld,
    length: &str,
    angle: &str,
    width: &str,
) {
    sync_baseline(world);
    start_overall_slot(world);
    world.sketch_click(START_POINT);
    world.expect_status("Select end point");
    type_digits_separately(world, length);
    press_tab(world);
    type_digits_separately(world, angle);
    press_enter(world);
    world.expect_status("Select point on slot");
    type_digits_separately(world, width);
    press_enter(world);
    world.expect_status("Select start point");
}

pub(super) fn arc_point_pixel(
    world: &mut ApplicationWorld,
    arc_index: usize,
    fraction: f64,
) -> [i32; 2] {
    c2c::arc_point_pixel(world, arc_index, fraction)
}

pub(super) fn frame_for_curve_pick(world: &mut ApplicationWorld, px_per_mm: f64) {
    c2c::frame_for_curve_pick(world, px_per_mm);
}

pub(super) fn latest_cap_diameter_mm(world: &mut ApplicationWorld) -> f64 {
    c2c::latest_cap_diameter_mm(world)
}

pub(super) fn slot_overall_length_mm(world: &mut ApplicationWorld) -> f64 {
    let geom = world.edited_geometry();
    let arcs = geom.arcs();
    assert!(arcs.len() >= 2, "expected at least 2 slot cap arcs");
    let a0 = &arcs[arcs.len() - 2];
    let a1 = &arcs[arcs.len() - 1];
    let c0 = geom.point(a0.center).expect("arc0 center").position;
    let c1 = geom.point(a1.center).expect("arc1 center").position;
    let s0 = geom.point(a0.start).expect("arc0 start").position;
    let r = (s0[0] - c0[0]).hypot(s0[1] - c0[1]);
    let center_dist = (c1[0] - c0[0]).hypot(c1[1] - c0[1]);
    (center_dist + 2.0 * r) * 10.0
}

pub(super) fn assert_slot_present(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert!(
        geom.lines().len() >= 3 && geom.arcs().len() >= 2,
        "expected slot lines + caps, got lines={} arcs={}",
        geom.lines().len(),
        geom.arcs().len()
    );
}

pub(super) fn assert_no_slot_present(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert!(
        geom.lines().is_empty() && geom.arcs().is_empty(),
        "expected no retained slot, got lines={} arcs={}",
        geom.lines().len(),
        geom.arcs().len()
    );
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-overall/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_overall_fixture(
    world: &mut ApplicationWorld,
    fixture: String,
    right: String,
) {
    c2c::open_slot_fixture(world, &fixture, !right.is_empty());
}

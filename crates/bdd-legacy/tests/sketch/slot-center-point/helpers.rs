// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for `features/sketch/slot-center-point` BDD scenarios.
use super::super::ApplicationWorld;
use super::slot_center_to_center_helpers as c2c;
use crate::work_sketch::HeadSketchWork;
use cucumber::given;
use oblikovati_model::sketch::PlanarConstraint;
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) const CENTER_POINT: [i32; 2] = [800, 520];
pub(super) const SECOND_POINT: [i32; 2] = [940, 460];
pub(super) const WIDTH_POINT: [i32; 2] = [970, 530];
pub(super) const CLEAR_POINTER: [i32; 2] = [1200, 760];

pub(super) fn sync_baseline(world: &mut ApplicationWorld) {
    c2c::record_baseline(world);
}

pub(super) fn start_center_point_slot(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Slot", "Center Point Slot");
    world.pump(Vec::new());
    world.expect_status("Select center");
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

pub(super) fn create_numeric_center_point_slot(
    world: &mut ApplicationWorld,
    length: &str,
    angle: &str,
    width: &str,
) {
    sync_baseline(world);
    start_center_point_slot(world);
    world.sketch_click(CENTER_POINT);
    world.expect_status("Select second point");
    type_digits_separately(world, length);
    press_tab(world);
    type_digits_separately(world, angle);
    press_enter(world);
    world.expect_status("Select point on slot");
    type_digits_separately(world, width);
    press_enter(world);
    world.expect_status("Select center");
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

pub(super) fn slot_center_distance_mm(world: &mut ApplicationWorld) -> f64 {
    let geom = world.edited_geometry();
    let arcs = geom.arcs();
    assert!(arcs.len() >= 2, "expected at least 2 slot cap arcs");
    let a0 = &arcs[arcs.len() - 2];
    let a1 = &arcs[arcs.len() - 1];
    let c0 = geom.point(a0.center).expect("arc0 center").position;
    let c1 = geom.point(a1.center).expect("arc1 center").position;
    (c1[0] - c0[0]).hypot(c1[1] - c0[1]) * 10.0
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

pub(super) fn open_slot_dimension(world: &mut ApplicationWorld, is_width: bool, label: &str) {
    let target_constraint = {
        let geom = world.edited_geometry();
        geom.dimensional_constraints()
            .find(|(c, _)| {
                if is_width {
                    matches!(
                        c.relation,
                        PlanarConstraint::Diameter { .. } | PlanarConstraint::Radius { .. }
                    )
                } else {
                    matches!(c.relation, PlanarConstraint::Distance { .. })
                }
            })
            .map(|(c, _)| c.id.0)
    };
    if let Some(constraint_id) = target_constraint {
        world.pump(Vec::new());
        if let Ok(annotations) = world.app().owner.sketch_dimension_annotations()
            && let Some(ann) = annotations.labels.into_iter().find(|ann| {
                ann.edit
                    .as_ref()
                    .is_some_and(|e| e.constraint == constraint_id)
            })
        {
            let expected = world.sketch_pixel_of(ann.position);
            let at = world
                .frame
                .runs
                .iter()
                .filter(|r| super::super::diagnostics::annotation_run_matches(&r.text, label))
                .min_by_key(|r| {
                    let c = super::super::diagnostics::pointer_pixels(r.center());
                    let dx = (c[0] - expected[0]) as i64;
                    let dy = (c[1] - expected[1]) as i64;
                    dx * dx + dy * dy
                })
                .map(|r| super::super::diagnostics::pointer_pixels(r.center()))
                .unwrap_or(expected);
            world.double_click(at);
            world.pump(Vec::new());
            return;
        }
    }
    world.open_dimension_label(label);
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-center-point/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_center_point_fixture(
    world: &mut ApplicationWorld,
    fixture: String,
    right: String,
) {
    c2c::open_slot_fixture(world, &fixture, !right.is_empty());
}

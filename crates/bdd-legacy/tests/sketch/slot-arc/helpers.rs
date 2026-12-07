// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for `features/sketch/slot-arc` BDD scenarios.
use super::super::super::ApplicationWorld;
use super::super::slot_center_to_center_helpers as c2c;
use crate::work_sketch::HeadSketchWork;
use cucumber::given;
use oblikovati_model::sketch::{PlanarConstraint, SketchEntityId};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) const START_PT: [i32; 2] = [740, 500];
pub(super) const END_PT: [i32; 2] = [940, 500];
pub(super) const UPPER_CURVE_PT: [i32; 2] = [840, 420];
pub(super) const LOWER_CURVE_PT: [i32; 2] = [840, 580];
pub(super) const WIDTH_PT: [i32; 2] = [840, 385];
pub(super) const CLEAR_POINTER: [i32; 2] = [1200, 760];

pub(super) fn sync_baseline(world: &mut ApplicationWorld) {
    c2c::record_baseline(world);
}

pub(super) fn start_arc_slot(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Slot", "Three Point Arc Slot");
    world.pump(Vec::new());
    world.expect_status("Select start of center arc");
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

pub(super) fn start_numeric_to_width_stage(world: &mut ApplicationWorld) {
    sync_baseline(world);
    start_arc_slot(world);
    world.sketch_click(START_PT);
    world.expect_status("Select end of center arc");
    type_digits_separately(world, "6");
    press_tab(world);
    type_digits_separately(world, "90");
    press_enter(world);
    world.expect_status("Select point on center arc");
    type_digits_separately(world, "4");
    press_enter(world);
    world.expect_status("Select point on slot");
}

pub(super) fn arc_point_pixel(
    world: &mut ApplicationWorld,
    arc_index: usize,
    fraction: f64,
) -> [i32; 2] {
    c2c::arc_point_pixel(world, arc_index, fraction)
}

pub(super) fn frame_for_curve_pick(world: &mut ApplicationWorld, px_per_mm: f64) {
    use oblikovati_automation::PartViewDisplayAccess;
    let center_3d = world.app().owner.active_sketch_edit().and_then(|edit| {
        let geom = world.edited_geometry();
        let arcs: Vec<_> = geom
            .arcs()
            .iter()
            .filter(|a| !geom.is_construction(a.id).unwrap_or(false))
            .collect();
        if arcs.len() < 4 {
            return None;
        }
        let mut sx = 0.0;
        let mut sy = 0.0;
        let mut count = 0.0;
        for a in arcs.iter().rev().take(4) {
            for pt_id in [a.start, a.end] {
                if let Ok(p) = geom.point(pt_id) {
                    sx += p.position[0];
                    sy += p.position[1];
                    count += 1.0;
                }
            }
        }
        if count > 0.0 {
            edit.plane.to_model([sx / count, sy / count]).ok()
        } else {
            None
        }
    });
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    if let Ok(mut camera) = display.camera() {
        let width_cm = (1440.0 / px_per_mm) / 10.0;
        camera.scale = width_cm.max(0.05);
        if let Some([tx, ty, tz]) = center_3d {
            let ox = camera.eye.x - camera.target.x;
            let oy = camera.eye.y - camera.target.y;
            let oz = camera.eye.z - camera.target.z;
            camera.target = oblikovati_api::types::Point {
                x: tx,
                y: ty,
                z: tz,
            };
            camera.eye = oblikovati_api::types::Point {
                x: tx + ox,
                y: ty + oy,
                z: tz + oz,
            };
        }
        let _ = display.apply(&camera);
    }
    world.pump(Vec::new());
}

/// Center the camera on a specific 2D sketch point at `px_per_mm`.
pub(super) fn frame_point_for_pick(world: &mut ApplicationWorld, pt: [f64; 2], px_per_mm: f64) {
    use oblikovati_automation::PartViewDisplayAccess;
    let target = world
        .app()
        .owner
        .active_sketch_edit()
        .and_then(|edit| edit.plane.to_model(pt).ok());
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    if let Ok(mut camera) = display.camera() {
        let width_cm = (1440.0 / px_per_mm) / 10.0;
        camera.scale = width_cm.max(0.05);
        if let Some([tx, ty, tz]) = target {
            let ox = camera.eye.x - camera.target.x;
            let oy = camera.eye.y - camera.target.y;
            let oz = camera.eye.z - camera.target.z;
            camera.target = oblikovati_api::types::Point {
                x: tx,
                y: ty,
                z: tz,
            };
            camera.eye = oblikovati_api::types::Point {
                x: tx + ox,
                y: ty + oy,
                z: tz + oz,
            };
        }
        let _ = display.apply(&camera);
    }
    world.pump(Vec::new());
}

/// Set the camera scale so that `px_per_mm` is exact for the current window's projection.
pub(super) fn set_exact_px_per_mm(world: &mut ApplicationWorld, target_px_per_mm: f64) {
    use crate::HeadWindow;
    use oblikovati_automation::PartViewDisplayAccess;
    let Some(plane) = world.app().owner.active_sketch_edit().map(|e| e.plane) else {
        return;
    };
    let (Ok(Some(p0)), Ok(Some(p1))) = (
        world.app().window.sketch_point([449, 450], plane),
        world.app().window.sketch_point([1051, 450], plane),
    ) else {
        return;
    };
    let span_mm = (p1[0] - p0[0]).hypot(p1[1] - p0[1]) * 10.0;
    let cur_px_per_mm = 602.0 / span_mm;
    if cur_px_per_mm > 0.0 {
        let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
        if let Ok(mut camera) = display.camera() {
            camera.scale *= cur_px_per_mm / target_px_per_mm;
            let _ = display.apply(&camera);
        }
        world.pump(Vec::new());
    }
}

/// Classify the most recent 4 non-construction slot arcs into `(outer, inner, cap0, cap1)`.
pub(super) fn latest_arc_slot_indices(
    world: &mut ApplicationWorld,
) -> (usize, usize, usize, usize) {
    let geom = world.edited_geometry();
    let arcs = geom.arcs();
    let mut non_const: Vec<(usize, SketchEntityId, f64)> = arcs
        .iter()
        .enumerate()
        .filter(|(_, a)| !geom.is_construction(a.id).unwrap_or(false))
        .map(|(idx, a)| {
            let c = geom.point(a.center).expect("center").position;
            let s = geom.point(a.start).expect("start").position;
            (idx, a.center, (s[0] - c[0]).hypot(s[1] - c[1]))
        })
        .collect();
    assert!(
        non_const.len() >= 4,
        "expected at least 4 boundary arcs, got {}",
        non_const.len()
    );
    let tail = non_const.split_off(non_const.len() - 4);
    // Find the two concentric arcs (sharing the same center point id or identical center coords).
    let mut sides = None;
    for i in 0..4 {
        for j in (i + 1)..4 {
            let ci = geom.point(tail[i].1).expect("ci").position;
            let cj = geom.point(tail[j].1).expect("cj").position;
            if tail[i].1 == tail[j].1 || (ci[0] - cj[0]).hypot(ci[1] - cj[1]) < 1e-4 {
                sides = Some((i, j));
                break;
            }
        }
        if sides.is_some() {
            break;
        }
    }
    let (si, sj) = sides.expect("expected 2 concentric side arcs in arc slot");
    let (outer_i, inner_i) = if tail[si].2 >= tail[sj].2 {
        (si, sj)
    } else {
        (sj, si)
    };
    let caps: Vec<usize> = (0..4)
        .filter(|&k| k != outer_i && k != inner_i)
        .map(|k| tail[k].0)
        .collect();
    (tail[outer_i].0, tail[inner_i].0, caps[0], caps[1])
}

pub(super) fn latest_width_mm(world: &mut ApplicationWorld) -> f64 {
    let (outer, inner, _, _) = latest_arc_slot_indices(world);
    let geom = world.edited_geometry();
    let radius = |idx: usize| {
        let a = &geom.arcs()[idx];
        let c = geom.point(a.center).expect("c").position;
        let s = geom.point(a.start).expect("s").position;
        (s[0] - c[0]).hypot(s[1] - c[1]) * 10.0
    };
    (radius(outer) - radius(inner)).abs()
}

pub(super) fn assert_arc_slot_present(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let boundary = geom
        .arcs()
        .iter()
        .filter(|a| !geom.is_construction(a.id).unwrap_or(false))
        .count();
    let construction = geom
        .arcs()
        .iter()
        .filter(|a| geom.is_construction(a.id).unwrap_or(false))
        .count();
    assert!(
        boundary >= 4 && construction >= 1,
        "expected >=4 boundary arcs and >=1 construction center arc, got boundary={boundary} construction={construction}"
    );
}

pub(super) fn assert_no_new_arc_slot(world: &mut ApplicationWorld) {
    let baseline = c2c::CTX.with(|slot| slot.borrow().baseline_arcs);
    let current = world.edited_geometry().arcs().len();
    assert_eq!(
        current, baseline,
        "expected no retained arc slot, got arcs={current} vs baseline={baseline}"
    );
}

pub(super) fn open_width_dimension(world: &mut ApplicationWorld, label: &str) {
    frame_for_curve_pick(world, 35.0);
    if !world.status_text().contains("Selectgeometry") {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let target_constraint = {
        let geom = world.edited_geometry();
        geom.dimensional_constraints()
            .find(|(c, _)| matches!(c.relation, PlanarConstraint::Diameter { .. }))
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
                .filter(|r| {
                    super::super::super::diagnostics::annotation_run_matches(&r.text, label)
                })
                .min_by_key(|r| {
                    let c = super::super::super::diagnostics::pointer_pixels(r.center());
                    let dx = (c[0] - expected[0]) as i64;
                    let dy = (c[1] - expected[1]) as i64;
                    dx * dx + dy * dy
                })
                .map(|r| super::super::super::diagnostics::pointer_pixels(r.center()))
                .unwrap_or(expected);
            world.sketch_click(at);
            world.pump(Vec::new());
            return;
        }
    }
    world.open_dimension_label(label);
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-arc/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_arc_fixture(world: &mut ApplicationWorld, fixture: String, right: String) {
    c2c::open_slot_fixture(world, &fixture, !right.is_empty());
}

#[given(
    regex = r"^`(fixtures/cad/slot-arc/[^`]+\.opd)` is open with Sketch1 being edited( in (?:RIGHT|FRONT) view)?$"
)]
fn open_readonly_slot_arc_fixture(world: &mut ApplicationWorld, fixture: String, view: String) {
    c2c::open_slot_fixture(world, &fixture, view.contains("RIGHT"));
}

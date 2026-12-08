// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for `features/sketch/slot-center-point-arc` BDD scenarios.
use super::super::super::ApplicationWorld;
use super::super::slot_center_to_center_helpers as c2c;
use crate::work_sketch::HeadSketchWork;
use cucumber::given;
use oblikovati_model::sketch::{PlanarConstraint, SketchArc2D};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) const CENTER_PX: [i32; 2] = [800, 520];
pub(super) const START_PX: [i32; 2] = [920, 520];
pub(super) const END_PX: [i32; 2] = [800, 400];
pub(super) const WIDTH_PX: [i32; 2] = [950, 520];
pub(super) const CANVAS_EMPTY_PX: [i32; 2] = [800, 520];
pub(super) const CLEAR_PX: [i32; 2] = [1250, 760];
pub(super) const RECORDED_CENTER_MM: [f64; 2] = [5.079, 9.113];
pub(super) const CENTER_10_10_MM: [f64; 2] = [10.0, 10.0];
pub(super) const START_20_10_MM: [f64; 2] = [20.0, 10.0];
pub(super) const END_10_20_MM: [f64; 2] = [10.0, 20.0];

#[derive(Clone, Copy)]
pub(super) enum ArcSlotDimKind {
    Width,
    Sweep,
}

pub(super) struct ArcSlotCurves {
    pub outer: SketchArc2D,
    pub inner: Option<SketchArc2D>,
    pub caps: Vec<SketchArc2D>,
    pub center_arc: SketchArc2D,
}

pub(super) fn sync_baseline(world: &mut ApplicationWorld) {
    c2c::record_baseline(world);
}

pub(super) fn assert_baseline_retained(world: &mut ApplicationWorld) {
    let expected = c2c::CTX.with(|slot| slot.borrow().baseline_dof);
    let actual = world.dimensions_needed();
    assert_eq!(
        actual, expected,
        "expected baseline DOF {expected}, got {actual}"
    );
}

pub(super) fn start_center_point_arc_slot(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Slot", "Center Point Arc Slot");
    world.pump(Vec::new());
    world.expect_status("Select center of center arc");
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

pub(super) fn click_mm(world: &mut ApplicationWorld, point_mm: [f64; 2]) {
    let px = world.sketch_pixel_of([point_mm[0] / 10.0, point_mm[1] / 10.0]);
    world.sketch_click(px);
    world.pump(Vec::new());
}

pub(super) fn click_center_start_end_mm(
    world: &mut ApplicationWorld,
    center_mm: [f64; 2],
    start_mm: [f64; 2],
    end_mm: [f64; 2],
) {
    click_mm(world, center_mm);
    world.expect_status("Select start point of center arc");
    click_mm(world, start_mm);
    world.expect_status("Select end point of center arc");
    click_mm(world, end_mm);
    world.expect_status("Select point on slot");
}

pub(super) fn create_arc_slot_mm_typed_width(
    world: &mut ApplicationWorld,
    center_mm: [f64; 2],
    start_mm: [f64; 2],
    end_mm: [f64; 2],
    width: &str,
) {
    sync_baseline(world);
    start_center_point_arc_slot(world);
    click_center_start_end_mm(world, center_mm, start_mm, end_mm);
    type_digits_separately(world, width);
    press_enter(world);
    world.expect_status("Select center of center arc");
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

pub(super) fn reach_width_stage_numeric(
    world: &mut ApplicationWorld,
    center_mm: Option<[f64; 2]>,
    radius: &str,
    start_dir: &str,
    sweep: &str,
) {
    sync_baseline(world);
    start_center_point_arc_slot(world);
    if let Some([x_mm, y_mm]) = center_mm {
        if super::super::super::diagnostics::window_geometry("Precise Input").is_none() {
            world.open_precise_input();
        }
        world.precise_point([x_mm, y_mm]);
        world.pump(Vec::new());
        world.close_precise_input();
        world.hover(CANVAS_EMPTY_PX);
        world.pump(Vec::new());
    } else {
        world.sketch_click(CANVAS_EMPTY_PX);
        world.pump(Vec::new());
    }
    world.expect_status("Select start point of center arc");
    type_digits_separately(world, radius);
    press_tab(world);
    type_digits_separately(world, start_dir);
    press_enter(world);
    world.expect_status("Select end point of center arc");
    type_digits_separately(world, sweep);
    press_enter(world);
    world.expect_status("Select point on slot");
}

pub(super) fn create_numeric_arc_slot(
    world: &mut ApplicationWorld,
    center_mm: Option<[f64; 2]>,
    radius: &str,
    start_dir: &str,
    sweep: &str,
    width: &str,
) {
    reach_width_stage_numeric(world, center_mm, radius, start_dir, sweep);
    type_digits_separately(world, width);
    press_enter(world);
    world.expect_status("Select center of center arc");
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

pub(super) fn latest_arc_slot(world: &mut ApplicationWorld) -> ArcSlotCurves {
    let geom = world.edited_geometry();
    let arcs = geom.arcs();
    let center_arc = *arcs
        .iter()
        .rev()
        .find(|a| geom.is_construction(a.id).unwrap_or(false))
        .expect("expected construction center arc");
    let center_pos = geom
        .point(center_arc.center)
        .expect("center point")
        .position;
    let mut concentric = Vec::new();
    let mut caps = Vec::new();
    for arc in arcs.iter().rev() {
        if arc.id == center_arc.id || geom.is_construction(arc.id).unwrap_or(false) {
            continue;
        }
        let pos = geom.point(arc.center).expect("arc center").position;
        let same_center = (pos[0] - center_pos[0]).hypot(pos[1] - center_pos[1]) < 1e-4;
        if same_center {
            concentric.push(*arc);
        } else if caps.len() < 2 {
            caps.push(*arc);
        }
    }
    concentric.sort_by(|a, b| {
        let ra = {
            let p = geom.point(a.start).expect("start").position;
            (p[0] - center_pos[0]).hypot(p[1] - center_pos[1])
        };
        let rb = {
            let p = geom.point(b.start).expect("start").position;
            (p[0] - center_pos[0]).hypot(p[1] - center_pos[1])
        };
        rb.total_cmp(&ra)
    });
    let outer = *concentric.first().expect("expected outer side arc");
    let inner = concentric.get(1).copied();
    ArcSlotCurves {
        outer,
        inner,
        caps,
        center_arc,
    }
}

pub(super) fn arc_curve_pixel(
    world: &mut ApplicationWorld,
    arc: SketchArc2D,
    fraction: f64,
) -> [i32; 2] {
    let geom = world.edited_geometry();
    let c = geom.point(arc.center).expect("center").position;
    let s = geom.point(arc.start).expect("start").position;
    let e = geom.point(arc.end).expect("end").position;
    let r = (s[0] - c[0]).hypot(s[1] - c[1]);
    let from = (s[1] - c[1]).atan2(s[0] - c[0]);
    let to = (e[1] - c[1]).atan2(e[0] - c[0]);
    let sweep = if arc.counter_clockwise {
        (to - from).rem_euclid(std::f64::consts::TAU)
    } else {
        -(from - to).rem_euclid(std::f64::consts::TAU)
    };
    let angle = from + sweep * fraction;
    world.sketch_pixel_of([c[0] + r * angle.cos(), c[1] + r * angle.sin()])
}

pub(super) fn open_arc_slot_dimension(
    world: &mut ApplicationWorld,
    kind: ArcSlotDimKind,
    label: &str,
) {
    let target_constraint = {
        let geom = world.edited_geometry();
        geom.dimensional_constraints()
            .find(|(c, _)| match kind {
                ArcSlotDimKind::Width => {
                    matches!(c.relation, PlanarConstraint::Diameter { .. })
                }
                ArcSlotDimKind::Sweep => {
                    matches!(c.relation, PlanarConstraint::ArcSweep { .. })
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
            world.double_click(at);
            world.pump(Vec::new());
            return;
        }
    }
    world.open_dimension_label(label);
}

pub(super) fn frame_for_curve_pick(world: &mut ApplicationWorld, px_per_mm: f64) {
    c2c::frame_for_curve_pick(world, px_per_mm);
}

pub(super) fn open_measure(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/slot-center-point-arc/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_center_point_arc_fixture(
    world: &mut ApplicationWorld,
    fixture: String,
    right: String,
) {
    c2c::open_slot_fixture(world, &fixture, !right.is_empty());
}

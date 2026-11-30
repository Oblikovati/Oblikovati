// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for `features/sketch/slot-center-to-center` BDD scenarios.
use super::super::ApplicationWorld;
use cucumber::given;
use oblikovati_viewport::{ViewportEvent, ViewportPhysicalKey};
use std::cell::RefCell;

pub(super) const FIRST_CENTER: [i32; 2] = [800, 520];
pub(super) const SECOND_CENTER: [i32; 2] = [980, 440];
pub(super) const WIDTH_POINT: [i32; 2] = [1010, 520];
pub(super) const CLEAR_POINTER: [i32; 2] = [1200, 760];

#[derive(Default)]
pub(super) struct SlotTestContext {
    pub baseline_lines: usize,
    pub baseline_arcs: usize,
    pub baseline_dof: usize,
    pub before_edit_centerline: Option<[[f64; 2]; 2]>,
    pub before_edit_width: Option<f64>,
    pub last_width_label: Option<String>,
}

thread_local! {
    pub(super) static CTX: RefCell<SlotTestContext> = RefCell::new(SlotTestContext::default());
}

pub(super) fn reset_ctx() {
    CTX.with(|slot| *slot.borrow_mut() = SlotTestContext::default());
}

pub(super) fn open_slot_fixture(world: &mut ApplicationWorld, relative: &str, right_view: bool) {
    reset_ctx();
    let source = super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&dest, true)
        .unwrap_or_else(|err| panic!("open fixture {dest:?}: {err}"));
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(document)
            .expect("opened fixture session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == "Sketch1")
            .unwrap_or_else(|| panic!("expected Sketch1 in {relative}"))
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit Sketch1 in {relative}: {err}"));
    let _ = right_view;
    world.pump(vec![ViewportEvent::Focus(true)]);
    world.pump(Vec::new());
    let geom = world.edited_geometry();
    let dof = world.dimensions_needed();
    CTX.with(|slot| {
        let mut ctx = slot.borrow_mut();
        ctx.baseline_lines = geom.lines().len();
        ctx.baseline_arcs = geom.arcs().len();
        ctx.baseline_dof = dof;
    });
    world.remember_sketch_baseline();
}

pub(super) fn record_baseline(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let dof = world.dimensions_needed();
    CTX.with(|slot| {
        let mut ctx = slot.borrow_mut();
        ctx.baseline_lines = geom.lines().len();
        ctx.baseline_arcs = geom.arcs().len();
        ctx.baseline_dof = dof;
    });
}

pub(super) fn start_slot_tool(world: &mut ApplicationWorld) {
    world.click_text("Slot");
    world.pump(Vec::new());
    world.expect_status("Select start center point");
}

pub(super) fn frame_for_curve_pick(world: &mut ApplicationWorld, px_per_mm: f64) {
    use oblikovati_automation::PartViewDisplayAccess;
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    if let Ok(mut camera) = display.camera() {
        let width_cm = (1440.0 / px_per_mm) / 10.0;
        camera.scale = width_cm.max(0.05);
        let _ = display.apply(&camera);
    }
    world.pump(Vec::new());
}

pub(super) fn type_digits_separately(world: &mut ApplicationWorld, text: &str) {
    for ch in text.chars() {
        let s = ch.to_string();
        world.type_text(&s);
        world.pump(Vec::new());
    }
}

pub(super) fn press_enter(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

pub(super) fn press_tab(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
}

pub(super) fn create_oblique_slot_with_width(world: &mut ApplicationWorld, width: &str) {
    start_slot_tool(world);
    world.sketch_click(FIRST_CENTER);
    world.sketch_click(SECOND_CENTER);
    world.hover(WIDTH_POINT);
    type_digits_separately(world, width);
    press_enter(world);
    world.expect_status("Select start center point");
}

/// Return a pixel on the `arc_index`-th arc at parametric fraction `fraction` (0..1).
/// `0.5` is the exact midpoint; `0.2` is safely away from endpoints and midpoint snaps.
pub(super) fn arc_point_pixel(
    world: &mut ApplicationWorld,
    arc_index: usize,
    fraction: f64,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let arc = geometry
        .arcs()
        .get(arc_index)
        .unwrap_or_else(|| panic!("expected arc at index {arc_index}"));
    let center = geometry.point(arc.center).expect("arc center").position;
    let start = geometry.point(arc.start).expect("arc start").position;
    let end = geometry.point(arc.end).expect("arc end").position;
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
    let end_angle = (end[1] - center[1]).atan2(end[0] - center[0]);
    let mut sweep = end_angle - start_angle;
    if arc.counter_clockwise {
        while sweep <= 0.0 {
            sweep += std::f64::consts::TAU;
        }
    } else {
        while sweep >= 0.0 {
            sweep -= std::f64::consts::TAU;
        }
    }
    let angle = start_angle + sweep * fraction;
    let point = [
        center[0] + radius * angle.cos(),
        center[1] + radius * angle.sin(),
    ];
    world.sketch_pixel_of(point)
}

pub(super) fn slot_centerline_endpoints(world: &mut ApplicationWorld) -> Option<[[f64; 2]; 2]> {
    let geom = world.edited_geometry();
    let line = geom
        .lines()
        .iter()
        .rev()
        .find(|line| geom.is_construction(line.id).unwrap_or(false))?;
    let p0 = geom.point(line.endpoints[0]).ok()?.position;
    let p1 = geom.point(line.endpoints[1]).ok()?.position;
    Some([p0, p1])
}

pub(super) fn latest_cap_diameter_mm(world: &mut ApplicationWorld) -> f64 {
    let geom = world.edited_geometry();
    let arc = geom.arcs().last().expect("expected slot cap arc");
    let center = geom.point(arc.center).expect("arc center").position;
    let start = geom.point(arc.start).expect("arc start").position;
    let radius_cm = (start[0] - center[0]).hypot(start[1] - center[1]);
    radius_cm * 20.0
}

pub(super) fn open_width_dimension_editor(world: &mut ApplicationWorld, label: &str) {
    world.open_dimension_label(label);
    world.pump(Vec::new());
}

pub(super) fn click_annotation_with_dimension_tool(world: &mut ApplicationWorld, label: &str) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let at = world.exact_run_center(label);
    world.sketch_click(at);
    world.pump(Vec::new());
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:slot-center-to-center/[^`]+|ellipse/empty-yz)\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_writable_slot_fixture(world: &mut ApplicationWorld, fixture: String, right: String) {
    open_slot_fixture(world, &fixture, !right.is_empty());
}

#[given(
    regex = r"^`(fixtures/cad/slot-center-to-center/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"
)]
fn open_readonly_slot_fixture(world: &mut ApplicationWorld, fixture: String, right: String) {
    open_slot_fixture(world, &fixture, !right.is_empty());
}

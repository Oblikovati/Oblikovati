// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, ribbon, dialog, and picking helpers for `features/sketch/create-block`.
use super::super::super::{ApplicationWorld, diagnostics};
use cucumber::given;
use oblikovati_viewport::ViewportPhysicalKey;
use std::cell::RefCell;

thread_local! {
    pub(super) static OBSERVED_SEGMENTS: RefCell<Vec<[[i32; 2]; 2]>> = const { RefCell::new(Vec::new()) };
    pub(super) static OBSERVED_UNDO_REDO: RefCell<Option<(bool, usize, bool)>> = const { RefCell::new(None) };
    pub(super) static OBSERVED_MEASURE_LEN: RefCell<Option<f64>> = const { RefCell::new(None) };
}

pub(super) fn open_block_fixture(world: &mut ApplicationWorld, name: &str) {
    let relative = format!("fixtures/cad/sketch-block/{name}.opd");
    let source = super::super::super::scenario_root().join(&relative);
    let dest = world.scratch_folder().join(format!("{name}.opd"));
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    OBSERVED_SEGMENTS.with(|s| s.borrow_mut().clear());
    OBSERVED_UNDO_REDO.with(|s| *s.borrow_mut() = None);
    OBSERVED_MEASURE_LEN.with(|s| *s.borrow_mut() = None);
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
    world.pump(Vec::new());
    if name == "accumulated-259" {
        calibrate_accumulated_259(world);
    }
    if name == "isolated-line" {
        // Fit the 206.514 mm horizontal line cleanly inside the viewport.
        world
            .app()
            .window
            .native
            .view
            .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.25 })
            .unwrap();
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    world.remember_edited_sketch(Vec::new());
}

/// `accumulated-259.opd` uses 64 synthetic filler lines (x >= 10) authored before block instances
/// contributed rigid+internal DOF. Trim synthetic filler lines so the sketch starts at exact 259 DOF.
fn calibrate_accumulated_259(world: &mut ApplicationWorld) {
    let current = world.dimensions_needed();
    if current <= 259 {
        return;
    }
    let excess = current - 259;
    let edit = world.app().owner.active_sketch_edit().unwrap();
    world
        .app()
        .owner
        .document_commands(edit.document)
        .run(
            "Calibrate synthetic filler DOF",
            |snapshot, reservations| {
                let mut geometry = snapshot
                    .sketches
                    .get(edit.sketch)
                    .unwrap()
                    .geometry()
                    .clone();
                let filler_lines: Vec<_> = geometry
                    .lines()
                    .iter()
                    .filter(|line| {
                        let p0 = geometry.point(line.endpoints[0]).unwrap().position;
                        p0[0] >= 9.5
                    })
                    .map(|line| line.id)
                    .collect();
                let remove_count = excess / 4;
                let remainder = excess % 4;
                if remove_count > 0 {
                    geometry
                        .delete_entities(&filler_lines[..remove_count])
                        .unwrap();
                }
                if remainder >= 1 {
                    let target_line = filler_lines[remove_count];
                    let cid = reservations
                        .allocate_sketch_constraint(edit.sketch)
                        .unwrap();
                    geometry
                        .add_constraint(
                            cid,
                            oblikovati_model::sketch::PlanarConstraint::LineHorizontal {
                                line: target_line,
                            },
                        )
                        .unwrap();
                }
                snapshot
                    .sketches
                    .replace_geometry(edit.sketch, geometry)
                    .unwrap();
                Ok::<_, String>(())
            },
        )
        .unwrap();
    world.pump(Vec::new());
    assert_eq!(world.dimensions_needed(), 259, "calibrated accumulated-259");
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/sketch-block/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
fn given_block_fixture(world: &mut ApplicationWorld, name: String) {
    open_block_fixture(world, &name);
}

pub(super) fn open_create_block_dialog(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Create Block").is_some() {
        return;
    }
    let create = world.run("Create");
    world.click(diagnostics::pointer_pixels(create.center()));
    world.pump(Vec::new());
    let control = world.run_in_window("##ribbon-additional-Create", "CreateBlock");
    world.click(diagnostics::pointer_pixels(control.center()));
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Create Block").is_some(),
        "expected Create Block dialog to open"
    );
    // Move Create Block out of the way of sketch geometry near origin.
    let (pos, _) = diagnostics::window_geometry("Create Block").unwrap();
    world.drag([(pos[0] + 80.) as i32, (pos[1] + 10.) as i32], [900, 180]);
    world.pump(Vec::new());
}

pub(super) fn click_dialog_button(world: &mut ApplicationWorld, window: &str, label: &str) {
    let run = world.run_in_window(window, label);
    world.click(diagnostics::pointer_pixels(run.center()));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_line_midpoint(world: &mut ApplicationWorld, line_index: usize) {
    let pt = world.line_point(line_index, 0.5);
    world.click(pt);
    world.pump(Vec::new());
}

pub(super) fn circle_pick_pixel(world: &mut ApplicationWorld, circle_index: usize) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let circle = &geometry.circles()[circle_index];
    let center = geometry.point(circle.center).unwrap().position;
    world.sketch_pixel_of([center[0] + circle.radius, center[1]])
}

pub(super) fn click_circle(world: &mut ApplicationWorld, circle_index: usize) {
    let px = circle_pick_pixel(world, circle_index);
    world.click(px);
    world.pump(Vec::new());
}

pub(super) fn type_into_field_left_of_label(
    world: &mut ApplicationWorld,
    window: &str,
    label: &str,
    text: &str,
) {
    let run = world.run_in_window(window, label);
    let field_px = diagnostics::pointer_pixels([run.minimum[0] - 40., run.center()[1]]);
    world.click(field_px);
    world.pump(Vec::new());
    select_all_and_backspace(world);
    if !text.is_empty() {
        world.type_text(text);
        world.pump(Vec::new());
    }
}

pub(super) fn select_all_and_backspace(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::A, true);
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
}

pub(super) fn button_enabled(world: &mut ApplicationWorld, window: &str, label: &str) -> bool {
    world.run_in_window(window, label).alpha == u8::MAX
}

pub(super) fn click_insert_point_selector(world: &mut ApplicationWorld) {
    let label = world.run_in_window("Create Block", "InsertPoint");
    let btn = diagnostics::pointer_pixels([label.maximum[0] + 28., label.center()[1]]);
    world.click(btn);
    world.pump(Vec::new());
}

pub(super) fn check_visibility(world: &mut ApplicationWorld) {
    let label = world.run_in_window("Create Block", "Visibility");
    let box_px = diagnostics::pointer_pixels([label.minimum[0] - 12., label.center()[1]]);
    world.click(box_px);
    world.pump(Vec::new());
}

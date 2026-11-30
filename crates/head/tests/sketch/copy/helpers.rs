// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, UI, and input helpers for `features/sketch/copy` BDD scenarios.
use super::{ApplicationWorld, diagnostics, move_precise};
use cucumber::{given, when};
use oblikovati_gui::GuiSketchCopyStage;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use std::cell::RefCell;
use std::path::PathBuf;

thread_local! {
    pub(super) static LAST_SAVED_PATH: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    pub(super) static LAST_MEASURED_CURVES: RefCell<Vec<Vec<String>>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn open_copy_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    LAST_SAVED_PATH.with(|slot| *slot.borrow_mut() = Some(dest.clone()));
    LAST_MEASURED_CURVES.with(|slot| slot.borrow_mut().clear());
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
    world.remember_edited_sketch(Vec::new());
}

#[given("a copy of `fixtures/cad/sketch-copy/circle-source.opd` is open with Sketch1 being edited")]
fn open_circle_source(world: &mut ApplicationWorld) {
    open_copy_fixture(world, "fixtures/cad/sketch-copy/circle-source.opd");
}

#[given(
    "a copy of `fixtures/cad/sketch-copy/ellipse-source.opd` is open with Sketch1 being edited"
)]
fn open_ellipse_source(world: &mut ApplicationWorld) {
    open_copy_fixture(world, "fixtures/cad/sketch-copy/ellipse-source.opd");
}

#[given(
    "a copy of `fixtures/cad/sketch-copy/hourglass-source.opd` is open with Sketch1 being edited"
)]
fn open_hourglass_source(world: &mut ApplicationWorld) {
    open_copy_fixture(world, "fixtures/cad/sketch-copy/hourglass-source.opd");
}

#[given(
    "a copy of `fixtures/cad/sketch-move/ellipse-offset.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_ellipse_offset_right(world: &mut ApplicationWorld) {
    open_copy_fixture(world, "fixtures/cad/sketch-move/ellipse-offset.opd");
}

pub(super) fn open_copy(world: &mut ApplicationWorld) {
    if !world.frame.runs.iter().any(|run| run.text == "Copy") {
        let button = move_precise::collapsed_modify_button(world);
        world.click(button);
    }
    world.click_text("Copy");
    assert!(world.state().sketch_copy.is_some(), "Copy did not open");
}

pub(super) fn set_copy_checkbox(world: &mut ApplicationWorld, run_label: &str, desired: bool) {
    let run = world.run_in_window("Copy", run_label);
    if world.checked_run(run) != desired {
        world.click(diagnostics::pointer_pixels(run.center()));
    }
    let updated = world.run_in_window("Copy", run_label);
    assert_eq!(
        world.checked_run(updated),
        desired,
        "Copy checkbox {run_label} did not become {desired}"
    );
}

pub(super) fn ensure_copy_options(
    world: &mut ApplicationWorld,
    clipboard: bool,
    precise: bool,
    optimize: bool,
) {
    set_copy_checkbox(world, "Clipboard", clipboard);
    set_copy_checkbox(world, "PreciseInput", precise);
    set_copy_checkbox(world, "OptimizeforSingleSelection", optimize);
}

pub(super) fn click_copy_base_point(world: &mut ApplicationWorld) {
    let button = world.run_in_window("Copy", "BasePoint").center();
    world.click(diagnostics::pointer_pixels(button));
    assert_eq!(
        world.state().sketch_copy.expect("Copy open").stage,
        GuiSketchCopyStage::Base
    );
}

pub(super) fn click_copy_done(world: &mut ApplicationWorld) {
    let done = world.run_in_window("Copy", "Done").center();
    world.click(diagnostics::pointer_pixels(done));
    assert!(world.state().sketch_copy.is_none(), "Copy did not close");
}

pub(super) fn set_reference_mode(world: &mut ApplicationWorld, mode: &str) {
    let text = world.window_text("Precise Input");
    let current = if text.contains("Rel") { "Rel" } else { "Abs" };
    let button = world.run_in_window("Precise Input", current).center();
    world.click(diagnostics::pointer_pixels(button));
    world.click_text(mode);
}

pub(super) fn choose_precise_mode(world: &mut ApplicationWorld, mode: &str) {
    let button = world.run_in_window("Precise Input", "Mode").center();
    world.click(diagnostics::pointer_pixels(button));
    world.click_text(mode);
}

pub(super) fn enter_precise_pair(
    world: &mut ApplicationWorld,
    first_label: &str,
    first_val: &str,
    second_val: &str,
) {
    world.click_precise_field(first_label);
    world.key(ViewportPhysicalKey::A, true);
    world.type_text(first_val);
    world.key(ViewportPhysicalKey::Tab, false);
    world.type_text(second_val);
}

pub(super) fn circle_center_and_edge(
    world: &mut ApplicationWorld,
    index: usize,
) -> ([i32; 2], [i32; 2]) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles()[index];
    let center = geometry
        .point(circle.center)
        .expect("circle center")
        .position;
    let edge = [center[0] + circle.radius, center[1]];
    (world.sketch_pixel_of(center), world.sketch_pixel_of(edge))
}

pub(super) fn ellipse_center_and_edge(
    world: &mut ApplicationWorld,
    index: usize,
) -> ([i32; 2], [i32; 2]) {
    let geometry = world.edited_geometry();
    let ellipse = geometry.ellipses()[index];
    let center = geometry
        .point(ellipse.center())
        .expect("ellipse center")
        .position;
    let axis = ellipse.major_axis();
    let radii = ellipse.radii();
    let edge = [
        center[0] + axis[0] * radii[0],
        center[1] + axis[1] * radii[0],
    ];
    (world.sketch_pixel_of(center), world.sketch_pixel_of(edge))
}

pub(super) fn send_ctrl_v(world: &mut ApplicationWorld) {
    let modifiers = ViewportModifiers {
        control: true,
        ..Default::default()
    };
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::V,
        layout_key: ViewportPhysicalKey::V,
        command: None,
        pressed: true,
        modifiers,
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::V,
        layout_key: ViewportPhysicalKey::V,
        command: None,
        pressed: false,
        modifiers,
    })]);
    world.pump(Vec::new());
}

pub(super) fn assert_original_geometry(world: &mut ApplicationWorld) {
    let before = world
        .observed_sketch
        .as_ref()
        .expect("observed sketch")
        .geometry
        .clone();
    assert!(
        world.edited_geometry().same_recipe(&before),
        "expected geometry to match original fixture"
    );
}

#[when("Undo is pressed again")]
fn press_undo_again(world: &mut ApplicationWorld) {
    world.undo();
}

#[when("Undo is pressed twice")]
fn press_undo_twice(world: &mut ApplicationWorld) {
    world.undo();
    world.undo();
}

#[when("Redo is pressed")]
fn press_redo(world: &mut ApplicationWorld) {
    world.redo();
}

#[when("Escape is pressed before accepting the base")]
#[when("Escape is pressed before a base point is accepted")]
fn press_escape(world: &mut ApplicationWorld) {
    world.escape();
}

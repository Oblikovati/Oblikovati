// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Select Through scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAuthoringContext, GuiFreeformBoxPreview};

const BOX_WINDOW: &str = "Box";
const EDIT_FORM_WINDOW: &str = "Edit Form";

#[given("a writable copy of `fixtures/cad/blank-metric-part.opd` is open in the MCAD Software")]
fn given_writable_blank_metric_part_open(world: &mut ApplicationWorld) {
    let source = super::super::scenario_root().join("fixtures/cad/blank-metric-part.opd");
    let path = world.scratch_folder().join("blank-metric-part.opd");
    std::fs::copy(&source, &path).unwrap_or_else(|e| panic!("copy {}: {e}", source.display()));
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
}

#[given("the user starts a Freeform Box on XY Plane and selects its center")]
fn given_starts_freeform_box_on_xy_and_center(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Box") {
        let center = world.run("Box").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    } else {
        let panel = world.run("CreateFreeform").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("Box").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(BOX_WINDOW).is_some(),
        "expected Box dialog to open"
    );
    let text = super::super::world::squeezed(&world.window_text("Model"));
    if !text.contains("XYPlane") {
        let origin = world.run_in_window("Model", "Origin").center();
        world.click(super::super::diagnostics::pointer_pixels(origin));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let text = super::super::world::squeezed(&world.window_text("Model"));
        if !text.contains("XYPlane") {
            let origin = world.run_in_window("Model", "Origin").center();
            world.double_click(super::super::diagnostics::pointer_pixels(origin));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    let xy = world.run_in_window("Model", "XYPlane").center();
    world.click(super::super::diagnostics::pointer_pixels(xy));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, [0.0, 0.0, 0.0])
        .unwrap_or_else(|e| panic!("model_pixel(origin): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given(
    "the box uses length 75 mm, width 50 mm, height 25 mm, two faces per axis and symmetry off"
)]
fn given_box_uses_default_dimensions(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_box_preview
        .expect("expected freeform_box_preview");
    assert_eq!(preview.result, GuiFreeformBoxPreview::Ready);
    assert!((preview.request.length_cm - 7.5).abs() < 1e-3);
    assert!((preview.request.width_cm - 5.0).abs() < 1e-3);
    assert!((preview.request.height_cm - 2.5).abs() < 1e-3);
    assert_eq!(preview.request.length_faces, 2);
    assert_eq!(preview.request.width_faces, 2);
    assert_eq!(preview.request.height_faces, 2);
    assert!(!preview.request.symmetry_length);
    assert!(!preview.request.symmetry_width);
    assert!(!preview.request.symmetry_height);
}

#[given("the user accepts the box and remains in Freeform editing")]
fn given_accepts_box_and_remains_in_freeform(world: &mut ApplicationWorld) {
    let ok = world.run_in_window(BOX_WINDOW, "OK").center();
    world.click(super::super::diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform authoring context after accepting Box"
    );
    world.expect_text("FinishFreeform");
}

#[given("Select Through is highlighted by default")]
fn given_select_through_highlighted_by_default(world: &mut ApplicationWorld) {
    assert_select_through_highlighted(world, true);
}

#[given("Select Through is clicked once")]
#[when("Select Through is clicked")]
#[when("Select Through is clicked again")]
fn click_select_through(world: &mut ApplicationWorld) {
    let center = world.run("Select Through").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    // Move pointer off the ribbon button so hover tint does not mask toggle state.
    move_pointer_away(world);
}

#[then("its highlight is removed")]
fn then_select_through_highlight_removed(world: &mut ApplicationWorld) {
    assert_select_through_highlighted(world, false);
}

#[then("no dialog opens")]
fn then_no_dialog_opens(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(EDIT_FORM_WINDOW).is_none()
            && super::super::diagnostics::window_geometry(BOX_WINDOW).is_none(),
        "expected no Freeform dialog open after toggling Select Through"
    );
    assert_eq!(world.state().authoring, GuiAuthoringContext::Freeform);
}

#[then("its highlight returns")]
fn then_select_through_highlight_returns(world: &mut ApplicationWorld) {
    assert_select_through_highlighted(world, true);
}

#[when("Edit Form is opened")]
fn when_edit_form_is_opened(world: &mut ApplicationWorld) {
    let center = world.run("Edit Form").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Edit Form dialog appears")]
fn then_edit_form_dialog_appears(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(EDIT_FORM_WINDOW).is_some(),
        "expected Edit Form dialog to appear, saw {}",
        world.text()
    );
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before selecting an entity"
    );
    assert!(
        world.run_is_enabled("Cancel"),
        "expected Cancel enabled in Edit Form dialog"
    );
}

#[then(
    "entity, filter, transform mode, space, loop, display, modification, locate, and extrude controls are available"
)]
fn then_edit_form_controls_available(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    for expected in [
        "Entity",
        "Filter",
        "TransformMode",
        "Space",
        "Loop",
        "Display",
        "SoftModification",
        "Locate",
        "Extrude",
    ] {
        assert!(
            text.contains(expected),
            "expected {expected} control in Edit Form dialog, saw {text}"
        );
    }
}

#[when("the dialog is canceled")]
fn when_dialog_is_canceled(world: &mut ApplicationWorld) {
    let cancel = world.run_in_window(EDIT_FORM_WINDOW, "Cancel").center();
    world.click(super::super::diagnostics::pointer_pixels(cancel));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Edit Form dialog closes")]
fn then_edit_form_dialog_closes(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(EDIT_FORM_WINDOW).is_none(),
        "expected Edit Form dialog to close after Cancel"
    );
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform environment to remain open after canceling Edit Form"
    );
}

fn assert_select_through_highlighted(world: &mut ApplicationWorld, expected: bool) {
    assert_eq!(
        world.state().freeform_select_through,
        expected,
        "expected freeform_select_through={expected}"
    );
    move_pointer_away(world);
    let select_through_px = world.pixel_left_of("Select Through");
    let plain_neighbor_px = world.pixel_left_of("Edit Form");
    if expected {
        assert_ne!(
            select_through_px, plain_neighbor_px,
            "expected Select Through button highlighted against plain Edit Form neighbor"
        );
    } else {
        assert_eq!(
            select_through_px, plain_neighbor_px,
            "expected Select Through highlight removed (matching plain Edit Form neighbor)"
        );
    }
}

fn move_pointer_away(world: &mut ApplicationWorld) {
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Motion {
            position: [4, 4],
            modifiers: Default::default(),
        },
    )]);
    world.pump(Vec::new());
}

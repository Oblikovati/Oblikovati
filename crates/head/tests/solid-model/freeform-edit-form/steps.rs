// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Freeform Edit Form scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiAuthoringContext, GuiFreeformBoxPreview, GuiFreeformEditFormFilter,
    GuiFreeformEditFormSpace, GuiFreeformEditFormTransformMode,
};

const BOX_WINDOW: &str = "Box";
const EDIT_FORM_WINDOW: &str = "Edit Form";

#[given("the user creates a default freeform Box on the XY origin plane and accepts it")]
fn given_creates_default_box_and_accepts(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Box") {
        let center = world.run("Box").center();
        world.click(diagnostics::pointer_pixels(center));
    } else {
        let panel = world.run("CreateFreeform").center();
        world.click(diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("Box").center();
        world.click(diagnostics::pointer_pixels(center));
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(BOX_WINDOW).is_some(),
        "expected Box dialog to open"
    );
    expand_origin_and_click_xy(world);
    let origin = crate::HeadWindow::model_pixel(&world.app().window.native, [0.0, 0.0, 0.0])
        .unwrap_or_else(|e| panic!("model_pixel(origin): {e}"));
    world.click(origin);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    let preview = world
        .state()
        .freeform_box_preview
        .expect("expected freeform_box_preview");
    assert_eq!(preview.result, GuiFreeformBoxPreview::Ready);
    click_in_window(world, BOX_WINDOW, "OK");
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform environment after accepting Box"
    );
}

#[when("the user chooses Edit Form")]
#[given("the user opens Edit Form")]
fn open_edit_form(world: &mut ApplicationWorld) {
    let center = world.run("Edit Form").center();
    world.click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(EDIT_FORM_WINDOW).is_some(),
        "expected Edit Form dialog to open, saw {}",
        world.text()
    );
}

#[then("the dialog shows All as the entity filter and transform mode")]
fn then_shows_all_filter_and_mode(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    assert!(
        text.contains("Filter:All"),
        "expected Filter:All in Edit Form dialog, saw {text}"
    );
    assert!(
        text.contains("TransformMode:All"),
        "expected TransformMode:All in Edit Form dialog, saw {text}"
    );
    let ef = world
        .state()
        .freeform_edit_form
        .expect("expected freeform_edit_form state");
    assert_eq!(ef.filter, GuiFreeformEditFormFilter::All);
    assert_eq!(ef.transform_mode, GuiFreeformEditFormTransformMode::All);
}

#[then("the transform space is World")]
fn then_transform_space_is_world(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    assert!(
        text.contains("Space:World"),
        "expected Space:World in Edit Form dialog, saw {text}"
    );
    let ef = world
        .state()
        .freeform_edit_form
        .expect("expected freeform_edit_form state");
    assert_eq!(ef.space, GuiFreeformEditFormSpace::World);
}

#[when("the user chooses the Face, Point, or Edge filter")]
fn when_chooses_entity_filters(world: &mut ApplicationWorld) {
    for (label, expected_filter) in [
        ("Face", GuiFreeformEditFormFilter::Face),
        ("Point", GuiFreeformEditFormFilter::Point),
        ("Edge", GuiFreeformEditFormFilter::Edge),
    ] {
        click_in_window(world, EDIT_FORM_WINDOW, label);
        let text = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
        let expected_label = format!("Filter:{label}");
        let expected_prompt = format!("Select{label}");
        assert!(
            text.contains(&expected_label),
            "expected {expected_label} after clicking {label}, saw {text}"
        );
        assert!(
            text.contains(&expected_prompt),
            "expected prompt {expected_prompt} after clicking {label}, saw {text}"
        );
        let ef = world
            .state()
            .freeform_edit_form
            .expect("expected freeform_edit_form state");
        assert_eq!(ef.filter, expected_filter);
    }
}

#[then("the filter label and selection prompt identify the chosen entity type")]
fn then_filter_label_and_prompt_identify_type(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    assert!(
        text.contains("Filter:Edge") && text.contains("SelectEdge"),
        "expected Edge filter label and prompt, saw {text}"
    );
    world.expect_text("SelectEdge");
}

#[given("the user opens Edit Form and selects a box face")]
fn given_opens_edit_form_and_selects_box_face(world: &mut ApplicationWorld) {
    open_edit_form(world);
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        oblikovati_viewport::ViewportNavigation::Home { margin: 0.25 },
    )
    .unwrap();
    world.pump(Vec::new());
    let side_face_point = [3.75, 1.25, 0.625];
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, side_face_point)
        .unwrap_or_else(|e| panic!("model_pixel(side_face): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    let ef = world
        .state()
        .freeform_edit_form
        .expect("expected freeform_edit_form state");
    assert!(
        ef.selected_entity_count >= 1 && ef.manipulator_visible,
        "expected selected box face and visible manipulator, got {ef:?}"
    );
}

#[when("the user chooses Translation, Rotation, or Scale")]
fn when_chooses_transform_modes(world: &mut ApplicationWorld) {
    let mut counts = Vec::new();
    for (label, expected_mode) in [
        ("Translation", GuiFreeformEditFormTransformMode::Translation),
        ("Rotation", GuiFreeformEditFormTransformMode::Rotation),
        ("Scale", GuiFreeformEditFormTransformMode::Scale),
    ] {
        click_in_window(world, EDIT_FORM_WINDOW, label);
        let text = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
        let expected_label = format!("TransformMode:{label}");
        assert!(
            text.contains(&expected_label),
            "expected {expected_label} after clicking {label}, saw {text}"
        );
        let ef = world
            .state()
            .freeform_edit_form
            .expect("expected freeform_edit_form state");
        assert_eq!(ef.transform_mode, expected_mode);
        assert!(ef.manipulator_visible);
        counts.push(world.app().window.scene_triangles.len());
    }
    assert_ne!(
        counts[0], counts[1],
        "expected Translation and Rotation manipulators to differ: {counts:?}"
    );
    assert_ne!(
        counts[1], counts[2],
        "expected Rotation and Scale manipulators to differ: {counts:?}"
    );
    assert_ne!(
        counts[0], counts[2],
        "expected Translation and Scale manipulators to differ: {counts:?}"
    );
}

#[then("the mode label and displayed manipulator change")]
fn then_mode_label_and_manipulator_change(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    assert!(
        text.contains("TransformMode:Scale"),
        "expected TransformMode:Scale, saw {text}"
    );
    let ef = world
        .state()
        .freeform_edit_form
        .expect("expected freeform_edit_form state");
    assert_eq!(ef.transform_mode, GuiFreeformEditFormTransformMode::Scale);
    assert!(ef.manipulator_visible);
}

#[when("the user chooses View or Local space")]
fn when_chooses_view_or_local_space(world: &mut ApplicationWorld) {
    let world_axes = world
        .state()
        .freeform_edit_form
        .expect("expected freeform_edit_form state")
        .manipulator_axes;

    click_in_window(world, EDIT_FORM_WINDOW, "View");
    let text_view = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    assert!(
        text_view.contains("Space:View"),
        "expected Space:View, saw {text_view}"
    );
    let view_axes = world
        .state()
        .freeform_edit_form
        .expect("expected freeform_edit_form state")
        .manipulator_axes;
    assert_ne!(
        view_axes, world_axes,
        "expected View manipulator orientation to differ from World"
    );

    click_in_window(world, EDIT_FORM_WINDOW, "Local");
    let text_local = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    assert!(
        text_local.contains("Space:Local"),
        "expected Space:Local, saw {text_local}"
    );
    let local_axes = world
        .state()
        .freeform_edit_form
        .expect("expected freeform_edit_form state")
        .manipulator_axes;
    assert_ne!(
        local_axes, world_axes,
        "expected Local manipulator orientation to differ from World"
    );
    assert_ne!(
        local_axes, view_axes,
        "expected Local manipulator orientation to differ from View"
    );
}

#[then("the space label and manipulator orientation change")]
fn then_space_label_and_orientation_change(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    assert!(
        text.contains("Space:Local"),
        "expected Space:Local, saw {text}"
    );
    let ef = world
        .state()
        .freeform_edit_form
        .expect("expected freeform_edit_form state");
    assert_eq!(ef.space, GuiFreeformEditFormSpace::Local);
    assert!(ef.manipulator_visible);
}

#[when("the user enables Soft Modification")]
fn when_enables_soft_modification(world: &mut ApplicationWorld) {
    let before_h = diagnostics::window_geometry(EDIT_FORM_WINDOW)
        .expect("expected Edit Form geometry before Soft Modification")
        .1[1];
    click_in_window(world, EDIT_FORM_WINDOW, "SoftModification");
    let after_h = diagnostics::window_geometry(EDIT_FORM_WINDOW)
        .expect("expected Edit Form geometry after Soft Modification")
        .1[1];
    assert!(
        after_h > before_h,
        "expected Edit Form dialog to expand vertically: before={before_h}, after={after_h}"
    );
}

#[then("the dialog expands to show type and falloff controls")]
fn then_dialog_expands_soft_controls(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    for expected in [
        "Type:",
        "Circular",
        "Rectangle",
        "Grow",
        "Falloff:",
        "Smooth",
        "Linear",
        "Sphere",
    ] {
        assert!(
            text.contains(expected),
            "expected {expected} in expanded Soft Modification section, saw {text}"
        );
    }
}

#[when("the user selects Circular, Rectangle, or Grow")]
fn when_selects_soft_mod_types(world: &mut ApplicationWorld) {
    click_in_window(world, EDIT_FORM_WINDOW, "Circular");
    let text_c = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    assert!(
        text_c.contains("Radius"),
        "expected Radius for Circular soft mod, saw {text_c}"
    );

    click_in_window(world, EDIT_FORM_WINDOW, "Rectangle");
    let text_r = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    assert!(
        text_r.contains("LengthCount") && text_r.contains("WidthCount"),
        "expected Length Count and Width Count for Rectangle soft mod, saw {text_r}"
    );

    click_in_window(world, EDIT_FORM_WINDOW, "Grow");
    let text_g = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    assert!(
        text_g.contains("Count") && !text_g.contains("LengthCount"),
        "expected Count for Grow soft mod, saw {text_g}"
    );
}

#[then("the dialog respectively shows radius, length and width counts, or a count")]
fn then_dialog_shows_soft_type_controls(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    assert!(
        text.contains("Type:Grow") && text.contains("Count"),
        "expected Grow Count control visible, saw {text}"
    );
}

#[then("Smooth, Linear, and Sphere falloff choices are available")]
fn then_falloff_choices_available(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(EDIT_FORM_WINDOW));
    for falloff in ["Smooth", "Linear", "Sphere"] {
        assert!(
            text.contains(falloff),
            "expected {falloff} falloff choice, saw {text}"
        );
    }
}

#[given("Edit Form is open without a confirmed deformation")]
fn given_edit_form_open_without_deformation(world: &mut ApplicationWorld) {
    open_edit_form(world);
    let ef = world
        .state()
        .freeform_edit_form
        .expect("expected freeform_edit_form state");
    assert!(ef.active && !ef.deformed, "expected unconfirmed Edit Form");
}

#[then("the dialog closes and the Freeform environment remains open")]
fn then_dialog_closes_freeform_remains(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(EDIT_FORM_WINDOW).is_none(),
        "expected Edit Form dialog to close after Cancel"
    );
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform environment to remain open after Cancel"
    );
    world.expect_text("FinishFreeform");
}

fn expand_origin_and_click_xy(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text("Model"));
    if !text.contains("XYPlane") {
        let origin = world.run_in_window("Model", "Origin").center();
        world.click(diagnostics::pointer_pixels(origin));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let text = world::squeezed(&world.window_text("Model"));
        if !text.contains("XYPlane") {
            let origin = world.run_in_window("Model", "Origin").center();
            world.double_click(diagnostics::pointer_pixels(origin));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    let xy = world.run_in_window("Model", "XYPlane").center();
    world.click(diagnostics::pointer_pixels(xy));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn click_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let center = world.run_in_window(window, label).center();
    let pos = diagnostics::pointer_pixels(center);
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Motion {
            position: pos,
            modifiers: Default::default(),
        },
    )]);
    world.click(pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

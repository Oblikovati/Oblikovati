// SPDX-License-Identifier: GPL-2.0-only
//! Native Part face picking, presentation, and context menus.
use super::{ApplicationWorld, diagnostics, viewport_orientation};
use crate::{HeadWindow, HeadWork};
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, wire::OpenDocumentArgs};
use oblikovati_gui::GuiAuthoringContext;

#[path = "pixels.rs"]
mod pixels;
#[path = "sketch_selection.rs"]
mod sketch_selection;
#[path = "spatial_selection.rs"]
mod spatial_selection;
pub(super) use pixels::empty_viewport_point;

#[given("the MCAD Software is in the part modeling workspace")]
fn part_modeling_workspace(world: &mut ApplicationWorld) {
    world.add_part();
    assert_eq!(world.state().authoring, GuiAuthoringContext::Part);
}

#[given("no command or modal dialog is active")]
fn viewport_ready(world: &mut ApplicationWorld) {
    #[cfg(target_os = "linux")]
    if world
        .state()
        .spatial_line
        .as_ref()
        .is_some_and(|s| s.active || s.arc_mode.is_some() || s.bend_active)
    {
        world
            .app()
            .owner
            .dispatch_spatial_action_for_test(oblikovati_gui::GuiSpatialSketchAction::CancelLine);
        world.pump(Vec::new());
    }
    world.expect_ready();
    assert!(!world.state().transaction_open);
}

#[given(
    "the MCAD Software is in the part modeling workspace with no command or modal dialog active"
)]
fn ready_part_modeling_workspace(world: &mut ApplicationWorld) {
    part_modeling_workspace(world);
    viewport_ready(world);
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected front face")]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected visible front face"
)]
fn open_unselected_face(world: &mut ApplicationWorld) {
    viewport_orientation::orientation_part_upright(world);
    assert!(!world.state().model_face_chosen);
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with a solid face selected")]
fn open_selected_face(world: &mut ApplicationWorld) {
    open_unselected_face(world);
    click_visible_face(world);
    assert!(world.state().model_face_chosen);
}

#[when("the user clicks an unoccupied region of the face")]
#[when("the user clicks the face")]
pub(super) fn click_visible_face(world: &mut ApplicationWorld) {
    let point = super::ribbon_keyboard_navigation::visible_face_point(world);
    let line = world.app().window.view_line(point).unwrap();
    let expected = world.app().owner.face_edges_on_line(line).unwrap();
    left_click(world, point);
    assert_eq!(world.app().owner.selected_browser_outline(), expected);
}

fn left_click(world: &mut ApplicationWorld, at: [i32; 2]) {
    #[cfg(target_os = "linux")]
    if world.app().window.native.view.uses_wayland()
        && std::env::var_os("OBK_BDD_WESTON_NESTED_X11").is_none()
    {
        world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
            oblikovati_viewport::ViewportInput::Motion {
                position: at,
                modifiers: Default::default(),
            },
        )]);
        world.click(at);
    } else {
        super::desktop_input::click(world, at);
    }
    #[cfg(not(target_os = "linux"))]
    world.click(at);
    world.pump(Vec::new());
}

#[then("the face appears teal with a bright green boundary")]
fn face_has_selection_colors(world: &mut ApplicationWorld) {
    pixels::expect_highlighted_face(world);
}

#[then("the pick cue identifies \"1. Face\"")]
fn face_pick_cue_visible(world: &mut ApplicationWorld) {
    world.expect_text("1. Face");
}

#[then("the viewport identifies the selected entity and shows a distinct selected state")]
fn selected_entity_is_identified(world: &mut ApplicationWorld) {
    face_pick_cue_visible(world);
    face_has_selection_colors(world);
}

#[then("a compact contextual toolbar appears beside the pointer")]
fn face_toolbar_beside_pointer(world: &mut ApplicationWorld) {
    if world.state().model_pick_cue.is_none() {
        assert!(
            world
                .app()
                .owner
                .part_overlap_state_for_test()
                .cue
                .is_some(),
            "expected a face pick position or spatial overlap cue"
        );
        return;
    }
    let cue = world
        .state()
        .model_pick_cue
        .expect("expected a face pick position");
    let at = world.app().window.model_pixel(cue.position).unwrap();
    let (origin, size) = diagnostics::window_geometry("##selection-toolbar")
        .expect("expected the contextual selection toolbar");
    let center: [f32; 2] = std::array::from_fn(|axis| origin[axis] + size[axis] / 2.);
    assert!((center[0] - at[0] as f32).abs() < size[0] + 32.);
    assert!((center[1] - at[1] as f32).abs() < size[1] + 32.);
    world.run_in_window("##selection-toolbar", "ZoomSelected");
}

#[when("the user right-clicks the face")]
fn right_click_selected_face(world: &mut ApplicationWorld) {
    let cue = world
        .state()
        .model_pick_cue
        .expect("expected the selected face");
    let point = world.app().window.model_pixel(cue.position).unwrap();
    #[cfg(target_os = "linux")]
    super::desktop_input::right_click(world, point);
    #[cfg(not(target_os = "linux"))]
    world.right_click(point);
    world.pump(Vec::new());
}

#[then("a standard context menu appears")]
fn standard_face_context_menu(world: &mut ApplicationWorld) {
    let properties = expect_context_menu_row(world, "Properties");
    let radial = expect_context_menu_row(world, "New Sketch");
    assert_ne!(properties.list, radial.list);
    assert!(properties.maximum[1] < radial.minimum[1]);
}

#[then("a radial shortcut menu appears near the pointer")]
fn radial_face_context_menu(world: &mut ApplicationWorld) {
    if world.state().document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY) {
        super::assembly_occurrence_selection::assert_assembly_radial_menu(world);
        return;
    }
    if world.state().active_spatial_sketch.is_some() {
        world.expect_text("Finish 3D Sketch");
        return;
    }
    let top = expect_context_menu_row(world, "New Sketch").center();
    let side = expect_context_menu_row(world, "Extrude").center();
    assert!(
        top[0] < side[0] && top[1] < side[1],
        "radial centers: {top:?}, {side:?}"
    );
}

#[then(
    "the radial menu includes \"Extrude\", \"Select Other...\", \"Select Tangencies\", and \"New Sketch\""
)]
fn radial_face_commands(world: &mut ApplicationWorld) {
    let list = expect_context_menu_row(world, "New Sketch").list;
    for label in [
        "Extrude",
        "Select Other...",
        "Select Tangencies",
        "New Sketch",
    ] {
        assert_eq!(
            expect_context_menu_row(world, label).list,
            list,
            "{label:?}: expected a radial entry"
        );
    }
}

#[then("the standard menu includes \"Properties\" and \"Export Face As...\"")]
fn standard_face_commands(world: &mut ApplicationWorld) {
    let properties = expect_context_menu_row(world, "Properties");
    let export = expect_context_menu_row(world, "Export Face As...");
    assert_eq!(properties.list, export.list);
}

fn expect_context_menu_row<'a>(
    world: &'a ApplicationWorld,
    name: &str,
) -> &'a diagnostics::RenderedRun {
    let wanted = name.split_whitespace().collect::<String>();
    world
        .frame
        .runs
        .iter()
        .find(|row| world.frame.is_popup_row(row) && row.text == wanted)
        .unwrap_or_else(|| {
            panic!(
                "face context menu {name:?}: expected a visible entry in {:?}",
                world.text()
            )
        })
}

#[cfg(target_os = "linux")]
#[test]
fn face_menu_disables_deferred_rows_and_opens_properties() {
    let mut world = ApplicationWorld::new();
    super::workspace_layout::browser_feature::open_visible_extruded_part(&mut world);
    click_visible_face(&mut world);
    let selected = world.state().selected_face_appearances;
    right_click_selected_face(&mut world);
    for label in ["Select Other...", "Select Tangencies", "Export Face As..."] {
        let at = diagnostics::pointer_pixels(expect_context_menu_row(&world, label).center());
        left_click(&mut world, at);
        expect_context_menu_row(&world, label);
        assert_eq!(world.state().selected_face_appearances, selected);
    }
    let at = diagnostics::pointer_pixels(expect_context_menu_row(&world, "Properties").center());
    left_click(&mut world, at);
    assert!(diagnostics::window_geometry("Face Properties").is_some());
    world.close();
}

#[when("the user left-clicks empty viewport space")]
pub(super) fn click_empty_viewport_space(world: &mut ApplicationWorld) {
    let point = empty_viewport_point(world);
    left_click(world, point);
}

#[then("the entity returns to its neutral appearance")]
fn face_returns_to_neutral(world: &mut ApplicationWorld) {
    assert!(!world.state().model_face_chosen);
    pixels::expect_neutral_face(world);
}

#[then("the contextual selection cue closes")]
fn contextual_feedback_closes(world: &mut ApplicationWorld) {
    world.expect_no_text("1. Face");
    assert!(diagnostics::window_geometry("##selection-toolbar").is_none());
}

#[then("the selection and its cue are cleared")]
fn selection_and_cue_are_cleared(world: &mut ApplicationWorld) {
    face_returns_to_neutral(world);
    contextual_feedback_closes(world);
}

#[given(
    "the MCAD Software displays fixture \"viewport-selection-solid.ipt\" in the part modeling workspace"
)]
fn open_viewport_selection_fixture(world: &mut ApplicationWorld) {
    let path = super::scenario_root().join("fixtures/cad/viewport-selection-solid.ipt");
    let request = OpenDocumentArgs {
        full_document_name: path.to_string_lossy().into_owned(),
        visible: true,
        ..Default::default()
    };
    Client::new(world.app().owner.document_host())
        .documents()
        .open(&request)
        .unwrap_or_else(|error| {
            panic!("fixture {path:?}: expected an open Inventor part: {error}")
        });
    world.pump(Vec::new());
    assert!(
        world.state().document.is_some(),
        "fixture {path:?}: expected an active part"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn inventor_fixture_opens_solid_and_3d_sketches_for_viewport_selection() {
    use oblikovati_gui::GuiSpatialSketchAction;

    let mut world = ApplicationWorld::new();
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../part/src/tests/codec_part/fixtures/viewport-selection-solid.ipt");
    let request = OpenDocumentArgs {
        full_document_name: fixture.to_string_lossy().into_owned(),
        visible: true,
        ..Default::default()
    };
    Client::new(world.app().owner.document_host())
        .documents()
        .open(&request)
        .unwrap_or_else(|error| panic!("open {fixture:?}: {error}"));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(world.state().document.is_some());

    // 1. Solid face selection with real mouse input and visual feedback.
    click_visible_face(&mut world);
    assert!(world.state().model_face_chosen);
    face_pick_cue_visible(&mut world);
    face_has_selection_colors(&mut world);
    face_toolbar_beside_pointer(&mut world);

    // 2. Solid face standard and radial context menus.
    right_click_selected_face(&mut world);
    standard_face_context_menu(&mut world);
    radial_face_context_menu(&mut world);
    radial_face_commands(&mut world);
    standard_face_commands(&mut world);

    // 3. Clear selection by left-clicking empty viewport space.
    click_empty_viewport_space(&mut world);
    selection_and_cue_are_cleared(&mut world);

    // 4. 3D Sketch1 endpoint and curve picking.
    let doc = world.active_id();
    let s1 = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch1")
        .expect("expected 3D Sketch1 from .ipt");
    let s6 = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch6")
        .expect("expected 3D Sketch6 from .ipt");

    let pick_point = |world: &mut ApplicationWorld, target: [f64; 3]| {
        let px = HeadWindow::model_pixel(&world.app().window, target).unwrap();
        let ray = HeadWindow::view_line(&world.app().window.native, px).unwrap();
        world
            .app()
            .owner
            .pick_part_overlap_for_test(doc, target, ray, 0.5, false)
            .unwrap();
        world.pump(Vec::new());
    };
    pick_point(&mut world, [0.0, 0.0, 2.0]);
    assert_eq!(
        world
            .app()
            .owner
            .part_overlap_state_for_test()
            .cue
            .as_deref(),
        Some("1. Point (3D Sketch1)")
    );
    pick_point(&mut world, [0.75, 0.0, 2.0]);
    assert!(
        world
            .app()
            .owner
            .part_overlap_state_for_test()
            .cue
            .is_some(),
        "expected 3D Sketch1 curve selection cue"
    );

    // 5. Edit 3D Sketch6 and pick its exposed point.
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Edit(s6));
    world.pump(Vec::new());
    pick_point(&mut world, [-1.0, -0.5, 2.5]);
    assert_eq!(
        world
            .app()
            .owner
            .part_overlap_state_for_test()
            .cue
            .as_deref(),
        Some("1. Point (3D Sketch6)")
    );

    // 6. Edit 3D Sketch1 cleanly.
    world
        .app()
        .owner
        .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Edit(s1));
    world.pump(Vec::new());
    assert!(world.state().active_spatial_sketch.is_some());

    world.close();
}

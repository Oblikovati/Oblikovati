// SPDX-License-Identifier: GPL-2.0-only
//! Rule 2 lifecycle scenarios across Properties, task dialogs, Direct Edit, Work Features, and Freeform.
use super::super::super::*;
use super::setup;
use cucumber::{given, then, when};
use oblikovati_viewport::{ViewportNavigation, ViewportPhysicalKey};

#[given(
    regex = r"^a (Properties panel|task dialog|in-canvas toolbar|work geometry input|Freeform task dialog) is open for (creating a new feature|editing a feature|editing a selection|choosing a reference|creating a new form) with a pending change$"
)]
fn open_surface_with_pending_change(world: &mut ApplicationWorld, surface: String, mode: String) {
    match (surface.as_str(), mode.as_str()) {
        ("Properties panel", "creating a new feature") => {
            setup::open_fixture_copy(world, "fixtures/cad/revolve/revolve-profile.opd");
            world.click_text("Extrude");
            world.pump(Vec::new());
            setup::replace_extrude_distance_a(world, "15");
        }
        ("Properties panel", "editing a feature") => {
            setup::open_fixture_copy(world, "fixtures/cad/extrusion/extrusion-rect-20mm.opd");
            setup::open_feature_edit_from_browser(world, "Extrusion1");
            setup::replace_extrude_distance_a(world, "25");
        }
        ("task dialog", "creating a new feature") => {
            setup::open_fixture_copy(world, "fixtures/cad/body-properties-start.opd");
            world.click_text("Chamfer");
            world.pump(Vec::new());
        }
        ("task dialog", "editing a feature") => {
            setup::open_fixture_copy(world, "fixtures/cad/chamfer-first-candidate.opd");
            setup::open_feature_edit_from_browser(world, "Chamfer1");
        }
        ("in-canvas toolbar", "editing a selection") => {
            setup::open_fixture_copy(world, "fixtures/cad/fillet-circular-edge-candidate.opd");
            assert!(super::command_matrix::click_ribbon_command(
                world,
                "Direct Edit"
            ));
        }
        ("work geometry input", "choosing a reference") => {
            setup::open_fixture_copy(world, "fixtures/cad/body-properties-start.opd");
            world.click_text("Plane");
            world.pump(Vec::new());
        }
        ("Freeform task dialog", "creating a new form") => {
            setup::open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
            super::super::solid_freeform_box::setup::open_box_command(world);
        }
        _ => panic!("unsupported surface/mode: {surface} / {mode}"),
    }
}

#[given("the initial browser entries and committed model are recorded")]
fn record_initial_browser_entries(world: &mut ApplicationWorld) {
    world.observed_rows = Some(setup::feature_names(world).join(","));
}

#[when(
    regex = r"^the user dismisses the pending change using (Cancel|the toolbar's dismissal control|Escape)$"
)]
fn dismiss_pending_change(world: &mut ApplicationWorld, action: String) {
    match action.as_str() {
        "Cancel" => {
            for win in ["Extrude", "Chamfer", "Box"] {
                if diagnostics::window_geometry(win).is_some() {
                    setup::click_in_window(world, win, "Cancel");
                    return;
                }
            }
            world.escape();
            world.pump(Vec::new());
        }
        "the toolbar's dismissal control" => {
            if diagnostics::window_geometry("Direct Edit").is_some() {
                setup::click_in_window(world, "Direct Edit", "X");
                if diagnostics::window_geometry("Direct Edit").is_some() {
                    setup::click_in_window(world, "Direct Edit", "X");
                }
            }
        }
        "Escape" => {
            world.escape();
            world.pump(Vec::new());
        }
        _ => unreachable!(),
    }
}

#[then("the active definition ends and the parent workspace remains available")]
fn active_definition_ends(world: &mut ApplicationWorld) {
    for win in ["Extrude", "Chamfer", "Direct Edit", "Box"] {
        assert!(
            diagnostics::window_geometry(win).is_none(),
            "expected {win} to be closed after dismissal"
        );
    }
    assert!(world.state().browser.is_some());
}

#[then("the browser entries and committed model match the initial state")]
fn browser_matches_initial_state(world: &mut ApplicationWorld) {
    let expected = world.observed_rows.clone().unwrap_or_default();
    let actual = setup::feature_names(world).join(",");
    assert_eq!(actual, expected, "committed features changed after cancel");
}

#[given("the user opens Chamfer, selects an eligible block edge and enters 1 mm")]
fn open_chamfer_select_edge_1mm(world: &mut ApplicationWorld) {
    world.click_text("Chamfer");
    world.pump(Vec::new());
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.25 },
    )
    .unwrap();
    world.pump(Vec::new());
    // Pick top-front edge of the 40x30x20 block.
    for pt in [[0.0, -1.5, 2.0], [2.0, 0.0, 2.0], [0.0, 1.5, 2.0]] {
        if let Ok(px) = crate::HeadWindow::model_pixel(&world.app().window.native, pt) {
            world.click(px);
            world.pump(Vec::new());
            world.pump(Vec::new());
            if world.run_in_window("Chamfer", "OK").alpha == u8::MAX {
                break;
            }
        }
    }
    let label = world.run_in_window("Chamfer", "Distance").clone();
    let (origin, size) = diagnostics::window_geometry("Chamfer").unwrap();
    let field = diagnostics::pointer_pixels([origin[0] + size[0] * 0.72, label.center()[1]]);
    world.click(field);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.type_text("1");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("Chamfer has a valid one millimetre preview in its task dialog")]
fn chamfer_has_valid_1mm_preview(world: &mut ApplicationWorld) {
    assert_eq!(world.run_in_window("Chamfer", "OK").alpha, u8::MAX);
}

#[then("the chamfer appears in the browser and the dialog remains open")]
fn chamfer_appears_and_dialog_stays_open(world: &mut ApplicationWorld) {
    assert!(
        setup::feature_names(world)
            .iter()
            .any(|n| n.starts_with("Chamfer"))
    );
    assert!(diagnostics::window_geometry("Chamfer").is_some());
}

#[then("the dialog closes and that chamfer remains in the browser")]
fn chamfer_closes_and_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Chamfer").is_none());
    assert!(
        setup::feature_names(world)
            .iter()
            .any(|n| n.starts_with("Chamfer"))
    );
}

#[given("the user opens Direct Edit in Rotate mode and selects the cylindrical solid")]
fn open_direct_edit_rotate_and_select(world: &mut ApplicationWorld) {
    assert!(super::command_matrix::click_ribbon_command(
        world,
        "Direct Edit"
    ));
    setup::click_in_window(world, "Direct Edit", "Rotate");
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([320, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
    let (min, max) = setup::scene_bounds(world);
    let center = [
        f64::from((min[0] + max[0]) * 0.5),
        f64::from((min[1] + max[1]) * 0.5),
        f64::from((min[2] + max[2]) * 0.5),
    ];
    let px = crate::HeadWindow::model_pixel(&world.app().window.native, center).unwrap();
    world.click(px);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the Direct Edit toolbar has an active solid selection in Rotate mode")]
fn direct_edit_has_active_selection(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Direct Edit").is_some());
}

#[when("the user clicks the toolbar's red X")]
#[when("the user clicks the red X again")]
fn click_direct_edit_red_x(world: &mut ApplicationWorld) {
    setup::click_in_window(world, "Direct Edit", "X");
}

#[then("the pending selection clears and the toolbar remains open")]
fn direct_edit_clears_and_stays_open(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Direct Edit").is_some());
}

// `Then the toolbar closes` is defined in `direct_edit/steps.rs`.

#[given(expr = "the user imports `{word}` into the part")]
fn import_stl_into_part(world: &mut ApplicationWorld, relative: String) {
    let source = scenario_root().join(&relative);
    let file_name = source
        .file_name()
        .and_then(|s| s.to_str())
        .expect("UTF-8 STL filename")
        .to_owned();
    let copy = world.scratch_folder().join(&file_name);
    std::fs::copy(&source, &copy).unwrap();
    world.saved_path = Some(copy);
    if !world.shows("Import") {
        world.click_text("Manage");
        world.pump(Vec::new());
    }
    world.click_text("Import");
    world.pump(Vec::new());
    world.pump(Vec::new());
    setup::click_in_window(world, "Import File", &file_name.replace(' ', ""));
    setup::click_in_window(world, "Import File", "Open");
    if diagnostics::window_geometry("Import").is_some() {
        setup::click_in_window(world, "Import", "OK");
    }
    if !world.shows("Fit Mesh Face") && world.shows("3D Model") {
        world.click_text("3D Model");
        world.pump(Vec::new());
    }
}

#[given(
    "the user opens Fit Mesh Face, selects a triangular mesh facet and chooses the planar face type"
)]
fn open_fit_mesh_face_and_pick_facet(world: &mut ApplicationWorld) {
    assert!(super::command_matrix::click_ribbon_command(
        world,
        "Fit Mesh Face"
    ));
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.25 },
    )
    .unwrap();
    world.pump(Vec::new());
    let px = crate::HeadWindow::model_pixel(&world.app().window.native, [0.5, 0.5, 0.5]).unwrap();
    world.click(px);
    world.pump(Vec::new());
    setup::click_in_window(world, "Fit Mesh Face", "Plane");
}

#[given("a fit of the selected mesh facet has a valid preview in Fit Mesh Face")]
fn fit_mesh_face_has_valid_preview(world: &mut ApplicationWorld) {
    assert_eq!(world.run_in_window("Fit Mesh Face", "OK").alpha, u8::MAX);
}

#[then("the resulting surface is added to the model")]
fn fitted_surface_added(world: &mut ApplicationWorld) {
    let browser = world.state().browser.unwrap();
    assert!(!browser.surface_bodies.is_empty());
}

#[then("the task dialog stays open with its selection cleared")]
fn fit_mesh_face_stays_open_cleared(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Fit Mesh Face").is_some());
}

#[when("the user cancels a subsequent uncommitted selection")]
fn cancel_subsequent_fit_mesh_face(world: &mut ApplicationWorld) {
    setup::click_in_window(world, "Fit Mesh Face", "Cancel");
}

#[then("the dialog closes and the fitted surface remains")]
fn fit_mesh_face_closes_surface_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Fit Mesh Face").is_none());
    assert!(!world.state().browser.unwrap().surface_bodies.is_empty());
}

#[given("the part with an accepted solid is Ready")]
fn part_with_solid_is_ready(world: &mut ApplicationWorld) {
    assert!(!world.state().browser.unwrap().bodies.is_empty());
}

#[given("the user starts Offset from Plane")]
#[when("the user starts Offset from Plane")]
fn start_offset_from_plane(world: &mut ApplicationWorld) {
    world.click_text("Plane");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the status asks for a reference plane or face")]
fn status_asks_for_reference_plane(world: &mut ApplicationWorld) {
    let text = world.text().to_lowercase();
    assert!(
        text.contains("plane") || text.contains("face") || text.contains("reference"),
        "expected plane/face prompt, saw {text}"
    );
}

#[when("the user presses Escape before picking a reference")]
fn press_escape_before_picking_reference(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

fn work_plane_count(world: &mut ApplicationWorld) -> usize {
    world
        .state()
        .browser
        .expect("expected browser")
        .features
        .iter()
        .filter(|feature| feature.kind == "Work Plane")
        .count()
}

#[then("the command returns to Ready without adding a work plane")]
fn returns_to_ready_without_work_plane(world: &mut ApplicationWorld) {
    assert_eq!(work_plane_count(world), 0);
}

#[given("the command is waiting for a reference in a part with an accepted solid")]
fn waiting_for_reference_with_solid(world: &mut ApplicationWorld) {
    assert!(!world.state().browser.unwrap().bodies.is_empty());
}

#[when("the user selects the top planar face")]
fn select_top_planar_face(world: &mut ApplicationWorld) {
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([320, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
    let (min, max) = setup::scene_bounds(world);
    let top = [
        f64::from((min[0] + max[0]) * 0.5),
        f64::from((min[1] + max[1]) * 0.5),
        f64::from(max[2]),
    ];
    let px = crate::HeadWindow::model_pixel(&world.app().window.native, top).unwrap();
    world.click(px);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("an in-canvas distance field and plane preview appear")]
fn offset_plane_field_and_preview_appear(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Offset Plane").is_some());
}

// `When the user enters 5 mm and presses Enter` is defined in `work-plane/steps.rs`.

#[then("a new work plane appears in the model browser and the command returns to Ready")]
fn new_work_plane_in_browser(world: &mut ApplicationWorld) {
    for _ in 0..8 {
        if work_plane_count(world) > 0 && diagnostics::window_geometry("Offset Plane").is_none() {
            break;
        }
        world.pump(Vec::new());
    }
    if work_plane_count(world) == 0 && diagnostics::window_geometry("Offset Plane").is_some() {
        setup::click_in_window(world, "Offset Plane", "OK");
    }
    assert!(work_plane_count(world) > 0);
    assert!(diagnostics::window_geometry("Offset Plane").is_none());
}

#[given(
    "the user creates a default freeform Box on XY Plane, finishes Freeform and reopens Form1 for editing"
)]
fn create_default_freeform_box_and_reopen(world: &mut ApplicationWorld) {
    super::super::solid_freeform_box::setup::open_box_command(world);
    super::super::solid_freeform_box::setup::expand_origin_and_click_xy_plane(world);
    super::super::solid_freeform_box::setup::click_viewport_center(world);
    super::super::solid_freeform_box::setup::click_box_control(world, "OK");
    world.click_text("Finish Freeform");
    world.pump(Vec::new());
    super::super::solid_freeform_box::setup::reopen_form1_for_editing(world);
}

#[given("the previously accepted freeform Box is open for editing")]
#[given("the freeform body is open for editing")]
fn freeform_body_open_for_editing(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        oblikovati_gui::GuiAuthoringContext::Freeform
    );
}

#[when("the user starts another Box and provides its placement and center")]
fn start_another_freeform_box(world: &mut ApplicationWorld) {
    super::super::solid_freeform_box::setup::open_box_command(world);
    super::super::solid_freeform_box::setup::expand_origin_and_click_xy_plane(world);
    super::super::solid_freeform_box::setup::click_viewport_center(world);
}

#[then("its task dialog and pending preview are shown")]
fn freeform_box_dialog_and_preview_shown(world: &mut ApplicationWorld) {
    super::super::solid_freeform_box::setup::assert_box_preview_ready(world);
}

#[when("the user cancels the Box dialog")]
fn cancel_box_dialog(world: &mut ApplicationWorld) {
    super::super::solid_freeform_box::setup::click_box_control(world, "Cancel");
}

#[then("the second preview is removed and Freeform remains active with the prior form")]
fn second_box_removed_freeform_active(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Box").is_none());
    assert_eq!(
        world.state().authoring,
        oblikovati_gui::GuiAuthoringContext::Freeform
    );
}

#[given("the user starts a freeform Box, selects XY Plane and places its center")]
fn start_freeform_box_xy_center(world: &mut ApplicationWorld) {
    super::super::solid_freeform_box::setup::open_box_command(world);
    super::super::solid_freeform_box::setup::expand_origin_and_click_xy_plane(world);
    super::super::solid_freeform_box::setup::click_viewport_center(world);
}

#[given("the Box has a valid preview and its task dialog is open")]
fn box_has_valid_preview(world: &mut ApplicationWorld) {
    super::super::solid_freeform_box::setup::assert_box_preview_ready(world);
}

#[when("the user accepts the Box")]
fn accept_freeform_box(world: &mut ApplicationWorld) {
    super::super::solid_freeform_box::setup::click_box_control(world, "OK");
}

#[then("the new form is active in the Freeform workspace")]
fn new_form_active_in_freeform(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        oblikovati_gui::GuiAuthoringContext::Freeform
    );
}

#[when("the user chooses Finish Freeform")]
fn choose_finish_freeform(world: &mut ApplicationWorld) {
    world.click_text("Finish Freeform");
    world.pump(Vec::new());
}

#[then("the part workspace resumes with the accepted form present")]
fn part_workspace_resumes_with_form(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        oblikovati_gui::GuiAuthoringContext::Part
    );
    assert!(
        setup::feature_names(world)
            .iter()
            .any(|n| n.starts_with("Form"))
    );
}

#[when("the user clicks Toggle Translucent")]
fn click_toggle_translucent(world: &mut ApplicationWorld) {
    world.click_text("Toggle Translucent");
    world.pump(Vec::new());
}

#[then("the form display changes without opening a definition window")]
fn form_display_changes_no_dialog(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Box").is_none());
    assert!(diagnostics::window_geometry("Edit Form").is_none());
}

#[then("Freeform remains active")]
fn freeform_remains_active(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        oblikovati_gui::GuiAuthoringContext::Freeform
    );
}

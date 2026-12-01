// SPDX-License-Identifier: GPL-2.0-only
//! BDD step bindings for 3D Sketch `Helical Curve` dialog, parameters, modes, ends, and table.
#[path = "helpers.rs"]
mod helpers;
#[path = "selection.rs"]
mod selection;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiHelicalCurvePreview;

#[given("3D Sketch1 contains no geometry")]
#[given("3D Sketch1 is active and no command is running")]
#[given("3D Sketch1 is active with no geometry and no command running")]
fn sketch1_empty_no_command(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.lines().is_empty() && sketch.helices().is_empty());
    assert!(diagnostics::window_geometry(HELIX_WINDOW).is_none());
}

#[when("the user clicks Helical Curve in the 3D Sketch ribbon's Draw panel")]
fn click_helical_curve_in_draw_panel(world: &mut ApplicationWorld) {
    click_ribbon_helical_curve(world);
}

#[then("a window titled \"Helical Curve\" opens with Helical Shape and Helix Ends tabs")]
fn window_opens_with_tabs(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(HELIX_WINDOW).is_some(),
        "expected Helical Curve window to open"
    );
    find_run_in_window(world, HELIX_WINDOW, "Helical Shape");
    find_run_in_window(world, HELIX_WINDOW, "Helix Ends");
}

#[then("the Helical Curve dialog opens before selecting an axis")]
#[then("the Helical Curve dialog opens")]
fn helical_curve_dialog_opens(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(HELIX_WINDOW).is_some(),
        "expected Helical Curve dialog to be open"
    );
}

#[then("the Definition control defaults to Pitch and Revolution")]
fn definition_defaults_to_pitch_and_revolution(world: &mut ApplicationWorld) {
    find_run_in_window(world, HELIX_WINDOW, "Pitch and Revolution");
}

#[then("Diameter is 10 millimeters")]
fn diameter_is_10mm(world: &mut ApplicationWorld) {
    assert_eq!(input_value_next_to(world, "Diameter"), "10mm");
}

#[then("Height is 10 millimeters and disabled")]
fn height_is_10mm_and_disabled(world: &mut ApplicationWorld) {
    assert_eq!(input_value_next_to(world, "Height"), "10mm");
    assert!(!input_enabled_next_to(world, "Height"));
}

#[then("Pitch is 10 millimeters")]
fn pitch_is_10mm(world: &mut ApplicationWorld) {
    assert_eq!(input_value_next_to(world, "Pitch"), "10mm");
}

#[then("Revolutions is 1.000 ul")]
fn revolutions_is_1_ul(world: &mut ApplicationWorld) {
    assert_eq!(input_value_next_to(world, "Revolutions"), "1.000ul");
}

#[then("Taper is 0 degrees")]
fn taper_is_0_deg(world: &mut ApplicationWorld) {
    assert_eq!(input_value_next_to(world, "Taper"), "0deg");
}

#[then("no Helical Curve child is added to the active 3D sketch")]
#[then("no Helical Curve child is added to 3D Sketch1")]
fn no_helical_curve_child_added(world: &mut ApplicationWorld) {
    assert!(
        active_spatial_sketch(world).helices().is_empty(),
        "expected no Helical Curve in 3D Sketch1"
    );
}

#[then("the dialog closes without adding a Helical Curve child")]
fn dialog_closes_without_adding_helix(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(HELIX_WINDOW).is_none(),
        "expected Helical Curve dialog closed"
    );
    assert!(
        active_spatial_sketch(world).helices().is_empty(),
        "expected no Helical Curve added"
    );
}

#[when("the user clicks the Definition list")]
fn click_definition_list(world: &mut ApplicationWorld) {
    let combo = find_run_in_window(world, HELIX_WINDOW, "Pitch and Revolution");
    wayland_click(world, diagnostics::pointer_pixels(combo.center()));
}

#[then(expr = "the available definitions include {string}")]
fn available_definitions_include(world: &mut ApplicationWorld, name: String) {
    world.expect_text(&name);
}

#[when("the user clicks a start point for the helix axis")]
fn click_helix_axis_start(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .pick_helical_curve_point_for_test(doc, [0.0, 0.0, 0.0]);
    world.pump(Vec::new());
}

#[then("the status prompt requests the end point of the helix axis")]
fn status_prompt_requests_axis_end(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt.unwrap_or_default();
    assert!(
        prompt.to_lowercase().contains("end point"),
        "expected axis end point prompt, got {prompt:?}"
    );
}

#[when("the user clicks an end point for the helix axis")]
fn click_helix_axis_end(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .pick_helical_curve_point_for_test(doc, [0.0, 0.0, 2.0]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the status prompt requests the helix start point")]
fn status_prompt_requests_helix_start(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt.unwrap_or_default();
    assert!(
        prompt.to_lowercase().contains("start point"),
        "expected helix start point prompt, got {prompt:?}"
    );
}

#[then("a dashed purple helix preview appears")]
fn dashed_purple_helix_preview_appears(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .helical_curve_preview
        .expect("expected active helical curve preview");
    assert_eq!(preview.result, GuiHelicalCurvePreview::Ready);
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|ax| is_purple(&ax.color)),
        "expected purple helix preview segments"
    );
}

#[when("the user clicks a helix start point")]
fn click_helix_start_point(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .pick_helical_curve_point_for_test(doc, [1.0, 0.0, 0.0]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the helix preview updates around the selected axis")]
fn helix_preview_updates(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .helical_curve_preview
        .expect("expected updated helical curve preview");
    assert_eq!(preview.result, GuiHelicalCurvePreview::Ready);
    assert_eq!(preview.request.start_point, [1.0, 0.0, 0.0]);
}

#[then("the dialog closes and the helix preview disappears")]
fn dialog_closes_and_preview_disappears(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry(HELIX_WINDOW).is_none());
    assert!(world.state().helical_curve_preview.is_none());
}

#[when("the user clicks the Helix Ends tab")]
fn click_helix_ends_tab(world: &mut ApplicationWorld) {
    let tab = find_run_in_window(world, HELIX_WINDOW, "Helix Ends");
    wayland_click(world, diagnostics::pointer_pixels(tab.center()));
}

#[then("Start and End are set to Natural")]
fn start_and_end_natural(world: &mut ApplicationWorld) {
    let runs = window_runs(world, HELIX_WINDOW);
    let natural_count = runs.iter().filter(|r| r.text == "Natural").count();
    assert!(
        natural_count >= 2,
        "expected Start and End to show Natural, runs: {runs:?}"
    );
}

#[when("the user clicks the Start condition list")]
fn click_start_condition_list(world: &mut ApplicationWorld) {
    let runs = window_runs(world, HELIX_WINDOW);
    let first = runs
        .iter()
        .find(|r| r.text == "Natural")
        .expect("expected Start Natural combo");
    wayland_click(world, diagnostics::pointer_pixels(first.center()));
}

#[then("the available end conditions include \"Natural\" and \"Flat\"")]
fn available_end_conditions_natural_and_flat(world: &mut ApplicationWorld) {
    world.expect_text("Natural");
    world.expect_text("Flat");
}

#[when("the user clicks \"Flat\" in the Start condition list")]
fn click_flat_in_start_list(world: &mut ApplicationWorld) {
    let flat = world.run("Flat").clone();
    wayland_click(world, diagnostics::pointer_pixels(flat.center()));
}

#[then("Transition Angle and Flat Angle become enabled for Start")]
fn start_angles_enabled(world: &mut ApplicationWorld) {
    let runs = window_runs(world, HELIX_WINDOW);
    let idx = runs
        .iter()
        .position(|r| r.text == "TransitionAngle")
        .expect("expected Start Transition Angle");
    assert_eq!(
        runs[idx + 1].alpha,
        u8::MAX,
        "expected Start Transition Angle enabled"
    );
    let fidx = runs
        .iter()
        .position(|r| r.text == "FlatAngle")
        .expect("expected Start Flat Angle");
    assert_eq!(
        runs[fidx + 1].alpha,
        u8::MAX,
        "expected Start Flat Angle enabled"
    );
}

#[then("End remains Natural with its angle controls disabled")]
fn end_remains_natural_disabled(world: &mut ApplicationWorld) {
    let runs = window_runs(world, HELIX_WINDOW);
    assert!(runs.iter().any(|r| r.text == "Natural"));
    let tidx = runs
        .iter()
        .rposition(|r| r.text == "TransitionAngle")
        .expect("expected End Transition Angle");
    assert!(
        runs[tidx + 1].alpha < u8::MAX,
        "expected End Transition Angle disabled"
    );
    let fidx = runs
        .iter()
        .rposition(|r| r.text == "FlatAngle")
        .expect("expected End Flat Angle");
    assert!(
        runs[fidx + 1].alpha < u8::MAX,
        "expected End Flat Angle disabled"
    );
}

#[when("the user clicks the End condition list")]
fn click_end_condition_list(world: &mut ApplicationWorld) {
    let runs = window_runs(world, HELIX_WINDOW);
    let end_combo = runs
        .iter()
        .rfind(|r| r.text == "Natural")
        .expect("expected End Natural combo");
    wayland_click(world, diagnostics::pointer_pixels(end_combo.center()));
}

#[when("the user clicks \"Flat\" in the End condition list")]
fn click_flat_in_end_list(world: &mut ApplicationWorld) {
    let runs = window_runs(world, "##Combo_00");
    let flat = runs
        .iter()
        .find(|r| r.text == "Flat")
        .cloned()
        .unwrap_or_else(|| world.run("Flat").clone());
    wayland_click(world, diagnostics::pointer_pixels(flat.center()));
}

#[then("Transition Angle and Flat Angle become enabled for End")]
fn end_angles_enabled(world: &mut ApplicationWorld) {
    let runs = window_runs(world, HELIX_WINDOW);
    let tidx = runs
        .iter()
        .rposition(|r| r.text == "TransitionAngle")
        .expect("expected End Transition Angle");
    assert_eq!(
        runs[tidx + 1].alpha,
        u8::MAX,
        "expected End Transition Angle enabled"
    );
    let fidx = runs
        .iter()
        .rposition(|r| r.text == "FlatAngle")
        .expect("expected End Flat Angle");
    assert_eq!(
        runs[fidx + 1].alpha,
        u8::MAX,
        "expected End Flat Angle enabled"
    );
}

#[when("the user selects the start and end points of a helix axis")]
fn select_helix_axis_start_and_end(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    for pt in [[0.0, 0.0, 0.0], [0.0, 0.0, 2.0]] {
        world.app().owner.pick_helical_curve_point_for_test(doc, pt);
        world.pump(Vec::new());
    }
}

#[when("the user selects a helix start point")]
fn select_helix_start_point(world: &mut ApplicationWorld) {
    click_helix_start_point(world);
}

#[then("a helix preview is active on the Helical Shape tab")]
fn helix_preview_active_on_shape_tab(world: &mut ApplicationWorld) {
    dashed_purple_helix_preview_appears(world);
}

#[when(expr = "the user clicks {string} in Definition")]
fn click_definition_choice(world: &mut ApplicationWorld, choice: String) {
    click_definition_list(world);
    let needle = compact(&choice);
    let item = world
        .frame
        .runs
        .iter()
        .rfind(|r| r.text == needle)
        .cloned()
        .unwrap_or_else(|| world.run(&choice).clone());
    wayland_click(world, diagnostics::pointer_pixels(item.center()));
    world.pump(Vec::new());
}

#[then("Height becomes enabled")]
fn height_becomes_enabled(world: &mut ApplicationWorld) {
    assert!(input_enabled_next_to(world, "Height"));
}

#[then("Revolutions becomes disabled")]
fn revolutions_becomes_disabled(world: &mut ApplicationWorld) {
    assert!(!input_enabled_next_to(world, "Revolutions"));
}

#[then("Height becomes enabled at 10 millimeters")]
fn height_enabled_at_10mm(world: &mut ApplicationWorld) {
    assert!(input_enabled_next_to(world, "Height"));
    assert_eq!(input_value_next_to(world, "Height"), "10mm");
}

#[then("Pitch becomes disabled at 10000 millimeters")]
fn pitch_disabled_at_10000mm(world: &mut ApplicationWorld) {
    assert!(!input_enabled_next_to(world, "Pitch"));
    assert_eq!(input_value_next_to(world, "Pitch"), "10000mm");
}

#[then("Revolutions remains enabled at 1.000 ul")]
fn revolutions_remains_enabled_at_1_ul(world: &mut ApplicationWorld) {
    assert!(input_enabled_next_to(world, "Revolutions"));
    assert_eq!(input_value_next_to(world, "Revolutions"), "1.000ul");
}

#[then("Taper remains enabled at 0 degrees")]
fn taper_remains_enabled_at_0_deg(world: &mut ApplicationWorld) {
    assert!(input_enabled_next_to(world, "Taper"));
    assert_eq!(input_value_next_to(world, "Taper"), "0deg");
}

#[then("Pitch changes to 10000 millimeters")]
fn pitch_changes_to_10000mm(world: &mut ApplicationWorld) {
    assert_eq!(input_value_next_to(world, "Pitch"), "10000mm");
}

#[then("Height remains disabled")]
fn height_remains_disabled(world: &mut ApplicationWorld) {
    assert!(!input_enabled_next_to(world, "Height"));
}

#[then("Taper becomes disabled")]
fn taper_becomes_disabled(world: &mut ApplicationWorld) {
    assert!(!input_enabled_next_to(world, "Taper"));
}

#[then("a dotted axis guide is visible in the viewport")]
fn dotted_axis_guide_visible(world: &mut ApplicationWorld) {
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().filter(|ax| is_axis_gray(&ax.color)).count() >= 4,
        "expected dotted axis guide segments in viewport"
    );
}

#[when("the user clicks the right-hand icon in the Type group")]
fn click_variable_type_icon(world: &mut ApplicationWorld) {
    let btn = find_run_in_window(world, HELIX_WINDOW, "Variable");
    wayland_click(world, diagnostics::pointer_pixels(btn.center()));
}

#[then("the parameters appear in a table with Pitch, Revolutions, Diameter, and Height columns")]
fn parameters_appear_in_table(world: &mut ApplicationWorld) {
    for col in ["Pitch", "Revolutions", "Diameter", "Height"] {
        find_run_in_window(world, HELIX_WINDOW, col);
    }
}

#[then("the table contains two parameter rows")]
fn table_contains_two_rows(world: &mut ApplicationWorld) {
    let runs = window_runs(world, HELIX_WINDOW);
    let rev_rows = runs.iter().filter(|r| r.text == "1.000ul").count();
    assert_eq!(rev_rows, 2, "expected 2 parameter rows, runs: {runs:?}");
}

#[then("a \"Click to add\" entry appears below the rows")]
#[then("another \"Click to add\" entry remains below the rows")]
fn click_to_add_entry_visible(world: &mut ApplicationWorld) {
    find_run_in_window(world, HELIX_WINDOW, "Click to add");
}

#[when("the user clicks \"Click to add\"")]
fn click_click_to_add(world: &mut ApplicationWorld) {
    let btn = find_run_in_window(world, HELIX_WINDOW, "Click to add");
    wayland_click(world, diagnostics::pointer_pixels(btn.center()));
}

#[then("a third parameter row appears")]
fn third_parameter_row_appears(world: &mut ApplicationWorld) {
    let runs = window_runs(world, HELIX_WINDOW);
    let rev_rows = runs.iter().filter(|r| r.text == "1.000ul").count();
    assert_eq!(rev_rows, 3, "expected 3 parameter rows, runs: {runs:?}");
}

#[then("the Helical Curve dialog is open in table form")]
fn dialog_open_in_table_form(world: &mut ApplicationWorld) {
    parameters_appear_in_table(world);
}

#[when("the user double-clicks a Pitch cell")]
fn double_click_pitch_cell(world: &mut ApplicationWorld) {
    let runs = window_runs(world, HELIX_WINDOW);
    let cell = runs
        .iter()
        .find(|r| r.text == "10mm")
        .expect("expected a Pitch cell in table");
    wayland_double_click(world, diagnostics::pointer_pixels(cell.center()));
    assert!(
        spatial_state(world).helix.table_cell_editing,
        "expected Pitch cell to enter edit mode"
    );
}

#[then("the Helical Curve dialog remains open with the table visible")]
fn dialog_remains_open_with_table(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(HELIX_WINDOW).is_some());
    parameters_appear_in_table(world);
    assert!(
        !spatial_state(world).helix.table_cell_editing,
        "expected cell edit mode cleared by first Escape"
    );
}

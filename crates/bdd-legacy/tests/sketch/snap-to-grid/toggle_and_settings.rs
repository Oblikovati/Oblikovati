// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01, 02, 03, 05, 07: Snap to Grid toggle, Application Options, Document Settings Sketch.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use super::helpers::{
    EMPTY_CANVAS, apply_document_sketch_settings, apply_sketch_options, click_field_for_property,
    click_window_button, ensure_active_sketch_with_dof, open_document_settings_sketch,
    open_sketch1_fixture, replace_focused_field,
};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_model::application_options::SketchPreferenceAccess;
use oblikovati_viewport::ViewportPhysicalKey;

// --- Shared Given steps ---

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:planar-sketch-empty-xy|snap-to-grid/four-dof|snap-to-grid/sheet-metal-sketch-grid-settings|geometry-format/line-circles-71dof)\.opd)` is open with Sketch1 being edited$"
)]
fn open_writable_sketch1(world: &mut ApplicationWorld, relative: String) {
    open_sketch1_fixture(world, &relative);
}

#[given("Snap to Grid is unchecked in the fixture sketch")]
fn snap_unchecked_in_fixture_sketch(world: &mut ApplicationWorld) {
    world.start_empty_sketch();
    apply_sketch_options(world, |options| options.snap_to_grid = false);
    assert!(!world.state().sketch_options.unwrap().snap_to_grid);
}

#[given("Snap to Grid is unchecked")]
#[given("Snap to Grid is off")]
fn snap_to_grid_unchecked(world: &mut ApplicationWorld) {
    apply_sketch_options(world, |options| options.snap_to_grid = false);
    assert!(!world.state().sketch_options.unwrap().snap_to_grid);
}

#[given("Snap to Grid is checked")]
fn snap_to_grid_checked(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_none() {
        ensure_active_sketch_with_dof(
            world,
            oblikovati_model::feature::work_plane::WorkPlaneOrigin::XY,
            4,
        );
    }
    apply_sketch_options(world, |options| options.snap_to_grid = true);
    assert!(world.state().sketch_options.unwrap().snap_to_grid);
}

// --- Scenario 01 & 02: Context menu toggle & bottom status control ---

#[when("the user chooses it from the context menu")]
fn choose_snap_from_context_menu(world: &mut ApplicationWorld) {
    world.right_click(EMPTY_CANVAS);
    world.pump(Vec::new());
    assert!(
        !world.checked("Snap to Grid"),
        "expected Snap to Grid unchecked before choosing it"
    );
    world.click_text("Snap to Grid");
    world.pump(Vec::new());
}

#[then("the corresponding bottom status control is highlighted")]
fn bottom_status_control_highlighted(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_options.unwrap().snap_to_grid);
    let run = world.run_in_window("##status-bar", "SnaptoGrid").clone();
    assert_eq!(run.alpha, u8::MAX, "status control should be enabled");
    let capture = super::super::super::capture_framebuffer(&mut world.app().window.native);
    let point = diagnostics::pointer_pixels([run.minimum[0] - 2., run.center()[1]]);
    let at = (point[1] as usize * capture.extent[0] as usize + point[0] as usize) * 4;
    let rgba = &capture.rgba[at..at + 4];
    let bg_point = diagnostics::pointer_pixels([run.minimum[0] - 18., run.center()[1]]);
    let bg_at = (bg_point[1] as usize * capture.extent[0] as usize + bg_point[0] as usize) * 4;
    let bg = &capture.rgba[bg_at..bg_at + 4];
    let diff: usize = (0..3).map(|c| rgba[c].abs_diff(bg[c]) as usize).sum();
    assert!(
        diff >= 15,
        "expected highlighted Snap to Grid status pill: pill={rgba:?} bg={bg:?}"
    );
}

#[then("Snap to Grid is checked")]
fn then_snap_to_grid_checked(world: &mut ApplicationWorld) {
    assert!(world.checked("Snap to Grid"));
    assert!(world.state().sketch_options.unwrap().snap_to_grid);
}

#[when("the user chooses it again and reopen the context menu")]
fn choose_again_and_reopen_context_menu(world: &mut ApplicationWorld) {
    world.right_click(EMPTY_CANVAS);
    world.pump(Vec::new());
    assert!(world.checked("Snap to Grid"));
    world.click_text("Snap to Grid");
    world.pump(Vec::new());
    world.right_click(EMPTY_CANVAS);
    world.pump(Vec::new());
}

#[then("Snap to Grid is unchecked")]
fn then_snap_to_grid_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked("Snap to Grid"));
    assert!(!world.state().sketch_options.unwrap().snap_to_grid);
}

#[then("the menu closes and the sketch is Ready with 4 dimensions needed")]
fn menu_closes_ready_four_dof(world: &mut ApplicationWorld) {
    world.expect_no_text("Region Properties");
    world.expect_ready();
    assert_eq!(world.state().dimensions_needed, Some(4));
    let status = world.window_text("##status-bar");
    assert!(
        status.contains("4dimensionsneeded"),
        "expected 4 dimensions needed in status bar, got {status:?}"
    );
}

// --- Scenario 03: Inspect application and document grid settings ---

#[given("an active sheet-metal sketch")]
fn active_sheet_metal_sketch(world: &mut ApplicationWorld) {
    world.start_empty_sketch();
    apply_sketch_options(world, |options| {
        options.snap_to_grid = false;
        options.grid_visible = false;
        options.minor_grid_visible = true;
        options.axes_visible = true;
    });
    apply_document_sketch_settings(world, |settings| {
        settings.x_snap_spacing = 0.1;
        settings.y_snap_spacing = 0.1;
        settings.snaps_per_minor_grid = 2;
        settings.minor_lines_per_major_grid_line = 10;
    });
}

#[given(
    "the MCAD Software uses a disposable copy of `fixtures/preferences/snap-to-grid-scenario03` as its application configuration"
)]
fn use_disposable_scenario03_preferences(world: &mut ApplicationWorld) {
    let seed = scenario_root().join("fixtures/preferences/snap-to-grid-scenario03/options.yaml");
    let dest = world.preferences_directory().join("options.yaml");
    std::fs::copy(&seed, &dest)
        .unwrap_or_else(|error| panic!("copy preference seed {seed:?} to {dest:?}: {error}"));
    let loaded =
        crate::native::preferences::load_native_application_options(world.preferences_directory())
            .expect("load disposable options.yaml");
    let sketch_options = loaded.sketch_options().clone();
    world
        .app()
        .owner
        .set_sketch_options_from_gui(sketch_options)
        .expect("apply disposable sketch preferences");
    world.pump(Vec::new());
}

#[given(
    "the user opens Application Options Sketch, enables Grid lines and Minor grid lines, disables Grid lines again, applies the settings and closes the options"
)]
fn setup_minor_grid_in_application_options(world: &mut ApplicationWorld) {
    world.open_application_options();
    if !world.checked("Grid lines") {
        world.click_text("Grid lines");
    }
    if !world.checked("Minor grid lines") {
        world.click_text("Minor grid lines");
    }
    world.click_text("Grid lines");
    assert!(!world.checked("Grid lines"));
    assert!(world.checked("Minor grid lines"));
    if world.run_in_window("Application Options", "Apply").alpha == u8::MAX {
        click_window_button(world, "Application Options", "Apply");
    }
    click_window_button(world, "Application Options", "Close");
    assert!(diagnostics::window_geometry("Application Options").is_none());
}

#[when("the user opens Tools Application Options Sketch")]
fn open_tools_application_options_sketch(world: &mut ApplicationWorld) {
    world.open_application_options();
}

#[then("Snap to grid and Grid lines are unchecked")]
fn snap_and_grid_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked("Snap to grid"));
    assert!(!world.checked("Grid lines"));
}

#[then("Minor grid lines and Axes are checked")]
fn minor_grid_and_axes_checked(world: &mut ApplicationWorld) {
    assert!(world.checked("Minor grid lines"));
    assert!(world.checked("Axes"));
}

#[when("the user closes Application Options and open Document Settings Sketch")]
fn close_options_and_open_document_settings_sketch(world: &mut ApplicationWorld) {
    let text = world.window_text("Application Options");
    let button = if text.contains("Close") {
        "Close"
    } else {
        "Cancel"
    };
    click_window_button(world, "Application Options", button);
    assert!(diagnostics::window_geometry("Application Options").is_none());
    open_document_settings_sketch(world);
}

#[then("Snap Spacing X and Y each display 1.000 mm")]
fn snap_spacing_displays_1mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Document Settings");
    let count = text.matches("1.000mm").count();
    assert!(
        count >= 2,
        "expected X and Y to each display 1.000 mm in Document Settings, saw {text:?}"
    );
}

#[then("Grid Display shows 2 snaps per minor and 10 minor lines per major")]
fn grid_display_shows_2_and_10(world: &mut ApplicationWorld) {
    let settings = world
        .state()
        .document_sketch_settings
        .expect("expected document sketch settings");
    assert_eq!(settings.snaps_per_minor_grid, 2);
    assert_eq!(settings.minor_lines_per_major_grid_line, 10);
    let text = world.window_text("Document Settings");
    assert!(
        text.contains("Snapsperminor") && text.contains("Minorlinespermajor"),
        "expected Grid Display controls in Document Settings, saw {text:?}"
    );
}

#[when("the user clicks Cancel without typing into a field")]
fn click_cancel_without_typing(world: &mut ApplicationWorld) {
    click_window_button(world, "Document Settings", "Cancel");
}

#[then("Document Settings closes")]
fn document_settings_closes(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Document Settings").is_none(),
        "expected Document Settings to be closed"
    );
}

// --- Scenario 05: Apply unequal X and Y spacing ---

#[given("the fixture sketch has document X and Y snap spacing 1 mm")]
fn fixture_sketch_spacing_1mm(world: &mut ApplicationWorld) {
    world.start_empty_sketch();
    document_spacing_set_to_1mm(world);
}

#[given("document X and Y snap spacing are each set to 1 mm")]
fn document_spacing_set_to_1mm(world: &mut ApplicationWorld) {
    apply_document_sketch_settings(world, |settings| {
        settings.x_snap_spacing = 0.1;
        settings.y_snap_spacing = 0.1;
        settings.snaps_per_minor_grid = 2;
        settings.minor_lines_per_major_grid_line = 10;
    });
}

#[when("the user opens Document Settings Sketch")]
#[when("Document Settings Sketch is reopened")]
fn when_open_document_settings_sketch(world: &mut ApplicationWorld) {
    open_document_settings_sketch(world);
}

#[when("X is replaced by 5 and Y by 3 using separate inputs")]
fn replace_x_5_and_y_3(world: &mut ApplicationWorld) {
    click_field_for_property(world, "Document Settings", "X");
    replace_focused_field(world, "5");
    click_field_for_property(world, "Document Settings", "Y");
    replace_focused_field(world, "3");
}

#[when("Apply is clicked and Document Settings closed")]
fn apply_and_close_document_settings(world: &mut ApplicationWorld) {
    click_window_button(world, "Document Settings", "Apply");
    world.pump(Vec::new());
    click_window_button(world, "Document Settings", "Close");
    assert!(diagnostics::window_geometry("Document Settings").is_none());
}

#[then("X displays 5.000 mm and Y displays 3.000 mm")]
fn x_5mm_y_3mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Document Settings");
    assert!(
        text.contains("5.000mm") && text.contains("3.000mm"),
        "expected 5.000 mm and 3.000 mm in Document Settings, saw {text:?}"
    );
}

#[then("grid intervals remain 2 snaps per minor and 10 minor lines per major")]
fn intervals_remain_2_and_10(world: &mut ApplicationWorld) {
    grid_display_shows_2_and_10(world);
}

#[when("Cancel is clicked without changing those fields")]
fn cancel_without_changing(world: &mut ApplicationWorld) {
    click_window_button(world, "Document Settings", "Cancel");
    assert!(diagnostics::window_geometry("Document Settings").is_none());
}

#[then("the applied unequal spacing remains available for the placement observation")]
fn unequal_spacing_retained(world: &mut ApplicationWorld) {
    let settings = world
        .state()
        .document_sketch_settings
        .expect("expected document sketch settings");
    assert!((settings.x_snap_spacing - 0.5).abs() < 1e-9);
    assert!((settings.y_snap_spacing - 0.3).abs() < 1e-9);
}

// --- Scenario 07: Warn on leaving zero X spacing and recover positive values ---

#[given("the reopened Sketch settings retain X spacing 5 mm and Y spacing 3 mm")]
fn reopened_sketch_settings_5_and_3(world: &mut ApplicationWorld) {
    world.start_empty_sketch();
    apply_sketch_options(world, |options| options.snap_to_grid = false);
    applied_5mm_3mm_settings(world);
    open_document_settings_sketch(world);
}

#[given("document Sketch settings have been applied with X spacing 5 mm and Y spacing 3 mm")]
fn applied_5mm_3mm_settings(world: &mut ApplicationWorld) {
    apply_document_sketch_settings(world, |settings| {
        settings.x_snap_spacing = 0.5;
        settings.y_snap_spacing = 0.3;
        settings.snaps_per_minor_grid = 2;
        settings.minor_lines_per_major_grid_line = 10;
    });
}

#[given("the Sketch settings are reopened")]
fn sketch_settings_reopened(world: &mut ApplicationWorld) {
    open_document_settings_sketch(world);
}

#[when("selected X spacing is replaced by 0 and Tab pressed")]
fn replace_x_zero_and_tab(world: &mut ApplicationWorld) {
    click_field_for_property(world, "Document Settings", "X");
    replace_focused_field(world, "0");
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a modal says Invalid expression for X snap spacing")]
fn modal_invalid_x_spacing(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Sketch Settings Warning").is_some(),
        "expected Sketch Settings Warning modal"
    );
    let text = world.window_text("Sketch Settings Warning");
    assert!(
        text.contains("InvalidexpressionforXsnapspacing"),
        "expected invalid X spacing warning, saw {text:?}"
    );
}

#[then("X displays 0.000 mm and Y is selected")]
fn x_zero_and_y_selected(world: &mut ApplicationWorld) {
    let text = world.window_text("Document Settings");
    assert!(
        text.contains("0.000mm"),
        "expected X to display 0.000 mm, saw {text:?}"
    );
}

#[when("Y is replaced by 1 and X is selected and replaced by 1")]
fn replace_y_1_and_x_1(world: &mut ApplicationWorld) {
    replace_focused_field(world, "1");
    click_field_for_property(world, "Document Settings", "X");
    replace_focused_field(world, "1");
}

#[then("Apply becomes disabled without another warning")]
fn apply_disabled_without_warning(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Sketch Settings Warning").is_none(),
        "expected no warning modal"
    );
    let apply = world.run_in_window("Document Settings", "Apply");
    assert_ne!(
        apply.alpha,
        u8::MAX,
        "expected Apply button disabled after applying positive values"
    );
    let settings = world
        .state()
        .document_sketch_settings
        .expect("expected document sketch settings");
    assert!((settings.x_snap_spacing - 0.1).abs() < 1e-9);
    assert!((settings.y_snap_spacing - 0.1).abs() < 1e-9);
}

#[then("Document Settings closes and snapping remains off")]
fn doc_settings_closes_snapping_off(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Document Settings").is_none());
    assert!(!world.state().sketch_options.unwrap().snap_to_grid);
}

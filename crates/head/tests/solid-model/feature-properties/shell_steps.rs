// SPDX-License-Identifier: GPL-2.0-only
//! Rule 1 core shared-shell scenarios for Extrude and Revolve Properties.
use super::super::super::*;
use super::setup;
use cucumber::{given, then, when};

#[given("the part contains one finished closed rectangular sketch without an existing feature")]
fn one_finished_rectangular_sketch(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(state.active_sketch.is_none());
    let browser = state.browser.unwrap();
    assert_eq!(browser.sketches.len(), 1);
    assert!(browser.features.is_empty());
}

// Command startup (`When the user starts ...`) is routed by `command_matrix::enter_matrix_command`.

#[then("a Properties tab is visible with the active command identified below the tab strip")]
fn properties_tab_and_command_identity(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    let text = world::squeezed(&world.window_text(window));
    if window == "Extrude" {
        assert!(
            text.contains("NewExtrusion") || text.contains("Extrude"),
            "expected Extrude command identity, saw {text}"
        );
    } else {
        assert!(
            text.contains("NewRevolution") || text.contains("Revolution"),
            "expected Revolution command identity, saw {text}"
        );
    }
}

#[then("the panel shows Input Geometry, Behavior, Output and Advanced Properties in that order")]
fn four_groups_in_order(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    let ys: Vec<f32> = ["InputGeometry", "Behavior", "Output", "AdvancedProperties"]
        .into_iter()
        .map(|label| world.run_in_window(window, label).center()[1])
        .collect();
    assert!(
        ys.windows(2).all(|pair| pair[0] < pair[1]),
        "expected groups in vertical order in {window}: {ys:?}"
    );
}

#[then("OK and Cancel are grouped at the lower left with Apply and create new at the lower right")]
fn footer_ok_cancel_and_apply_new(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    let ok = world.run_in_window(window, "OK").center();
    let cancel = world.run_in_window(window, "Cancel").center();
    let plus = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text == "+" && (run.center()[1] - ok[1]).abs() < 6.)
        .map(|run| run.center())
        .next()
        .unwrap_or_else(|| panic!("expected footer (+) button in {window}"));
    assert!(ok[0] < cancel[0], "OK should be left of Cancel");
    assert!(cancel[0] < plus[0], "Cancel should be left of footer +");
}

#[then("the viewport remains visible for geometry selection and preview")]
fn viewport_remains_visible(world: &mut ApplicationWorld) {
    let viewport = workspace_layout::dockspace_native::viewport(world);
    assert!(viewport[2] > viewport[0] + 200);
    assert!(viewport[3] > viewport[1] + 200);
}

#[then("the model browser has no new committed feature")]
fn browser_has_no_committed_feature(world: &mut ApplicationWorld) {
    assert!(setup::feature_names(world).is_empty());
}

#[given(regex = r"^the user creates and accepts (Extrusion1|Revolution1) from Sketch1 (.+)$")]
fn create_and_accept_feature_from_sketch1(
    world: &mut ApplicationWorld,
    feature: String,
    _setup_note: String,
) {
    if feature == "Extrusion1" {
        world.click_text("Extrude");
        world.pump(Vec::new());
        setup::click_in_window(world, "Extrude", "OK");
    } else {
        world.click_text("Revolve");
        world.pump(Vec::new());
        setup::pick_revolve_bottom_axis(world);
        setup::click_in_window(world, "Revolution", "OK");
    }
    assert!(
        setup::feature_names(world)
            .iter()
            .any(|name| name == &feature),
        "expected {feature} in browser, saw {:?}",
        setup::feature_names(world)
    );
}

#[when(regex = r"^the user chooses Edit Feature on (Extrusion1|Revolution1) in the model browser$")]
fn choose_edit_feature_in_browser(world: &mut ApplicationWorld, feature: String) {
    setup::open_feature_edit_from_browser(world, &feature);
}

#[then(
    regex = r"^the Properties panel identifies (Extrusion1|Revolution1) followed by Sketch1 in its breadcrumb$"
)]
fn breadcrumb_shows_feature_and_sketch1(world: &mut ApplicationWorld, feature: String) {
    let window = setup::panel_window_for(&feature);
    let text = world::squeezed(&world.window_text(window));
    assert!(
        text.contains(&format!("{feature}›Sketch1")),
        "expected breadcrumb {feature}›Sketch1 in {window}, saw {text}"
    );
}

#[then(
    regex = r"^the stored input selections and (distance and taper|angle and direction) are shown$"
)]
fn stored_inputs_and_values_shown(world: &mut ApplicationWorld, kind: String) {
    let window = setup::active_properties_window();
    let text = world::squeezed(&world.window_text(window));
    assert!(text.contains("1Profile"), "expected 1Profile, saw {text}");
    if kind == "distance and taper" {
        assert!(text.contains("DistanceA"), "expected DistanceA, saw {text}");
        assert!(text.contains("TaperA"), "expected TaperA, saw {text}");
    } else {
        assert!(text.contains("1Axis"), "expected 1Axis, saw {text}");
        assert!(text.contains("AngleA"), "expected AngleA, saw {text}");
        assert!(text.contains("Direction"), "expected Direction, saw {text}");
    }
}

#[then("the viewport shows the edit preview")]
fn viewport_shows_edit_preview(world: &mut ApplicationWorld) {
    assert!(!world.app().window.scene_triangles.is_empty());
}

#[then("Properties closes and the accepted feature remains in the model browser")]
fn properties_closes_and_feature_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Extrude").is_none());
    assert!(diagnostics::window_geometry("Revolution").is_none());
    assert_eq!(setup::feature_names(world).len(), 1);
}

#[given(
    regex = r"^(Extrude|Revolve) Properties is open with a valid preview and Advanced Properties expanded$"
)]
fn open_properties_with_advanced_expanded(world: &mut ApplicationWorld, command: String) {
    world.click_text(&command);
    world.pump(Vec::new());
    let window = setup::panel_window_for(&command);
    world.run_in_window(window, "AdvancedProperties");
    world.run_in_window(window, "MatchShape");
}

#[given("the rectangular sketch profile is selected")]
fn rectangular_sketch_profile_is_selected(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    world.run_in_window(window, "1Profile");
}

#[when("the user clicks the Advanced Properties disclosure control")]
fn click_advanced_properties_disclosure(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    setup::click_in_window(world, window, "AdvancedProperties");
}

#[then("its rows are hidden while the heading and action footer remain visible")]
fn advanced_rows_hidden_footer_visible(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    let text = world::squeezed(&world.window_text(window));
    assert!(
        !text.contains("MatchShape"),
        "expected MatchShape hidden, saw {text}"
    );
    world.run_in_window(window, "AdvancedProperties");
    world.run_in_window(window, "OK");
    world.run_in_window(window, "Cancel");
}

#[then("the existing preview and confirmation state stay unchanged")]
fn preview_and_confirmation_unchanged(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    assert!(!world.app().window.scene_triangles.is_empty());
    assert!(world.run_in_window(window, "OK").alpha == u8::MAX);
}

#[when("the user expands the group again")]
fn expand_advanced_properties_again(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    setup::click_in_window(world, window, "AdvancedProperties");
}

#[then("its previous values and enabled states are restored")]
fn advanced_values_restored(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    world.run_in_window(window, "MatchShape");
    assert!(world.run_in_window(window, "OK").alpha == u8::MAX);
}

#[given(
    regex = r"^(Extrude|Revolve) Properties has a valid editable (Distance A|Angle A) and its required geometry$"
)]
fn open_properties_with_editable_field(
    world: &mut ApplicationWorld,
    command: String,
    _field: String,
) {
    world.click_text(&command);
    world.pump(Vec::new());
    if command == "Revolve" {
        setup::click_in_window(world, "Revolution", "Angle");
    }
}

#[when(regex = r"^the user replaces (Distance A|Angle A) with 0$")]
fn replace_field_with_zero(world: &mut ApplicationWorld, field: String) {
    if field == "Distance A" {
        setup::replace_extrude_distance_a(world, "0");
    } else {
        setup::replace_revolve_angle_a(world, "0");
    }
}

#[then("the invalid field is marked in red and OK is disabled")]
fn invalid_field_marked_red_and_ok_disabled(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    assert!(
        world.run_in_window(window, "OK").alpha < 200,
        "expected OK disabled for zero input in {window}"
    );
    let text = world::squeezed(&world.window_text(window));
    assert!(
        text.contains("Invaliddistance") || text.contains('!') || text.contains("OutofRange"),
        "expected validation error indicator in {window}, saw {text}"
    );
}

#[when("the user enters 90 degrees in Angle A")]
fn enter_valid_angle_a(world: &mut ApplicationWorld) {
    setup::replace_revolve_angle_a(world, "90 deg");
}

#[then("the error clears, the preview updates and OK becomes enabled")]
fn error_clears_preview_updates_ok_enabled(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    assert_eq!(
        world.run_in_window(window, "OK").alpha,
        u8::MAX,
        "expected OK enabled after valid value in {window}"
    );
    assert!(!world.app().window.scene_triangles.is_empty());
}

#[given(
    regex = r"^a fresh copy of `fixtures/cad/revolve/revolve-profile\.opd` is open and (Extrude|Revolve) Properties is active$"
)]
fn open_revolve_profile_and_activate_properties(world: &mut ApplicationWorld, command: String) {
    setup::open_fixture_copy(world, "fixtures/cad/revolve/revolve-profile.opd");
    world.click_text(&command);
    world.pump(Vec::new());
}

#[given("Hide Presets is checked and no preset is selected")]
fn hide_presets_checked_no_preset(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    assert!(!world::squeezed(&world.window_text(window)).contains("NoPreset"));
    setup::open_advanced_settings_menu(world, window);
    assert!(world.checked_run(setup::popup_row(world, "HidePresets")));
}

#[when("the user clears Hide Presets in Advanced Settings")]
fn clear_hide_presets(world: &mut ApplicationWorld) {
    setup::click_popup_row(world, "HidePresets");
}

#[then(
    "a No Preset selector, add button and management button appear between the breadcrumb and Input Geometry"
)]
fn preset_row_appears_between_breadcrumb_and_input_geometry(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    let preset = world.run_in_window(window, "NoPreset").center();
    let input_geom = world.run_in_window(window, "InputGeometry").center();
    assert!(
        preset[1] < input_geom[1],
        "preset row must be above Input Geometry"
    );
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text == "+" && (run.center()[1] - preset[1]).abs() < 6.),
        "expected preset add (+) button on preset row"
    );
}

#[when("the user opens preset management")]
fn open_preset_management_menu(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    let row = world.run_in_window(window, "NoPreset").center();
    let (origin, size) = diagnostics::window_geometry(window).unwrap();
    let gear = diagnostics::pointer_pixels([origin[0] + size[0] - 20., row[1]]);
    world.hover(gear);
    world.click(gear);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Save Current, Rename Current and Delete Current are disabled")]
fn preset_current_actions_disabled(world: &mut ApplicationWorld) {
    for label in ["SaveCurrent", "RenameCurrent", "DeleteCurrent"] {
        assert!(
            setup::popup_row(world, label).alpha < 200,
            "expected {label} disabled when no preset is selected"
        );
    }
}

// `Sort Order offers Recently Used, Date Created, Alphanumeric and Last Modified` is defined in `hole/presets_and_sketch.rs`.

#[then("the new-command default offers Last Used, Use Current Preset and No Preset")]
fn new_command_default_offers_all_three(world: &mut ApplicationWorld) {
    for label in ["LastUsed", "UseCurrentPreset", "NoPreset"] {
        setup::popup_row(world, label);
    }
}

// `Use Current Preset is disabled` is defined in `hole/presets_and_sketch.rs`.

#[then("Recently Used and No Preset are checked in their respective groups in a clean profile")]
fn default_preset_checks_clean_profile(world: &mut ApplicationWorld) {
    assert!(world.checked_run(setup::popup_row(world, "RecentlyUsed")));
    assert!(world.checked_run(setup::popup_row(world, "NoPreset")));
}

#[when("the user clicks the panel header")]
fn click_panel_header(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    let ([left, top], [width, _]) = diagnostics::window_geometry(window).unwrap();
    world.click(diagnostics::pointer_pixels([
        left + width * 0.35,
        top + 10.,
    ]));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the management menu closes and Properties remains open")]
fn management_menu_closes_panel_stays_open(world: &mut ApplicationWorld) {
    assert!(
        !world
            .frame
            .runs
            .iter()
            .any(|row| row.text == "SortOrder" && world.frame.is_popup_row(row))
    );
    let _ = setup::active_properties_window();
}

#[when("the user checks Hide Presets again")]
fn check_hide_presets_again(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    setup::open_advanced_settings_menu(world, window);
    setup::click_popup_row(world, "HidePresets");
}

#[then("the entire preset row is hidden")]
fn preset_row_is_hidden(world: &mut ApplicationWorld) {
    let window = setup::active_properties_window();
    assert!(!world::squeezed(&world.window_text(window)).contains("NoPreset"));
}

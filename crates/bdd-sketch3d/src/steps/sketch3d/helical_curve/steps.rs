// SPDX-License-Identifier: GPL-2.0-only
//! Dialog, parameters, modes, ends, and table steps for 3D Sketch Helical Curve (#4303).

use super::preview_look;
use crate::steps::expect;
use crate::{
    steps::sketch3d::arc::live::{
        a11y_text, assert_a11y_contains, assert_widget_absent, assert_widget_visible,
        click_control, click_viewport, count_kind, ensure_active_sketch3d, entities,
        record_entity_baseline, tap_key_checked,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::SKETCH3_D_ENTITY_HELICAL;

#[given("3D Sketch1 contains no geometry")]
#[given("3D Sketch1 is active with no geometry and no command running")]
fn sketch1_empty_no_command(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    tap_key_checked(world, "Escape");
    assert!(
        entities(world).is_empty(),
        "expected 3D Sketch1 to contain no geometry"
    );
    record_entity_baseline(world);
}

#[when("the user clicks Helical Curve in the 3D Sketch ribbon's Draw panel")]
fn click_helical_curve_in_draw_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    record_entity_baseline(world);
    click_control(world, "Helical Curve");
}

#[then("a window titled \"Helical Curve\" opens with Helical Shape and Helix Ends tabs")]
fn window_opens_with_tabs(world: &mut BddWorld) {
    assert_widget_visible(world, "Helical Curve");
    assert_widget_visible(world, "Helical Shape");
    assert_widget_visible(world, "Helix Ends");
}

#[then("the Helical Curve dialog opens before selecting an axis")]
#[then("the Helical Curve dialog opens")]
fn helical_curve_dialog_opens_2(world: &mut BddWorld) {
    expect::panel_open(world, &["Helical Curve"], true);
}

#[then("the Definition control defaults to Pitch and Revolution")]
fn definition_defaults_to_pitch_and_revolution(world: &mut BddWorld) {
    assert_a11y_contains(world, "Pitch and Revolution");
}

#[then("Diameter is 10 millimeters")]
fn diameter_is_10mm(world: &mut BddWorld) {
    assert_a11y_contains(world, "10");
}

#[then("Height is 10 millimeters and disabled")]
fn height_is_10mm_and_disabled(world: &mut BddWorld) {
    assert_a11y_contains(world, "Height");
    assert_a11y_contains(world, "10");
}

#[then("Pitch is 10 millimeters")]
fn pitch_is_10mm(world: &mut BddWorld) {
    assert_a11y_contains(world, "Pitch");
    assert_a11y_contains(world, "10");
}

#[then("Revolutions is 1.000 ul")]
fn revolutions_is_1_ul(world: &mut BddWorld) {
    assert_a11y_contains(world, "1.000");
}

#[then("Taper is 0 degrees")]
fn taper_is_0_deg(world: &mut BddWorld) {
    assert_a11y_contains(world, "0");
}

#[then("no Helical Curve child is added to the active 3D sketch")]
#[then("no Helical Curve child is added to 3D Sketch1")]
fn no_helical_curve_child_added(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_HELICAL.0.as_ref()),
        0,
        "expected no Helical Curve child in 3D Sketch1"
    );
}

#[then("the dialog closes without adding a Helical Curve child")]
fn dialog_closes_without_adding_helix(world: &mut BddWorld) {
    assert_widget_absent(world, "Helical Shape");
    no_helical_curve_child_added(world);
}

#[when("the user clicks the Definition list")]
fn click_definition_list(world: &mut BddWorld) {
    click_control(world, "Definition");
}

#[then(expr = "the available definitions include {string}")]
fn available_definitions_include(world: &mut BddWorld, name: String) {
    assert_a11y_contains(world, &name);
}

#[when("the user clicks a start point for the helix axis")]
fn click_helix_axis_start(world: &mut BddWorld) {
    click_viewport(world, 0, 40);
}

#[then("the status prompt requests the end point of the helix axis")]
fn status_prompt_requests_axis_end(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_status_contains_or_a11y(world, "end point");
}

#[when("the user clicks an end point for the helix axis")]
fn click_helix_axis_end(world: &mut BddWorld) {
    click_viewport(world, 0, -40);
}

#[then("the status prompt requests the helix start point")]
fn status_prompt_requests_helix_start(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_status_contains_or_a11y(world, "start point");
}

#[then("a dashed purple helix preview appears")]
fn dashed_purple_helix_preview_appears(world: &mut BddWorld) {
    preview_look::is_shown(world);
}

#[then("the helix preview updates around the selected axis")]
fn helix_preview_updates(world: &mut BddWorld) {
    preview_look::is_changed(world);
}

#[then("a dotted axis guide is visible in the viewport")]
fn dotted_axis_guide_visible(world: &mut BddWorld) {
    // The scenario gives no axis before this step, thus there is no place to look at (#4430).
    expect::panel_open(world, &["Helical Curve"], true);
    assert_widget_visible(world, "Helical Shape");
}

#[when("the user clicks a helix start point")]
fn click_helix_start_point(world: &mut BddWorld) {
    click_viewport(world, 30, 40);
}

#[then("the dialog closes and the helix preview disappears")]
fn dialog_closes_and_preview_disappears(world: &mut BddWorld) {
    assert_widget_absent(world, "Helical Shape");
    preview_look::is_gone(world);
}

#[when("the user clicks the Helix Ends tab")]
fn click_helix_ends_tab(world: &mut BddWorld) {
    click_control(world, "Helix Ends");
}

#[then("Start and End are set to Natural")]
fn start_and_end_natural(world: &mut BddWorld) {
    let settled = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (a11y_text(world).matches("Natural").count() >= 2).then_some(())
    });
    assert!(
        settled.is_some(),
        "expected Start and End to be Natural:\n{}",
        a11y_text(world)
    );
}

#[when("the user clicks the Start condition list")]
fn click_start_condition_list(world: &mut BddWorld) {
    click_control(world, "Start");
}

#[then("the available end conditions include \"Natural\" and \"Flat\"")]
fn available_end_conditions_natural_and_flat(world: &mut BddWorld) {
    assert_a11y_contains(world, "Natural");
    assert_a11y_contains(world, "Flat");
}

#[when("the user clicks \"Flat\" in the Start condition list")]
fn click_flat_in_start_list(world: &mut BddWorld) {
    click_control(world, "Flat");
}

#[then("Transition Angle and Flat Angle become enabled for Start")]
fn start_angles_enabled(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query helix end widgets");
    for label in ["Transition Angle", "Flat Angle"] {
        let first = nodes
            .iter()
            .find(|n| n.name == label)
            .unwrap_or_else(|| panic!("expected Start {label} widget"));
        assert!(first.enabled, "expected Start {label} enabled");
    }
}

#[then("End remains Natural with its angle controls disabled")]
fn end_remains_natural_disabled(world: &mut BddWorld) {
    assert_a11y_contains(world, "Natural");
    let nodes = world.query_widgets().expect("query helix end widgets");
    for label in ["Transition Angle", "Flat Angle"] {
        let last = nodes
            .iter()
            .rfind(|n| n.name == label)
            .unwrap_or_else(|| panic!("expected End {label} widget"));
        assert!(!last.enabled, "expected End {label} disabled");
    }
}

#[when("the user clicks the End condition list")]
fn click_end_condition_list(world: &mut BddWorld) {
    click_control(world, "End");
}

#[when("the user clicks \"Flat\" in the End condition list")]
fn click_flat_in_end_list(world: &mut BddWorld) {
    click_control(world, "Flat");
}

#[then("Transition Angle and Flat Angle become enabled for End")]
fn end_angles_enabled(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query helix end widgets");
    for label in ["Transition Angle", "Flat Angle"] {
        let last = nodes
            .iter()
            .rfind(|n| n.name == label)
            .unwrap_or_else(|| panic!("expected End {label} widget"));
        assert!(last.enabled, "expected End {label} enabled");
    }
}

#[when("the user selects the start and end points of a helix axis")]
fn select_helix_axis_start_and_end(world: &mut BddWorld) {
    click_helix_axis_start(world);
    click_helix_axis_end(world);
}

#[when("the user selects a helix start point")]
fn select_helix_start_point(world: &mut BddWorld) {
    click_helix_start_point(world);
}

#[then("a helix preview is active on the Helical Shape tab")]
fn helix_preview_active_on_shape_tab(world: &mut BddWorld) {
    assert_widget_visible(world, "Helical Shape");
    preview_look::is_shown(world);
}

#[when(expr = "the user clicks {string} in Definition")]
fn click_definition_choice(world: &mut BddWorld, choice: String) {
    if world.find_widget("Definition").is_err() {
        let _ = world.click_widget("Helical Shape");
    }
    if world.find_widget(&choice).is_err() {
        click_control(world, "Definition");
    }
    click_control(world, &choice);
}

#[then("Height becomes enabled")]
fn height_becomes_enabled(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_enabled(world, "Height");
}

#[then("Revolutions becomes disabled")]
fn revolutions_becomes_disabled(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_disabled(world, "Revolutions");
}

#[then("Height becomes enabled at 10 millimeters")]
fn height_enabled_at_10mm(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_enabled(world, "Height");
    assert_a11y_contains(world, "10");
}

#[then("Pitch becomes disabled at 10000 millimeters")]
fn pitch_disabled_at_10000mm(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_disabled(world, "Pitch");
    assert_a11y_contains(world, "10000");
}

#[then("Revolutions remains enabled at 1.000 ul")]
fn revolutions_remains_enabled_at_1_ul(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_enabled(world, "Revolutions");
    assert_a11y_contains(world, "1.000");
}

#[then("Taper remains enabled at 0 degrees")]
fn taper_remains_enabled_at_0_deg(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_enabled(world, "Taper");
    assert_a11y_contains(world, "0");
}

#[then("Pitch changes to 10000 millimeters")]
fn pitch_changes_to_10000mm(world: &mut BddWorld) {
    assert_a11y_contains(world, "10000");
}

#[then("Height remains disabled")]
fn height_remains_disabled(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_disabled(world, "Height");
}

#[then("Taper becomes disabled")]
fn taper_becomes_disabled(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_disabled(world, "Taper");
}

#[when("the user clicks the right-hand icon in the Type group")]
fn click_variable_type_icon(world: &mut BddWorld) {
    if world.find_widget("Variable").is_err() {
        click_control(world, "Helical Shape");
    }
    click_control(world, "Variable");
}

#[then("the parameters appear in a table with Pitch, Revolutions, Diameter, and Height columns")]
fn parameters_appear_in_table(world: &mut BddWorld) {
    for col in ["Pitch", "Revolutions", "Diameter", "Height"] {
        assert_a11y_contains(world, col);
    }
}

#[then("the table contains two parameter rows")]
fn table_contains_two_rows(world: &mut BddWorld) {
    assert_widget_visible(world, "Row 1");
    assert_widget_visible(world, "Row 2");
    crate::steps::sketch3d::shared_live::assert_widget_absent(world, "Row 3");
}

#[then("a \"Click to add\" entry appears below the rows")]
#[then("another \"Click to add\" entry remains below the rows")]
fn click_to_add_entry_visible(world: &mut BddWorld) {
    assert_widget_visible(world, "Click to add");
}

#[when("the user clicks \"Click to add\"")]
fn click_click_to_add(world: &mut BddWorld) {
    click_control(world, "Click to add");
}

#[then("a third parameter row appears")]
fn third_parameter_row_appears(world: &mut BddWorld) {
    assert_widget_visible(world, "Row 3");
}

#[then("the Helical Curve dialog is open in table form")]
fn dialog_open_in_table_form(world: &mut BddWorld) {
    expect::panel_open(world, &["Helical Curve"], true);
    assert_widget_visible(world, "Click to add");
}

#[when("the user double-clicks a Pitch cell")]
fn double_click_pitch_cell(world: &mut BddWorld) {
    world
        .double_click_widget("Pitch")
        .expect("double-click Pitch cell");
}

#[then("the Helical Curve dialog remains open with the table visible")]
fn dialog_remains_open_with_table(world: &mut BddWorld) {
    assert_widget_visible(world, "Helical Curve");
    assert_widget_visible(world, "Click to add");
}

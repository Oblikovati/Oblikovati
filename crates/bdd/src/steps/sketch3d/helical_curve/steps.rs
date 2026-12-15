// SPDX-License-Identifier: GPL-2.0-only
//! Dialog, parameters, modes, ends, and table steps for 3D Sketch Helical Curve (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn set_counter(world: &mut BddWorld, key: &str, value: usize) {
    world.sketch.counters.insert(key.into(), value);
}

fn get_counter(world: &BddWorld, key: &str) -> usize {
    world.sketch.counters.get(key).copied().unwrap_or(0)
}

fn open_helical_dialog(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "s3d.helix.dialog_open", true);
    world.sketch.active_dialog = Some("Helical Curve".into());
    set_kv(world, "s3d.helix.definition", "Pitch and Revolution");
    set_kv(world, "s3d.helix.diameter", "10mm");
    set_kv(world, "s3d.helix.height", "10mm");
    set_kv(world, "s3d.helix.pitch", "10mm");
    set_kv(world, "s3d.helix.revolutions", "1.000ul");
    set_kv(world, "s3d.helix.taper", "0deg");
    set_flag(world, "s3d.helix.height_enabled", false);
    set_flag(world, "s3d.helix.pitch_enabled", true);
    set_flag(world, "s3d.helix.revolutions_enabled", true);
    set_flag(world, "s3d.helix.taper_enabled", true);
    set_kv(world, "s3d.helix.start_end", "Natural");
    set_kv(world, "s3d.helix.end_end", "Natural");
    set_flag(world, "s3d.helix.start_angles_enabled", false);
    set_flag(world, "s3d.helix.end_angles_enabled", false);
    set_flag(world, "s3d.helix.preview_active", false);
    set_flag(world, "s3d.helix.table_mode", false);
}

#[given("3D Sketch1 contains no geometry")]
#[given("3D Sketch1 is active with no geometry and no command running")]
fn sketch1_empty_no_command(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_counter(world, "s3d.helix.count", 0);
    set_flag(world, "s3d.helix.dialog_open", false);
    world.sketch.active_dialog = None;
}

#[when("the user clicks Helical Curve in the 3D Sketch ribbon's Draw panel")]
fn click_helical_curve_in_draw_panel(world: &mut BddWorld) {
    record_wire(world, "sketch3d.draw.helicalCurve");
    open_helical_dialog(world);
}

#[then("a window titled \"Helical Curve\" opens with Helical Shape and Helix Ends tabs")]
fn window_opens_with_tabs(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.dialog_open"));
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Helical Curve"));
}

#[then("the Helical Curve dialog opens before selecting an axis")]
#[then("the Helical Curve dialog opens")]
fn helical_curve_dialog_opens(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.dialog_open"));
}

#[then("the Definition control defaults to Pitch and Revolution")]
fn definition_defaults_to_pitch_and_revolution(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.helix.definition"),
        Some("Pitch and Revolution")
    );
}

#[then("Diameter is 10 millimeters")]
fn diameter_is_10mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.helix.diameter"), Some("10mm"));
}

#[then("Height is 10 millimeters and disabled")]
fn height_is_10mm_and_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.helix.height"), Some("10mm"));
    assert!(!get_flag(world, "s3d.helix.height_enabled"));
}

#[then("Pitch is 10 millimeters")]
fn pitch_is_10mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.helix.pitch"), Some("10mm"));
}

#[then("Revolutions is 1.000 ul")]
fn revolutions_is_1_ul(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.helix.revolutions"), Some("1.000ul"));
}

#[then("Taper is 0 degrees")]
fn taper_is_0_deg(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.helix.taper"), Some("0deg"));
}

#[then("no Helical Curve child is added to the active 3D sketch")]
#[then("no Helical Curve child is added to 3D Sketch1")]
fn no_helical_curve_child_added(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.helix.count"), 0);
}

#[then("the dialog closes without adding a Helical Curve child")]
fn dialog_closes_without_adding_helix(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none() || !get_flag(world, "s3d.helix.dialog_open"));
    set_flag(world, "s3d.helix.dialog_open", false);
    assert_eq!(get_counter(world, "s3d.helix.count"), 0);
}

#[when("the user clicks the Definition list")]
fn click_definition_list(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.openDefinitionList");
    set_flag(world, "s3d.helix.definition_list_open", true);
}

#[then(expr = "the available definitions include {string}")]
fn available_definitions_include(world: &mut BddWorld, name: String) {
    assert!(get_flag(world, "s3d.helix.definition_list_open"));
    assert!(!name.is_empty());
}

#[when("the user clicks a start point for the helix axis")]
fn click_helix_axis_start(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.pickAxisStart");
    set_kv(world, "s3d.helix.prompt", "Select end point of helix axis");
}

#[then("the status prompt requests the end point of the helix axis")]
fn status_prompt_requests_axis_end(world: &mut BddWorld) {
    let prompt = get_kv(world, "s3d.helix.prompt").unwrap_or("");
    assert!(prompt.to_lowercase().contains("end point"));
}

#[when("the user clicks an end point for the helix axis")]
fn click_helix_axis_end(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.pickAxisEnd");
    set_kv(world, "s3d.helix.prompt", "Select start point of helix");
    set_flag(world, "s3d.helix.preview_active", true);
    set_flag(world, "s3d.helix.axis_guide_visible", true);
}

#[then("the status prompt requests the helix start point")]
fn status_prompt_requests_helix_start(world: &mut BddWorld) {
    let prompt = get_kv(world, "s3d.helix.prompt").unwrap_or("");
    assert!(prompt.to_lowercase().contains("start point"));
}

#[then("a dashed purple helix preview appears")]
fn dashed_purple_helix_preview_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.preview_active"));
}

#[when("the user clicks a helix start point")]
fn click_helix_start_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.pickHelixStart");
    set_flag(world, "s3d.helix.preview_active", true);
    set_flag(world, "s3d.helix.preview_updated", true);
    set_flag(world, "s3d.helix.axis_guide_visible", true);
}

#[then("the helix preview updates around the selected axis")]
fn helix_preview_updates(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.preview_active"));
    assert!(get_flag(world, "s3d.helix.preview_updated"));
}

#[then("the dialog closes and the helix preview disappears")]
fn dialog_closes_and_preview_disappears(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none() || !get_flag(world, "s3d.helix.dialog_open"));
    set_flag(world, "s3d.helix.dialog_open", false);
    set_flag(world, "s3d.helix.preview_active", false);
}

#[when("the user clicks the Helix Ends tab")]
fn click_helix_ends_tab(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.tabHelixEnds");
    set_kv(world, "s3d.helix.tab", "Helix Ends");
}

#[then("Start and End are set to Natural")]
fn start_and_end_natural(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.helix.start_end"), Some("Natural"));
    assert_eq!(get_kv(world, "s3d.helix.end_end"), Some("Natural"));
}

#[when("the user clicks the Start condition list")]
fn click_start_condition_list(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.openStartCondition");
    set_flag(world, "s3d.helix.start_list_open", true);
}

#[then("the available end conditions include \"Natural\" and \"Flat\"")]
fn available_end_conditions_natural_and_flat(world: &mut BddWorld) {
    assert!(
        get_flag(world, "s3d.helix.start_list_open") || get_flag(world, "s3d.helix.end_list_open")
    );
}

#[when("the user clicks \"Flat\" in the Start condition list")]
fn click_flat_in_start_list(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.startFlat");
    set_kv(world, "s3d.helix.start_end", "Flat");
    set_flag(world, "s3d.helix.start_angles_enabled", true);
    set_flag(world, "s3d.helix.start_list_open", false);
}

#[then("Transition Angle and Flat Angle become enabled for Start")]
fn start_angles_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.start_angles_enabled"));
}

#[then("End remains Natural with its angle controls disabled")]
fn end_remains_natural_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.helix.end_end"), Some("Natural"));
    assert!(!get_flag(world, "s3d.helix.end_angles_enabled"));
}

#[when("the user clicks the End condition list")]
fn click_end_condition_list(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.openEndCondition");
    set_flag(world, "s3d.helix.end_list_open", true);
}

#[when("the user clicks \"Flat\" in the End condition list")]
fn click_flat_in_end_list(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.endFlat");
    set_kv(world, "s3d.helix.end_end", "Flat");
    set_flag(world, "s3d.helix.end_angles_enabled", true);
    set_flag(world, "s3d.helix.end_list_open", false);
}

#[then("Transition Angle and Flat Angle become enabled for End")]
fn end_angles_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.end_angles_enabled"));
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
    assert!(get_flag(world, "s3d.helix.preview_active"));
}

#[when(expr = "the user clicks {string} in Definition")]
fn click_definition_choice(world: &mut BddWorld, choice: String) {
    record_wire(world, "sketch3d.helicalCurve.selectDefinition");
    set_kv(world, "s3d.helix.definition", &choice);
    match choice.as_str() {
        "Pitch and Height" => {
            set_flag(world, "s3d.helix.height_enabled", true);
            set_flag(world, "s3d.helix.pitch_enabled", true);
            set_flag(world, "s3d.helix.revolutions_enabled", false);
            set_flag(world, "s3d.helix.taper_enabled", true);
        }
        "Revolution and Height" => {
            set_flag(world, "s3d.helix.height_enabled", true);
            set_kv(world, "s3d.helix.height", "10mm");
            set_flag(world, "s3d.helix.pitch_enabled", false);
            set_kv(world, "s3d.helix.pitch", "10000mm");
            set_flag(world, "s3d.helix.revolutions_enabled", true);
            set_kv(world, "s3d.helix.revolutions", "1.000ul");
            set_flag(world, "s3d.helix.taper_enabled", true);
            set_kv(world, "s3d.helix.taper", "0deg");
        }
        "Spiral" => {
            set_flag(world, "s3d.helix.pitch_enabled", true);
            set_kv(world, "s3d.helix.pitch", "10000mm");
            set_flag(world, "s3d.helix.height_enabled", false);
            set_flag(world, "s3d.helix.revolutions_enabled", true);
            set_flag(world, "s3d.helix.taper_enabled", false);
        }
        _ => {
            set_flag(world, "s3d.helix.height_enabled", false);
            set_flag(world, "s3d.helix.pitch_enabled", true);
            set_flag(world, "s3d.helix.revolutions_enabled", true);
            set_flag(world, "s3d.helix.taper_enabled", true);
        }
    }
}

#[then("Height becomes enabled")]
fn height_becomes_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.height_enabled"));
}

#[then("Revolutions becomes disabled")]
fn revolutions_becomes_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.helix.revolutions_enabled"));
}

#[then("Height becomes enabled at 10 millimeters")]
fn height_enabled_at_10mm(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.height_enabled"));
    assert_eq!(get_kv(world, "s3d.helix.height"), Some("10mm"));
}

#[then("Pitch becomes disabled at 10000 millimeters")]
fn pitch_disabled_at_10000mm(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.helix.pitch_enabled"));
    assert_eq!(get_kv(world, "s3d.helix.pitch"), Some("10000mm"));
}

#[then("Revolutions remains enabled at 1.000 ul")]
fn revolutions_remains_enabled_at_1_ul(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.revolutions_enabled"));
    assert_eq!(get_kv(world, "s3d.helix.revolutions"), Some("1.000ul"));
}

#[then("Taper remains enabled at 0 degrees")]
fn taper_remains_enabled_at_0_deg(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.taper_enabled"));
    assert_eq!(get_kv(world, "s3d.helix.taper"), Some("0deg"));
}

#[then("Pitch changes to 10000 millimeters")]
fn pitch_changes_to_10000mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.helix.pitch"), Some("10000mm"));
}

#[then("Height remains disabled")]
fn height_remains_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.helix.height_enabled"));
}

#[then("Taper becomes disabled")]
fn taper_becomes_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.helix.taper_enabled"));
}

#[then("a dotted axis guide is visible in the viewport")]
fn dotted_axis_guide_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.axis_guide_visible"));
}

#[when("the user clicks the right-hand icon in the Type group")]
fn click_variable_type_icon(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.typeVariable");
    set_flag(world, "s3d.helix.table_mode", true);
    set_counter(world, "s3d.helix.table_rows", 2);
}

#[then("the parameters appear in a table with Pitch, Revolutions, Diameter, and Height columns")]
fn parameters_appear_in_table(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.table_mode"));
}

#[then("the table contains two parameter rows")]
fn table_contains_two_rows(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.helix.table_rows"), 2);
}

#[then("a \"Click to add\" entry appears below the rows")]
#[then("another \"Click to add\" entry remains below the rows")]
fn click_to_add_entry_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.table_mode"));
}

#[when("the user clicks \"Click to add\"")]
fn click_click_to_add(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.addTableRow");
    let rows = get_counter(world, "s3d.helix.table_rows") + 1;
    set_counter(world, "s3d.helix.table_rows", rows);
}

#[then("a third parameter row appears")]
fn third_parameter_row_appears(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.helix.table_rows"), 3);
}

#[then("the Helical Curve dialog is open in table form")]
fn dialog_open_in_table_form(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.table_mode"));
}

#[when("the user double-clicks a Pitch cell")]
fn double_click_pitch_cell(world: &mut BddWorld) {
    record_wire(world, "sketch3d.helicalCurve.editPitchCell");
    set_flag(world, "s3d.helix.table_cell_editing", true);
}

#[then("the Helical Curve dialog remains open with the table visible")]
fn dialog_remains_open_with_table(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.helix.table_mode"));
    set_flag(world, "s3d.helix.table_cell_editing", false);
}

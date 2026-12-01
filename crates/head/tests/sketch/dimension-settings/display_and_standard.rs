// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 12-13, 16-17 (Dimension Display submenu and standard tolerance rows).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    PROPS_WIN, all_annotations, annotation_text_for, find_any_run, find_run_in_window, hover,
    left_click, open_props_for, props_has, right_click, with_state,
};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_api::types::{
    DIMENSION_DISPLAY_EXPRESSION, DIMENSION_DISPLAY_NAME, DIMENSION_DISPLAY_PRECISE_VALUE,
    DIMENSION_DISPLAY_TOLERANCE, DIMENSION_DISPLAY_VALUE, DimensionDisplayType, TOLERANCE_DEFAULT,
};
use oblikovati_viewport::{ViewportEvent, ViewportPhysicalKey};

fn open_dimension_display_submenu(world: &mut ApplicationWorld) {
    world.pump(vec![ViewportEvent::Focus(true)]);
    world.key(ViewportPhysicalKey::Escape, false);
    world.pump(Vec::new());
    let canvas_pt = world.sketch_pixel_of([4.5, 4.5]);
    right_click(world, canvas_pt);
    for _ in 0..5 {
        if world
            .frame
            .runs
            .iter()
            .any(|r| r.text.replace(' ', "") == "DimensionDisplay")
        {
            break;
        }
        world.pump(Vec::new());
    }
    let menu_run = find_any_run(world, "Dimension Display");
    let menu_pos = diagnostics::pointer_pixels(menu_run.center());
    hover(world, menu_pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn choose_dimension_display(world: &mut ApplicationWorld, item: &str) {
    if !world
        .frame
        .runs
        .iter()
        .any(|r| r.text.replace(' ', "") == item.replace(' ', ""))
    {
        open_dimension_display_submenu(world);
    }
    let choice_pos = diagnostics::pointer_pixels(find_any_run(world, item).center());
    left_click(world, choice_pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn expect_display_mode(world: &mut ApplicationWorld, expected: DimensionDisplayType) {
    let current = world.state().dimension_display_type;
    let normalized = if current.0 == 0 {
        DIMENSION_DISPLAY_VALUE
    } else {
        current
    };
    assert_eq!(normalized, expected);
}

#[given("the fixture sketch retains d50 nominal 12 mm with Deviation +1/-2 mm")]
fn fixture_retains_d50_deviation(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d50"), "12");
}

#[given("Dimension Display has Value checked")]
fn dim_display_has_value_checked(world: &mut ApplicationWorld) {
    expect_display_mode(world, DIMENSION_DISPLAY_VALUE);
}

#[when("the user choose Dimension Display then Tolerance from the canvas context menu")]
fn choose_dim_display_tolerance(world: &mut ApplicationWorld) {
    open_dimension_display_submenu(world);
    choose_dimension_display(world, "Tolerance");
}

#[then("the rounded-rectangle annotation shows 12 with stacked +1 and -2 limits")]
fn rounded_rect_shows_12_plus1_minus2(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d50"), "12 +1 / -2");
}

#[when("the user reopen Dimension Display")]
fn reopen_dimension_display(world: &mut ApplicationWorld) {
    open_dimension_display_submenu(world);
}

#[then("Tolerance is checked")]
fn tolerance_is_checked(world: &mut ApplicationWorld) {
    expect_display_mode(world, DIMENSION_DISPLAY_TOLERANCE);
    let _ = find_any_run(world, "Tolerance");
}

#[given("Tolerance display is selected in the fixture sketch")]
#[given("Dimension Display is initially set to Tolerance")]
fn tolerance_display_initially_selected(world: &mut ApplicationWorld) {
    expect_display_mode(world, DIMENSION_DISPLAY_TOLERANCE);
    if let Some(d1) = all_annotations(world)
        .into_iter()
        .find(|a| a.edit.as_ref().is_some_and(|e| e.name == "d1"))
    {
        with_state(|s| s.recorded_fractional_before = Some(d1.text));
    }
}

#[when("the user choose Precise Value")]
fn choose_precise_value(world: &mut ApplicationWorld) {
    choose_dimension_display(world, "Precise Value");
}

#[then("the 12 annotation no longer shows its stacked tolerance limits")]
fn annotation_12_no_tolerance(world: &mut ApplicationWorld) {
    let text = annotation_text_for(world, "d50");
    let num: f64 = text
        .split_whitespace()
        .next()
        .map(|t| t.replace(',', "."))
        .and_then(|t| t.parse().ok())
        .unwrap_or_else(|| panic!("expected numeric value near 12, got {text:?}"));
    assert!(
        !text.contains("+1") && !text.contains("-2") && (num - 12.0).abs() < 1e-6,
        "expected plain 12 without tolerance limits, got {text:?}"
    );
}

#[then("the fractional label previously shown as 3,559 displays additional decimal places")]
fn fractional_label_more_decimals(world: &mut ApplicationWorld) {
    let text = annotation_text_for(world, "d1");
    assert!(
        text.starts_with("3,559") && text.len() > "3,559".len(),
        "expected more decimal places than 3,559, got {text:?}"
    );
}

#[then("Precise Value is checked")]
fn precise_value_is_checked(world: &mut ApplicationWorld) {
    expect_display_mode(world, DIMENSION_DISPLAY_PRECISE_VALUE);
    let _ = find_any_run(world, "Precise Value");
}

#[when("the user choose Value")]
fn choose_value(world: &mut ApplicationWorld) {
    choose_dimension_display(world, "Value");
}

#[then(
    "the fractional label returns to 3,559 and the tolerance-bearing annotation displays plain 12"
)]
fn fractional_3559_and_plain_12(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d1"), "3,559");
    assert_eq!(annotation_text_for(world, "d50"), "12");
}

#[then("the result status is Ready with 259 dimensions needed")]
fn status_ready_259(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(259);
}

#[given("the user enables Show Tolerance and both standard-tolerance options in Document Settings")]
fn enable_show_tol_and_both_std(world: &mut ApplicationWorld) {
    open_props_for(world, "d150");
    let mut settings = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    settings.dimension_display_type = DIMENSION_DISPLAY_TOLERANCE;
    settings.use_standard_tolerances = true;
    settings.export_standard_tolerances = true;
    world
        .app()
        .owner
        .dimension_tool_from_gui(&oblikovati_gui::GuiDimensionAction::ApplyDocumentSettings(
            settings,
        ))
        .expect("apply document settings");
    world.pump(Vec::new());
}

#[given(
    "the user sets the linear 0.123 row to ±1 mm and the angular 0.12 row to ±2 degrees and applies the settings"
)]
fn set_linear_and_angular_std_rows(world: &mut ApplicationWorld) {
    let mut settings = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    settings.linear_standard_tolerance = "0.123=1 mm".into();
    settings.angular_standard_tolerance = "0.12=2 deg".into();
    world
        .app()
        .owner
        .dimension_tool_from_gui(&oblikovati_gui::GuiDimensionAction::ApplyDocumentSettings(
            settings,
        ))
        .expect("apply document settings");
    world.pump(Vec::new());
    let cancel =
        diagnostics::pointer_pixels(find_run_in_window(world, PROPS_WIN, "Cancel").center());
    left_click(world, cancel);
    world.pump(Vec::new());
}

#[given("the user selects Tolerance dimension display and the fx:80 ±1 annotation is visible")]
fn select_tol_display_fx80_pm1_visible(world: &mut ApplicationWorld) {
    expect_display_mode(world, DIMENSION_DISPLAY_TOLERANCE);
    let text = annotation_text_for(world, "d150");
    assert!(
        text == "fx:80 \u{00B1} 1" || text == "fx:80 \u{00B1}1",
        "expected fx:80 ± 1, got {text:?}"
    );
    with_state(|s| s.last_dim_name = "d150".into());
}

#[when("the user open its Dimension Properties")]
fn open_its_dim_props(world: &mut ApplicationWorld) {
    let name = with_state(|s| s.last_dim_name.clone());
    open_props_for(world, &name);
}

#[then("Name is d150 and nominal Value is 80.000 mm")]
fn name_d150_nominal_80000(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.name, "d150");
    assert!(props_has(world, "d150"));
    assert!(props_has(world, "80.000 mm"));
}

#[then("Precision is 0.123 and tolerance Type is Default")]
fn precision_0123_type_default(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert!(snap.tolerance.type_.0 == 0 || snap.tolerance.type_ == TOLERANCE_DEFAULT);
    assert!(props_has(world, "0.123"));
    assert!(props_has(world, "Default"));
}

#[when("the user choose Document Settings")]
fn choose_doc_settings_tab(world: &mut ApplicationWorld) {
    let pos = diagnostics::pointer_pixels(
        find_run_in_window(world, PROPS_WIN, "Document Settings").center(),
    );
    left_click(world, pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Show Tolerance is selected")]
fn show_tolerance_selected(world: &mut ApplicationWorld) {
    assert!(props_has(world, "Show Tolerance"));
}

#[then("both standard-tolerance options are checked")]
fn both_std_tol_checked(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.use_standard_tolerances);
    assert!(s.export_standard_tolerances);
}

#[then("the linear 0.123 row has ±1 mm and angular 0.12 row has ±2 degrees")]
fn std_rows_have_1mm_and_2deg(world: &mut ApplicationWorld) {
    let s = world
        .state()
        .dimension_properties
        .expect("props open")
        .document_settings;
    assert!(s.linear_standard_tolerance.contains("0.123"));
    assert!(s.linear_standard_tolerance.contains("1 mm"));
    assert!(s.angular_standard_tolerance.contains("0.12"));
    assert!(s.angular_standard_tolerance.contains("2 deg"));
}

#[then("the unchanged dialog closes")]
fn unchanged_dialog_closes(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry(PROPS_WIN).is_none());
}

#[when("the user open the sketch context menu and choose Dimension Display then Name")]
fn context_menu_dim_display_name(world: &mut ApplicationWorld) {
    open_dimension_display_submenu(world);
    choose_dimension_display(world, "Name");
}

#[then("labels include d17 and (d18)")]
fn labels_include_d17_and_d18(world: &mut ApplicationWorld) {
    let labels: Vec<String> = all_annotations(world).into_iter().map(|a| a.text).collect();
    assert!(labels.iter().any(|t| t == "d17"), "got {labels:?}");
    assert!(labels.iter().any(|t| t == "(d18)"), "got {labels:?}");
}

#[then("Name is checked")]
fn name_is_checked(world: &mut ApplicationWorld) {
    expect_display_mode(world, DIMENSION_DISPLAY_NAME);
    let _ = find_any_run(world, "Name");
}

#[when("the user choose Expression")]
fn choose_expression(world: &mut ApplicationWorld) {
    choose_dimension_display(world, "Expression");
}

#[then("labels include d17 = 127.910725 deg, (d18 = 8) and fx:d1 = d0")]
fn labels_include_expressions(world: &mut ApplicationWorld) {
    let labels: Vec<String> = all_annotations(world).into_iter().map(|a| a.text).collect();
    assert!(
        labels.iter().any(|t| t == "d17 = 127.910725 deg"),
        "expected d17 = 127.910725 deg, got {labels:?}"
    );
    assert!(
        labels.iter().any(|t| t == "(d18 = 8)"),
        "expected (d18 = 8), got {labels:?}"
    );
    assert!(
        labels.iter().any(|t| t == "fx:d1 = d0"),
        "expected fx:d1 = d0, got {labels:?}"
    );
}

#[then("Expression is checked")]
fn expression_is_checked(world: &mut ApplicationWorld) {
    expect_display_mode(world, DIMENSION_DISPLAY_EXPRESSION);
    let _ = find_any_run(world, "Expression");
}

#[then("numeric labels including (8) are displayed")]
fn numeric_labels_including_8(world: &mut ApplicationWorld) {
    let labels: Vec<String> = all_annotations(world).into_iter().map(|a| a.text).collect();
    assert!(labels.iter().any(|t| t == "(8)"), "got {labels:?}");
    assert!(
        labels
            .iter()
            .all(|t| !t.contains("d17") && !t.contains("d18")),
        "expected numeric labels only, got {labels:?}"
    );
}

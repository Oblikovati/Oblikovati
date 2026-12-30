// SPDX-License-Identifier: GPL-2.0-only
//! The Dimension Properties window changes the document in one undo step (#4430).

use super::{
    call_wire,
    sketch_marks_tests::{center, mark, marked_line},
    sketch_tool_input_tests::{Runtime, frame},
    viewport_menu_tests::{choose, right_click, rows},
};
use oblikovati_api::types::{
    TOLERANCE_LIMITS_FITS_LINEAR, TOLERANCE_SYMMETRIC, Tolerance, VariantValue,
};
use oblikovati_api::wire::*;
use oblikovati_foundation::USER_DEFINED;
use oblikovati_gui::{
    GuiDimensionAction, GuiDimensionChange, GuiDimensionProperties, GuiDimensionPropertiesChange,
    GuiShellAction,
};
use serde_json::json;

/// A line with its dimension, and the window from the menu of that dimension.
fn open_window() -> Runtime {
    let mut rt = marked_line();
    let place = center(mark(&rt, "label"));
    right_click(&mut rt, place);
    choose(&mut rt, "Dimension Properties");
    rt
}

fn act(rt: &mut Runtime, action: GuiDimensionAction) {
    rt.handle_shell_action(&GuiShellAction::Dimension(action));
    frame(rt);
}

fn shown(rt: &Runtime) -> GuiDimensionProperties {
    let open = rt.build_frame_commands().dimension_properties;
    open.expect("an open Dimension Properties window")
}

fn change_of(shown: &GuiDimensionProperties) -> GuiDimensionPropertiesChange {
    GuiDimensionPropertiesChange {
        document: shown.document,
        parameter: shown.parameter,
        settings: None,
        dimension: Some(GuiDimensionChange {
            name: shown.name.clone(),
            precision: shown.precision,
            tolerance: shown.tolerance.clone(),
            evaluated: shown.evaluated,
        }),
        close: false,
    }
}

fn apply(rt: &mut Runtime, change: GuiDimensionPropertiesChange) {
    act(rt, GuiDimensionAction::ApplyProperties(Box::new(change)));
}

/// The option changes the texts of the open window at once, and the document keeps its values.
#[test]
fn the_decimal_comma_of_the_options_is_in_the_dimension_texts() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_window();
    let name = shown(&rt).name;
    let set = json!({"name": name, "expression": "12.5 mm"});
    call_wire(&mut rt, METHOD_PARAMETERS_SET, set);
    let options = oblikovati_command_core::SketchApplicationOptions {
        decimal_comma: true,
        ..rt.workspace().sketch_options().clone()
    };
    rt.handle_shell_action(&GuiShellAction::SetSketchOptions(options));
    frame(&mut rt);
    assert_eq!(rt.build_frame_commands().dimension_labels[0].text, "12,5");
    assert!(shown(&rt).decimal_comma);
    let listed = call_wire(&mut rt, METHOD_PARAMETERS_LIST, json!({}));
    assert_eq!(listed["parameters"][0]["expression"], "12.5 mm");
}

/// The name of the change stayed in the status bar after Cancel (dimension-settings-09, #4430).
#[test]
fn the_status_is_ready_after_a_change_and_the_close_of_the_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_window();
    let mut change = change_of(&shown(&rt));
    change.dimension.as_mut().unwrap().tolerance.type_ = TOLERANCE_SYMMETRIC;
    apply(&mut rt, change);
    assert_eq!(rt.status_message, "Set Dimension and Tolerance Settings");
    act(&mut rt, GuiDimensionAction::CloseProperties);
    assert!(rt.build_frame_commands().dimension_properties.is_none());
    assert_eq!(rt.status_message, "Ready");
}

#[test]
fn a_tolerance_of_the_window_is_stored_in_model_units() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_window();
    let before = shown(&rt);
    assert_eq!(before.unit, "mm");
    assert!(before.nominal > 1.0, "{before:?}");
    let mut change = change_of(&before);
    let dimension = change.dimension.as_mut().unwrap();
    dimension.name = "width".into();
    dimension.precision = 2;
    dimension.tolerance = Tolerance {
        type_: TOLERANCE_SYMMETRIC,
        upper: 0.5,
        lower: -0.5,
        ..Tolerance::default()
    };
    apply(&mut rt, change);
    let after = shown(&rt);
    assert_eq!((after.name.as_str(), after.precision), ("width", 2));
    let sheet = rt
        .workspace
        .active_document()
        .unwrap()
        .parameters()
        .unwrap();
    let stored = sheet.get(after.parameter).unwrap().tolerance.upper;
    assert!((stored - 0.05).abs() < 1e-12, "{stored} cm");
    rt.handle_shell_action(&GuiShellAction::Undo);
    frame(&mut rt);
    assert_eq!(shown(&rt).name, before.name, "one step has all the values");
}

#[test]
fn a_fit_keeps_its_presentation_and_its_table_values() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_window();
    let mut change = change_of(&shown(&rt));
    change.dimension.as_mut().unwrap().tolerance = Tolerance {
        type_: TOLERANCE_LIMITS_FITS_LINEAR,
        hole_tolerance: "H7".into(),
        ..Tolerance::default()
    };
    apply(&mut rt, change);
    let fit = shown(&rt).tolerance;
    assert_eq!(fit.type_, TOLERANCE_LIMITS_FITS_LINEAR);
    let sheet = rt
        .workspace
        .active_document()
        .unwrap()
        .parameters()
        .unwrap();
    let stored = &sheet.get(shown(&rt).parameter).unwrap().tolerance;
    assert!(stored.upper > 0.0 && stored.lower == 0.0, "{stored:?}");
    assert!((fit.upper - stored.upper * 10.0).abs() < 1e-12, "{fit:?}");
}

#[test]
fn a_name_that_is_in_use_or_not_valid_is_refused_in_the_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_window();
    let user = json!({"name": "d63", "expression": "1 mm"});
    call_wire(&mut rt, METHOD_PARAMETERS_ADD, user);
    frame(&mut rt);
    let refusals = [
        ("d63", "Variable name d63 is already used."),
        ("a b", "Variable name contains invalid characters."),
    ];
    for (name, cause) in refusals {
        let mut change = change_of(&shown(&rt));
        change.dimension.as_mut().unwrap().name = name.into();
        change.close = true;
        apply(&mut rt, change);
        assert_eq!(shown(&rt).refusal.as_deref(), Some(cause));
        // An add-in that reads the document does not close the window of the refusal.
        call_wire(&mut rt, METHOD_PARAMETERS_LIST, json!({}));
        frame(&mut rt);
        assert_eq!(shown(&rt).refusal.as_deref(), Some(cause));
        act(&mut rt, GuiDimensionAction::DismissRefusal);
        assert_eq!(shown(&rt).refusal, None);
    }
}

/// The custom properties are for a drawing that writes the standard tolerances.
#[test]
fn exported_standard_tolerances_become_custom_properties() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_window();
    let mut change = change_of(&shown(&rt));
    change.dimension = None;
    let mut settings = shown(&rt).settings;
    settings.linear_standard_tolerance = "3=1 mm".into();
    settings.angular_standard_tolerance = "2=2 deg".into();
    settings.export_standard_tolerances = true;
    change.settings = Some(settings.clone());
    apply(&mut rt, change.clone());
    let property = |rt: &Runtime, name: &str| {
        let document = rt.workspace.active_document().unwrap();
        let properties = &document.metadata().properties;
        properties
            .get(USER_DEFINED, name)
            .map(|row| row.value.clone())
    };
    let text = |text: &str| Some(VariantValue::String(text.into()));
    assert_eq!(property(&rt, "PartLinTol3"), text("1 mm"));
    assert_eq!(property(&rt, "PartAngTol2"), text("2 deg"));
    settings.export_standard_tolerances = false;
    change.settings = Some(settings);
    apply(&mut rt, change);
    assert_eq!(property(&rt, "PartLinTol3"), None);
}

#[test]
fn the_menu_of_a_selected_dimension_opens_the_window_and_chooses_the_text() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_window();
    act(&mut rt, GuiDimensionAction::CloseProperties);
    let place = center(mark(&rt, "label"));
    right_click(&mut rt, place);
    let display = rows(&rt).into_iter();
    let display = display.filter(|row| row.label == "Dimension Display");
    let display: Vec<_> = display.flat_map(|row| row.rows).collect();
    let checked = display.iter().filter(|row| row.checked);
    let checked: Vec<_> = checked.map(|row| row.label.as_str()).collect();
    assert_eq!((display.len(), checked), (5, vec!["Value"]));
    choose(&mut rt, "Dimension Properties");
    assert_eq!(shown(&rt).unit, "mm");
    act(&mut rt, GuiDimensionAction::SetDisplay("name"));
    let name = shown(&rt).name;
    let labels = rt.build_frame_commands().dimension_labels;
    assert_eq!(labels[0].text, name);
}

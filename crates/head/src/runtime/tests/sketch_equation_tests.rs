// SPDX-License-Identifier: GPL-2.0-only
//! Equation Curve in the window (#4430): the kept form, the warning, and Apply.

use super::sketch_tool_input_tests::{Runtime, active_tool, entities, frame, open_sketch};
use crate::runtime::sketch_equation::{
    EQUATION_CURVE, EQUATION_FORM, EQUATION_SYSTEM, EQUATION_WARNING,
};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_gui::{GuiAccessibleRole, GuiAccessibleWidget, GuiBrowserChoice, GuiShellAction};

fn start(rt: &mut Runtime) {
    rt.start_command(EQUATION_CURVE).expect("a sketch command");
    frame(rt);
}

fn set(rt: &mut Runtime, field: &str, value: &str) {
    rt.apply_panel_field_change(field, PanelValue::Text(value.into()));
}

fn choose(rt: &mut Runtime, field: &str, value: &str) {
    rt.apply_panel_field_change(field, PanelValue::Choice(value.into()));
}

fn controls(rt: &Runtime) -> Vec<PanelControlSpec> {
    let spec = rt.active_tool_panel_spec().expect("the panel of the tool");
    spec.sections
        .into_iter()
        .flat_map(|it| it.controls)
        .collect()
}

fn text(rt: &Runtime, field: &str) -> Option<String> {
    controls(rt).into_iter().find_map(|control| match control {
        PanelControlSpec::TextInput { id, value, .. } if id == field => Some(value),
        _ => None,
    })
}

fn has_warning(rt: &Runtime) -> bool {
    controls(rt).iter().any(|it| it.id() == EQUATION_WARNING)
}

fn can_accept(rt: &Runtime) -> bool {
    rt.active_tool_panel_spec()
        .is_some_and(|spec| spec.is_valid() && spec.actions.can_ok)
}

#[test]
fn apply_adds_the_curve_and_keeps_only_its_form() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    start(&mut rt);
    choose(&mut rt, EQUATION_SYSTEM, "Polar");
    assert!(!can_accept(&rt), "two zeros give no curve");
    set(&mut rt, "text", "1");
    set(&mut rt, "second", "90*t");
    assert!(can_accept(&rt));
    rt.finish_sketch_tool(true);
    assert_eq!(entities(&mut rt, "equationCurve").len(), 1);
    assert_eq!(active_tool(&rt).as_deref(), Some(EQUATION_CURVE));
    assert_eq!(text(&rt, "text").as_deref(), Some("0"));
    drop(rt.workspace.escape_command_line());
    start(&mut rt);
    let kept = PanelValue::Choice("Polar".into());
    assert!(rt.kept_sizes().contains(&(EQUATION_SYSTEM.into(), kept)));
}

#[test]
fn a_warning_tells_the_units_until_the_equation_is_correct() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    start(&mut rt);
    choose(&mut rt, EQUATION_FORM, "Explicit");
    assert!(!has_warning(&rt));
    set(&mut rt, "text", "x*x");
    assert!(has_warning(&rt) && !can_accept(&rt));
    rt.apply_panel_field_change(EQUATION_WARNING, PanelValue::Toggle(true));
    let notice = rt.frame.sheet_notice.take().expect("the details");
    assert!(notice.text.contains("length"), "{}", notice.text);
    set(&mut rt, "text", "x*x/1");
    assert!(!has_warning(&rt) && can_accept(&rt));
    assert!(!rt.show_equation_error());
}

/// Add the circle with the radius 5, and open its editor from its row in the browser.
fn edited_circle() -> Runtime {
    let mut rt = open_sketch();
    start(&mut rt);
    choose(&mut rt, EQUATION_FORM, "Explicit");
    choose(&mut rt, EQUATION_SYSTEM, "Polar");
    set(&mut rt, "text", "5");
    rt.finish_sketch_tool(false);
    frame(&mut rt);
    let browser = rt.build_frame_commands().browser.expect("a browser");
    let row = browser.equation_curves.first().expect("a row of the curve");
    assert_eq!(row.ordinal, 1);
    let choice = GuiBrowserChoice::EditEquationCurve(row.id);
    let document = rt.workspace.active_document_id().expect("a part").raw();
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    rt
}

#[test]
fn an_edit_from_the_browser_changes_the_same_curve() {
    let _lease = crate::test_context::acquire();
    let mut rt = edited_circle();
    assert_eq!(text(&rt, "text").as_deref(), Some("5 mm"));
    set(&mut rt, "text", "6");
    rt.apply_panel_field_change("units", PanelValue::Toggle(true));
    assert_eq!(text(&rt, "text").as_deref(), Some("6 mm"));
    rt.finish_sketch_tool(false);
    assert_eq!(entities(&mut rt, "equationCurve").len(), 1);
    assert!(active_tool(&rt).is_none());
}

#[test]
fn the_place_of_the_curve_is_visible_but_not_editable() {
    let _lease = crate::test_context::acquire();
    let mut rt = edited_circle();
    assert_eq!(text(&rt, "place_x"), None);
    rt.apply_panel_field_change("transform", PanelValue::Toggle(true));
    assert_eq!(text(&rt, "place_x").as_deref(), Some("0.000 mm"));
    let spec = rt.active_tool_panel_spec().expect("the panel");
    assert!(spec.disabled_fields.contains("rotation"));
    assert!(!spec.disabled_fields.contains("text"));
}

#[test]
fn an_edit_of_a_curve_that_does_not_exist_is_refused() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let refused = rt.edit_equation_curve(oblikovati_foundation::SketchLocalEntityId(999));
    assert!(refused.unwrap_err().contains("999"));
}

#[test]
fn escape_in_the_options_of_the_panel_ends_the_command() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    start(&mut rt);
    assert!(!rt.cancel_equation_from_options(), "the options are closed");
    rt.frame.popup_open = true;
    rt.frame.accessible_widgets = vec![options_row()];
    assert!(rt.cancel_equation_from_options());
    assert!(active_tool(&rt).is_none() && !rt.frame.popup_open);
}

/// The text of a dimension is also a mark that a click selects. The mark took the click from the
/// equation.
#[test]
fn a_click_on_a_dimension_puts_its_name_into_the_equation() {
    let _lease = crate::test_context::acquire();
    let mut rt = super::sketch_marks_tests::marked_line();
    start(&mut rt);
    choose(&mut rt, EQUATION_SYSTEM, "Polar");
    for _ in 0..3 {
        frame(&mut rt);
    }
    let dimension = rt.dimension_texts().remove(0);
    super::ribbon_area_tests::click_on(&mut rt, dimension.text.trim());
    assert_eq!(text(&rt, "text"), Some(dimension.parameter));
    assert_eq!(active_tool(&rt).as_deref(), Some(EQUATION_CURVE));
}

fn options_row() -> GuiAccessibleWidget {
    GuiAccessibleWidget {
        role: GuiAccessibleRole::ListItem,
        label: "Auto Fade".into(),
        bounds: [10., 10., 90., 30.],
        enabled: true,
        focused: false,
        checked: Some(false),
        value: None,
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Equation Curve in the window (#4430): the kept form, the warning, and Apply.

use super::sketch_tool_input_tests::{Runtime, active_tool, entities, frame, open_sketch};
use crate::runtime::sketch_equation::{
    EQUATION_CURVE, EQUATION_FORM, EQUATION_SYSTEM, EQUATION_WARNING,
};
use oblikovati_command_core::{PanelControlSpec, PanelValue};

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

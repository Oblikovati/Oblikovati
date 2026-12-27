// SPDX-License-Identifier: GPL-2.0-only
//! Input checks of the 3D equation curve panel (#4303).

use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent, Sketch3DPanelKind};

fn set_text_override(
    ctrl: &mut oblikovati_command_core::PanelControlSpec,
    overrides: &[(&str, &str)],
) {
    let oblikovati_command_core::PanelControlSpec::TextInput { id, value, .. } = ctrl else {
        return;
    };
    if let Some((_, next)) = overrides.iter().find(|(k, _)| *k == id) {
        *value = (*next).into();
    }
}

fn equation_spec_with(overrides: &[(&str, &str)]) -> oblikovati_command_core::PropertyPanelSpec {
    let mut spec = Sketch3DPanelKind::EquationCurve.panel_spec(ToolLaunchMode::Create);
    for ctrl in spec.sections.iter_mut().flat_map(|s| &mut s.controls) {
        set_text_override(ctrl, overrides);
    }
    spec
}

#[test]
fn equation_curve_args_accept_valid_bounds_and_reject_non_increasing() {
    use super::super::sketch3d_panels_helpers::build_equation_entity_args;
    let spec = equation_spec_with(&[("t0", "0.5"), ("t1", "2.5")]);
    let ok = build_equation_entity_args(0, &spec).expect("valid bounds");
    assert_eq!((ok.t0, ok.t1), (0.5, 2.5));
    for (t0, t1) in [("1.0", "1.0"), ("3.0", "2.0")] {
        let err = build_equation_entity_args(0, &equation_spec_with(&[("t0", t0), ("t1", t1)]))
            .expect_err("t1 <= t0 must fail");
        assert!(err.contains("greater than"), "{err}");
    }
}

#[test]
fn equation_curve_args_reject_unparseable_or_non_finite_bounds() {
    use super::super::sketch3d_panels_helpers::build_equation_entity_args;
    for (t0, t1, bad) in [("oops", "1.0", "oops"), ("0.0", "NaN", "NaN")] {
        let err = build_equation_entity_args(0, &equation_spec_with(&[("t0", t0), ("t1", t1)]))
            .expect_err("invalid parameter must fail");
        assert!(err.contains(bad) && err.contains("number"), "{err}");
    }
}

#[test]
fn equation_curve_args_reject_empty_coordinate_expressions() {
    use super::super::sketch3d_panels_helpers::build_equation_entity_args;
    for field in ["xExpr", "yExpr", "zExpr"] {
        let err = build_equation_entity_args(0, &equation_spec_with(&[(field, "   ")]))
            .expect_err("empty coordinate expression must fail");
        assert!(err.contains(field) && err.contains("non-empty"), "{err}");
    }
}

/// The field takes the Escape key, and the Cancel button closes the tool at each time.
#[test]
fn escape_in_an_equation_field_keeps_the_tool() {
    let _guard = super::lock_gui_runtime();
    let mut rt = super::sketch3d_panels_tests::part_runtime("EscapePart");
    let equation = Some(Sketch3DPanelKind::EquationCurve);
    for in_field in [true, false] {
        rt.open_sketch3d_panel(Sketch3DPanelKind::EquationCurve, ToolLaunchMode::Create);
        rt.frame.want_text_input = in_field;
        rt.start_command("Tool.Cancel").expect("Escape");
        assert_eq!(rt.active_sketch3d_panel() == equation, in_field);
        rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
            PropertyPanelEvent::Cancel,
        ));
        assert_eq!(rt.active_sketch3d_panel(), None);
    }
}

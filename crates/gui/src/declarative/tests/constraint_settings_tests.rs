// SPDX-License-Identifier: GPL-2.0-only
//! The Constraint Settings panel reads back what it shows (#4430).

use super::*;
use oblikovati_api::types::*;
use oblikovati_command_core::{
    PanelControlSpec, PanelValue, PropertyPanelSpec, default_sketch_settings,
};

fn start() -> ConstraintSettings {
    (Default::default(), default_sketch_settings())
}

fn panel(current: &ConstraintSettings) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new("Shell.ConstraintSettings", "Constraint Settings");
    fill_constraint_settings(&mut panel, current);
    panel
}

fn edited(spec: &PropertyPanelSpec, field: &str, value: PanelValue) -> PropertyPanelSpec {
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec.clone());
    panel
        .edit_field(field, value)
        .expect("a field of the panel");
    let mut spec = panel.spec().expect("an open panel").clone();
    follow_constraint_settings_edit(&mut spec, field);
    spec
}

fn checked(spec: &PropertyPanelSpec, page: usize) -> Vec<&str> {
    let controls = spec.sections[page].controls.iter();
    let on = controls.filter_map(|control| match control {
        PanelControlSpec::Toggle {
            label,
            checked: true,
            ..
        } => Some(label.as_str()),
        _ => None,
    });
    on.collect()
}

#[test]
fn an_unchanged_panel_changes_no_setting() {
    let read = read_constraint_settings(&panel(&start()), start());
    assert_eq!(read, Ok(start()));
}

#[test]
fn relax_mode_keeps_four_relations_until_the_user_changes_the_set() {
    let spec = panel(&start());
    let on = checked(&spec, 2);
    assert_eq!(on.len(), 9, "eight relations and the equations: {on:?}");
    for kept in ["Coincident", "Tangent", "Smooth(G2)", "Symmetric"] {
        assert!(!on.contains(&kept), "{kept}");
    }
    assert!(spec.disabled_fields.contains("relax_fix"));
}

#[test]
fn the_bulk_buttons_change_all_types_of_their_page() {
    let press = |spec: &PropertyPanelSpec, field: &str| {
        let mut spec = spec.clone();
        follow_constraint_settings_edit(&mut spec, field);
        spec
    };
    let cleared = press(&panel(&start()), "infer_clear_all");
    let (_, settings) = read_constraint_settings(&cleared, start()).unwrap();
    assert!(settings.custom_inference_types);
    assert_eq!(settings.inference_types, SketchInferenceTypes(0));
    assert!(
        !settings.custom_relax_types,
        "the other page is not changed"
    );
    let all = press(&cleared, "infer_select_all");
    let (_, settings) = read_constraint_settings(&all, start()).unwrap();
    assert_eq!(settings, start().1);
}

#[test]
fn one_type_of_each_page_changes_only_its_bit() {
    let spec = edited(
        &panel(&start()),
        "infer_midpoint",
        PanelValue::Toggle(false),
    );
    let spec = edited(&spec, "relax_mode", PanelValue::Toggle(true));
    let spec = edited(&spec, "relax_tangent", PanelValue::Toggle(true));
    let (_, settings) = read_constraint_settings(&spec, start()).unwrap();
    assert_eq!(settings.inference_types.0, 511 & !SKETCH_INFER_MIDPOINT.0);
    let default_set = 4095 & !(1 | 2 | 4 | 8);
    let relaxed = default_set | SKETCH_RELAX_TANGENT.0;
    assert_eq!(settings.relax_types.0, relaxed);
    assert!(settings.enable_relax_mode && settings.custom_relax_types);
}

#[test]
fn without_inference_the_other_fields_wait_and_nothing_persists() {
    let spec = edited(
        &panel(&start()),
        "infer_constraints",
        PanelValue::Toggle(false),
    );
    for field in ["persist_constraints", "infer_tangent", "infer_select_all"] {
        assert!(spec.disabled_fields.contains(field), "{field}");
    }
    assert!(!spec.disabled_fields.contains("constraint_priority"));
    assert_eq!(checked(&spec, 1).len(), 10, "the fields keep their checks");
    let (options, settings) = read_constraint_settings(&spec, start()).unwrap();
    assert!(!settings.infer_constraints && !settings.persist_inferred_constraints);
    let reopened = panel(&(options, settings));
    let on_again = edited(&reopened, "infer_constraints", PanelValue::Toggle(true));
    assert!(!on_again.disabled_fields.contains("persist_constraints"));
    assert!(!checked(&on_again, 1).contains(&"Persist Constraints"));
}

#[test]
fn the_priority_and_the_general_options_are_read() {
    let label = "Parallel and Perpendicular";
    let spec = edited(
        &panel(&start()),
        "constraint_priority",
        PanelValue::Choice(label.into()),
    );
    let spec = edited(&spec, "create_dimensions", PanelValue::Toggle(false));
    let spec = edited(&spec, "over_constrained", PanelValue::Choice("Warn".into()));
    let (options, settings) = read_constraint_settings(&spec, start()).unwrap();
    assert!(!options.create_dimensions_on_value_input);
    assert_eq!(
        settings.constraint_priority,
        PRIORITY_PARALLEL_PERPENDICULAR
    );
    assert_eq!(settings.over_constrained_behavior, OVER_CONSTRAINED_PROMPT);
}

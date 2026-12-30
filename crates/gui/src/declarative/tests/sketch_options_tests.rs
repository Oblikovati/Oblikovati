// SPDX-License-Identifier: GPL-2.0-only
//! The Sketch Options panel reads back what it shows (#4308).

use super::*;
use oblikovati_api::{types::SketchSettings, wire::DocumentUnitsInfo};
use oblikovati_command_core::{
    PanelControlSpec, PanelValue, PropertyPanelSpec, SketchApplicationOptions,
};

type Settings = (SketchApplicationOptions, Option<DocumentSketchOptions>);

fn panel((options, document): &Settings) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new("Shell.SketchOptions", "Sketch Options");
    fill_sketch_options(&mut panel, options, document.as_ref());
    panel
}

/// The options of a new part whose lengths have this unit.
fn start_in(length_unit: &str) -> Settings {
    let units = DocumentUnitsInfo {
        length_unit: length_unit.into(),
        length_display_precision: 2,
        ..DocumentUnitsInfo::default()
    };
    let document = Some((part_settings(), units));
    (SketchApplicationOptions::default(), document)
}

fn edited(spec: &PropertyPanelSpec, field: &str, value: PanelValue) -> PropertyPanelSpec {
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec.clone());
    panel
        .edit_field(field, value)
        .expect("a field of the panel");
    panel.spec().expect("an open panel").clone()
}

/// The values of a new part; the default of the API type has steps of zero.
fn part_settings() -> SketchSettings {
    SketchSettings {
        x_snap_spacing: 0.1,
        y_snap_spacing: 0.1,
        snaps_per_minor_grid: 2,
        minor_lines_per_major_grid_line: 10,
        ..SketchSettings::default()
    }
}

#[test]
fn each_switch_changes_only_its_own_option() {
    let start = start_in("mm");
    let spec = panel(&start);
    let controls = spec.sections.iter().flat_map(|section| &section.controls);
    let switches = controls.filter_map(|control| match control {
        PanelControlSpec::Toggle { id, checked, .. } => Some((id.clone(), *checked)),
        _ => None,
    });
    let mut results = vec![(start.0.clone(), Some(part_settings()))];
    for (id, checked) in switches {
        let edited = edited(&spec, &id, PanelValue::Toggle(!checked));
        let read = read_sketch_options(&edited, start.clone()).unwrap();
        assert!(!results.contains(&read), "{id} has no option of its own");
        results.push(read);
    }
    assert_eq!(results.len(), 13);
}

#[test]
fn a_bad_count_is_refused_with_its_value() {
    let start = start_in("mm");
    let spec = panel(&start);
    let spec = edited(&spec, "snaps_per_minor", PanelValue::Text("2.5".into()));
    let refusal = read_sketch_options(&spec, start).unwrap_err();
    assert!(
        refusal.contains("2.5") && refusal.contains("whole number"),
        "{refusal}"
    );
}

fn x_step(spec: &PropertyPanelSpec) -> String {
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    let step = controls.find_map(|control| match control {
        PanelControlSpec::QuantityInput { id, expression, .. } if id == "x_snap_spacing" => {
            Some(expression.clone())
        }
        _ => None,
    });
    step.expect("the grid step of X")
}

#[test]
fn the_grid_steps_have_the_unit_of_the_document() {
    let start = start_in("in");
    let spec = panel(&start);
    assert_eq!(x_step(&spec), "0.04 in");
    let typed = PanelValue::Expression("0.5".into());
    let spec = edited(&spec, "x_snap_spacing", typed);
    let (_, read) = read_sketch_options(&spec, start).unwrap();
    assert_eq!(read.expect("sketch settings").x_snap_spacing, 1.27);
}

#[test]
fn a_left_grid_step_keeps_the_unit_of_the_document() {
    let typed = PanelValue::Expression("3".into());
    let spec = edited(&panel(&start_in("in")), "x_snap_spacing", typed);
    let left = super::super::snap_spacing::left_snap_spacing(&spec, "x_snap_spacing");
    assert_eq!(left.expect("a grid step").text.as_deref(), Some("3.00 in"));
}

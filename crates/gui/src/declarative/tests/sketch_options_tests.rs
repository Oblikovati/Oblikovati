// SPDX-License-Identifier: GPL-2.0-only
//! The Sketch Options panel reads back what it shows (#4308).

use super::*;
use oblikovati_api::types::SketchSettings;
use oblikovati_command_core::{
    PanelControlSpec, PanelValue, PropertyPanelSpec, SketchApplicationOptions,
};

fn panel(options: &SketchApplicationOptions, settings: &SketchSettings) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new("Shell.SketchOptions", "Sketch Options");
    panel.sections = sketch_options_sections(options, Some(settings));
    panel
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
    let start = (SketchApplicationOptions::default(), Some(part_settings()));
    let spec = panel(&start.0, start.1.as_ref().unwrap());
    let controls = spec.sections.iter().flat_map(|section| &section.controls);
    let switches = controls.filter_map(|control| match control {
        PanelControlSpec::Toggle { id, checked, .. } => Some((id.clone(), *checked)),
        _ => None,
    });
    let mut results = vec![start.clone()];
    for (id, checked) in switches {
        let edited = edited(&spec, &id, PanelValue::Toggle(!checked));
        let read = read_sketch_options(&edited, start.clone()).unwrap();
        assert!(!results.contains(&read), "{id} has no option of its own");
        results.push(read);
    }
    assert_eq!(results.len(), 11);
}

#[test]
fn a_bad_count_is_refused_with_its_value() {
    let start = (SketchApplicationOptions::default(), Some(part_settings()));
    let spec = panel(&start.0, start.1.as_ref().unwrap());
    let spec = edited(&spec, "snaps_per_minor", PanelValue::Text("2.5".into()));
    let refusal = read_sketch_options(&spec, start).unwrap_err();
    assert!(
        refusal.contains("2.5") && refusal.contains("whole number"),
        "{refusal}"
    );
}

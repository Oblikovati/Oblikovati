// SPDX-License-Identifier: GPL-2.0-only
//! Mass Properties on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_box, runtime_over_rectangle},
};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn shown(rt: &Runtime) -> Vec<(String, String)> {
    let panel = rt.shell.property_panel().active_spec().expect("a panel");
    let controls = panel.sections.iter().flat_map(|section| &section.controls);
    let row = |control: &PanelControlSpec| match control {
        PanelControlSpec::TextInput { id, value, .. } => Some((id.clone(), value.clone())),
        _ => None,
    };
    controls.filter_map(row).collect()
}

fn number(rows: &[(String, String)], name: &str) -> f64 {
    let row = rows.iter().find(|(id, _)| id == name).expect("a row");
    row.1.split(' ').next().unwrap().parse().unwrap()
}

/// A flat surface of 10 x 20 mm that starts at the origin.
fn add_sheet(rt: &mut Runtime) {
    let row = |y: f64| [0.0, 0.5, 1.0].map(|x| [x, y, 0.0]);
    let args = json!({ "uCurves": [row(0.0), row(1.0), row(2.0)] });
    let add = json!({ "kind": "networkSurface", "args": args });
    call_wire(rt, "features.add", add);
    frame(rt);
}

fn report(rt: &mut Runtime) -> Vec<(String, String)> {
    rt.start_command(COMMAND).unwrap();
    frame(rt);
    assert!(rt.commit_mass_panel());
    shown(rt)
}

#[test]
fn the_report_has_the_wanted_values_of_a_solid() {
    let mut rt = runtime_over_box();
    let rows = report(&mut rt);
    let names: Vec<_> = rows.iter().map(|(name, _)| name.as_str()).collect();
    let centroid = ["Centroid X", "Centroid Y", "Centroid Z"];
    assert_eq!(names, [&[AREA, VOLUME][..], &centroid[..]].concat());
    let mass = rt.model_mass(0.0).unwrap();
    assert!(mass.volume_mm3 > 0.0);
    assert!((number(&rows, VOLUME) - mass.volume_mm3).abs() < 1e-3);
    assert!((number(&rows, AREA) - mass.surface_area_mm2).abs() < 1e-3);
    assert!(rt.commit_mass_panel(), "OK closes the report");
    assert!(!rt.mass_panel_is_open());
}

#[test]
fn a_value_that_is_off_is_not_in_the_report() {
    let mut rt = runtime_over_box();
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    change(&mut rt, CENTROID, PanelValue::Toggle(false));
    assert!(rt.commit_mass_panel());
    let names: Vec<_> = shown(&rt).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, [AREA, VOLUME]);
}

#[test]
fn an_open_body_has_an_area_and_no_volume() {
    let mut rt = runtime_over_rectangle();
    add_sheet(&mut rt);
    let rows = report(&mut rt);
    assert!((number(&rows, AREA) - 200.0).abs() < 1e-3, "{rows:?}");
    assert!(rows.contains(&(VOLUME.to_owned(), "open".to_owned())));
    assert!((number(&rows, "Centroid Y") - 10.0).abs() < 1e-3);
}

/// The wall that gives a surface its area must not move the centroid of the solid.
#[test]
fn a_surface_does_not_move_the_centroid_of_a_solid() {
    let mut rt = runtime_over_box();
    let solid = report(&mut rt);
    add_sheet(&mut rt);
    let both = report(&mut rt);
    assert_eq!(number(&both, "Centroid X"), number(&solid, "Centroid X"));
    assert!((number(&both, AREA) - number(&solid, AREA) - 200.0).abs() < 1e-3);
}

fn choose(rt: &mut Runtime, field: &str, value: &str) {
    change(rt, field, PanelValue::Choice(value.into()));
}

fn open(rt: &mut Runtime) {
    rt.start_command(COMMAND).unwrap();
    frame(rt);
}

/// A closed body without a cavity encloses the same volume as the body has.
#[test]
fn the_shell_interior_of_a_box_is_its_volume() {
    let mut rt = runtime_over_box();
    let solid = report(&mut rt);
    open(&mut rt);
    choose(&mut rt, "Type", "Shell Interior");
    assert!(rt.commit_mass_panel());
    let inside = shown(&rt);
    for name in [VOLUME, "Centroid X", "Centroid Z"] {
        let gap = (number(&inside, name) - number(&solid, name)).abs();
        assert!(gap < 1e-3, "{name}: {gap}");
    }
}

#[test]
fn an_open_shell_has_no_interior() {
    let mut rt = runtime_over_rectangle();
    add_sheet(&mut rt);
    open(&mut rt);
    choose(&mut rt, "Type", "Shell Interior");
    assert!(rt.commit_mass_panel());
    assert!(rt.status_message.contains("expected closed shells"));
}

#[test]
fn the_centroid_point_is_one_undo_step() {
    let mut rt = runtime_over_box();
    let points = |rt: &mut Runtime| {
        let reply = call_wire(rt, "workPoints.list", json!({}));
        reply["points"].as_array().map_or(0, Vec::len)
    };
    let before = points(&mut rt);
    open(&mut rt);
    change(&mut rt, "Create Centroid Point", PanelValue::Toggle(true));
    assert!(rt.commit_mass_panel());
    assert_eq!(points(&mut rt), before + 1);
    rt.start_command("Edit.Undo").unwrap();
    frame(&mut rt);
    assert_eq!(points(&mut rt), before);
}

#[test]
fn a_tolerance_outside_its_limits_is_refused_and_reset_gives_the_usual_one() {
    let mut rt = runtime_over_box();
    open(&mut rt);
    let text = |value: &str| PanelValue::Expression(value.into());
    change(&mut rt, "Tolerance", text("0.05"));
    assert_eq!(percent(&rt), "5 %");
    change(&mut rt, "Tolerance", text("3"));
    assert!(rt.commit_mass_panel());
    assert!(rt.status_message.contains("expected a number from"));
    change(&mut rt, "Reset", PanelValue::Toggle(true));
    assert_eq!(percent(&rt), "1 %");
}

fn percent(rt: &Runtime) -> String {
    let panel = rt.shell.property_panel().active_spec().expect("a panel");
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    let field = controls.find(|control| control.id() == "tolerancePercent");
    match field {
        Some(PanelControlSpec::QuantityInput { expression, .. }) => expression.clone(),
        other => panic!("expected the second tolerance, got {other:?}"),
    }
}

#[test]
fn a_part_without_a_body_gives_a_reason() {
    let mut rt = runtime_over_rectangle();
    rt.start_command(COMMAND).unwrap();
    assert!(rt.commit_mass_panel());
    assert!(rt.status_message.contains("expected a part with a body"));
}

// SPDX-License-Identifier: GPL-2.0-only

use oblikovati_command_core::CommandCatalog;
use oblikovati_foundation::{DocumentKind, RawPackageSections};
use oblikovati_parameters::{
    DerivedParameterTable, ParameterKind, ParameterSheet, handle_parameters_wire,
    register_parameters_slices, resolve_iso_fit,
};
use serde_json::json;

#[test]
fn parameter_sheet_evaluates_expressions_propagates_updates_and_round_trips_opd() {
    let mut sheet = ParameterSheet::new();
    sheet
        .add("width", ParameterKind::User, "40 mm", "mm")
        .unwrap();
    sheet
        .add("height", ParameterKind::User, "width * 2 + 10 mm", "mm")
        .unwrap();
    sheet
        .add(
            "diag",
            ParameterKind::Model,
            "sqrt(width^2 + height^2)",
            "mm",
        )
        .unwrap();
    sheet
        .add("angle", ParameterKind::User, "45 deg", "deg")
        .unwrap();
    sheet
        .add("proj", ParameterKind::User, "cos(angle) * 1", "ul")
        .unwrap();
    assert_eq!(sheet.len(), 5);
    assert!(!sheet.is_empty());
    assert!((sheet.get("height").unwrap().quantity.value - 9.0).abs() < 1e-9);
    assert!(
        (sheet.get("proj").unwrap().quantity.value - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-9
    );

    // Updating width cascades into height & diag.
    let changed = sheet.set_expression("width", "50 mm").unwrap();
    assert!(changed.len() >= 3);
    assert!((sheet.get("height").unwrap().quantity.value - 11.0).abs() < 1e-9);

    // Cyclic dependency rejected without corrupting live sheet.
    assert!(sheet.set_expression("width", "height + 1 mm").is_err());
    assert!((sheet.get("width").unwrap().quantity.value - 5.0).abs() < 1e-9);

    // Referenced parameter cannot be deleted; leaf can.
    assert!(sheet.delete("width").is_err());
    assert_eq!(sheet.delete("proj").unwrap().name, "proj");

    // ISO fit & group & derived table.
    let fit = resolve_iso_fit(20.0, "H7").unwrap();
    assert!(fit.upper_mm > 0.0 && fit.lower_mm == 0.0);
    assert!(resolve_iso_fit(20.0, "g6").unwrap().upper_mm < 0.0);
    assert!(resolve_iso_fit(20.0, "h6").unwrap().lower_mm < 0.0);
    assert!(resolve_iso_fit(20.0, "k6").unwrap().lower_mm > 0.0);
    assert!(resolve_iso_fit(20.0, "p6").unwrap().lower_mm > 0.0);
    assert!(resolve_iso_fit(0.0, "H7").is_err());
    assert!(resolve_iso_fit(20.0, "Z99").is_err());

    sheet.set_tolerance("width", fit).unwrap();
    sheet.set_group("width", Some("Primary".into())).unwrap();
    sheet
        .link_derived_table(DerivedParameterTable {
            name: "Master".into(),
            source_path: "master.opd".into(),
            parameter_names: vec!["width".into()],
        })
        .unwrap();
    assert_eq!(sheet.derived_tables().len(), 1);

    // Private .opd section round-trip.
    let mut raw = RawPackageSections::new(3, DocumentKind::Part, "Part1");
    sheet.encode_section(&mut raw).unwrap();
    let restored = ParameterSheet::decode_section(&raw).unwrap();
    assert!((restored.get("height").unwrap().quantity.value - 11.0).abs() < 1e-9);
}

#[test]
fn parameters_slice_registers_in_catalog_and_dispatches_wire_methods() {
    let mut catalog = CommandCatalog::new();
    register_parameters_slices(&mut catalog).unwrap();
    assert!(catalog.resolve_word_or_alias("FX").is_some());
    assert_eq!(catalog.search("parameters").len(), 1);

    let mut sheet = ParameterSheet::new();
    handle_parameters_wire(
        &mut sheet,
        "parameters.add",
        &json!({"name": "d0", "expression": "25 mm", "unit": "mm"}),
    )
    .unwrap();
    let got = handle_parameters_wire(&mut sheet, "parameters.get", &json!({"name": "d0"})).unwrap();
    assert_eq!(got["name"], "d0");
    let listed = handle_parameters_wire(&mut sheet, "parameters.list", &json!({})).unwrap();
    assert_eq!(listed["parameters"].as_array().unwrap().len(), 1);
    handle_parameters_wire(
        &mut sheet,
        "parameters.set",
        &json!({"name": "d0", "expression": "max(10 mm, min(30 mm, 20 mm))"}),
    )
    .unwrap();
    assert!((sheet.get("d0").unwrap().quantity.value - 2.0).abs() < 1e-9);
    handle_parameters_wire(
        &mut sheet,
        "units.set",
        &json!({"length": "in", "angle": "rad"}),
    )
    .unwrap();
    let units = handle_parameters_wire(&mut sheet, "units.get", &json!({})).unwrap();
    assert_eq!(units["length"], "in");
    handle_parameters_wire(&mut sheet, "parameters.delete", &json!({"name": "d0"})).unwrap();
    assert!(sheet.is_empty());
    assert!(handle_parameters_wire(&mut sheet, "parameters.unknown", &json!({})).is_err());
}

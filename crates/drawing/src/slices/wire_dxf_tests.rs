// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests verifying DXF `emit_dimension` delegates to `format_wire_text` (#4301).

use crate::{
    model::{
        DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument, DrawingToleranceMethod,
    },
    slices::{DrawingSheetModel, wire_dxf::build_active_sheet_dxf},
};

#[test]
fn the_dxf_file_has_the_frame_and_the_title_block_of_the_sheet() {
    let dxf = build_active_sheet_dxf(
        &DrawingDocument::new(),
        &DrawingSheetModel::default(),
        "R2018",
    )
    .unwrap();
    assert!(dxf.content.contains("Size A3"), "{}", dxf.content);
    assert!(dxf.entity_count > 4, "the paper has only four lines");
}

fn sample_dim(name: &str, kind: DrawingDimensionKind, value_mm: f64) -> DrawingDimensionDefinition {
    DrawingDimensionDefinition::new(
        name,
        "Front",
        kind,
        [0.0, 0.0],
        [value_mm, 0.0],
        [value_mm * 0.5, -8.0],
        value_mm,
    )
}

#[test]
fn dxf_emit_dimension_formats_limits_stacked_diameter_and_dual_unit() {
    let mut doc = DrawingDocument::new();
    let mut dim = sample_dim("D1", DrawingDimensionKind::LinearHorizontal, 25.4);
    dim.wire_type = Some("diameter".into());
    dim.tolerance_method = DrawingToleranceMethod::LimitsStacked;
    dim.upper_tolerance = 0.05;
    dim.lower_tolerance = 0.02;
    dim.dual_unit = true;
    dim.prefix = "TYP ".into();
    dim.suffix = " mm".into();
    doc.add_drawing_dimension(0, dim).expect("add dim");
    let dxf =
        build_active_sheet_dxf(&doc, &DrawingSheetModel::default(), "R2018").expect("export dxf");
    // The two limits are one above the other, as on the sheet, thus each piece is a text.
    for piece in ["TYP Ø", "25.45", "25.38", " [1.000 in] mm"] {
        let is_text = dxf.content.lines().any(|line| line == piece);
        assert!(is_text, "expected the text {piece:?} in:\n{}", dxf.content);
    }
}

#[test]
fn dxf_emit_dimension_formats_radius_limits_linear_and_override() {
    let mut doc = DrawingDocument::new();
    let mut rad = sample_dim("R1", DrawingDimensionKind::Radius, 20.0);
    rad.tolerance_method = DrawingToleranceMethod::LimitsLinear;
    rad.upper_tolerance = 0.05;
    rad.lower_tolerance = 0.02;
    doc.add_drawing_dimension(0, rad).expect("add rad");
    let mut ovr = sample_dim("R2", DrawingDimensionKind::Radius, 15.0);
    ovr.override_displayed_value = true;
    ovr.displayed_value_override = "CUSTOM".into();
    doc.add_drawing_dimension(0, ovr).expect("add ovr");
    let dxf =
        build_active_sheet_dxf(&doc, &DrawingSheetModel::default(), "R2018").expect("export dxf");
    assert!(dxf.content.contains("R19.98 - 20.05"), "{}", dxf.content);
    assert!(dxf.content.contains("RCUSTOM"), "{}", dxf.content);
}

#[test]
fn dxf_emit_dimension_formats_templated_angular_dimension() {
    let mut doc = DrawingDocument::new();
    let mut ang = sample_dim("A1", DrawingDimensionKind::LinearAligned, 0.0);
    ang.wire_type = Some("angular".into());
    ang.value_deg = 45.0;
    ang.prefix = "CHAMFER ".into();
    ang.suffix = " TYP".into();
    ang.text_template = "(<<>>)".into();
    doc.add_drawing_dimension(0, ang).expect("add ang");
    let dxf =
        build_active_sheet_dxf(&doc, &DrawingSheetModel::default(), "R2018").expect("export dxf");
    assert!(
        dxf.content.contains("CHAMFER (45.00°) TYP"),
        "expected formatted angular text in DXF:\n{}",
        dxf.content
    );
}

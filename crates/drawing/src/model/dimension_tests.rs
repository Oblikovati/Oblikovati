// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for drawing general dimensions, tolerance formatting, and local dimension styles.
use super::DrawingDocument;
use super::dimension::{
    DrawingArrowheadStyle, DrawingDimensionDefinition, DrawingDimensionKind,
    DrawingInspectionShape, DrawingToleranceMethod,
};
use super::dimension_style::{DrawingDimensionStyle, DrawingLinearUnit};
use oblikovati_api::types::DRAFTING_ISO;

#[test]
fn formats_radius_basic_reference_symmetric_deviation_and_limits() {
    let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    let mut dim = DrawingDimensionDefinition::new(
        "Dim1",
        "VIEW1",
        DrawingDimensionKind::Radius,
        [10.0, 10.0],
        [12.0, 10.0],
        [15.0, 14.0],
        2.0,
    );
    assert_eq!(dim.format(&style).primary_text, "R2.00");

    dim.kind = DrawingDimensionKind::LinearHorizontal;
    dim.model_value_mm = 76.582;
    assert_eq!(dim.format(&style).primary_text, "76.58");

    dim.precision = Some(1);
    assert_eq!(dim.format(&style).primary_text, "76.6");

    dim.tolerance_method = DrawingToleranceMethod::Basic;
    let basic = dim.format(&style);
    assert_eq!(basic.primary_text, "76.6");
    assert!(basic.basic_frame);

    dim.tolerance_method = DrawingToleranceMethod::Reference;
    let reference = dim.format(&style);
    assert_eq!(reference.primary_text, "(76.6)");
    assert!(!reference.basic_frame);

    dim.tolerance_method = DrawingToleranceMethod::Symmetric;
    assert_eq!(dim.format(&style).primary_text, "76.6 \u{00B1} 0.00");

    dim.tolerance_method = DrawingToleranceMethod::Deviation;
    let dev = dim.format(&style);
    assert_eq!(dev.primary_text, "76.6");
    assert_eq!(dev.stacked_upper.as_deref(), Some("+0.00"));
    assert_eq!(dev.stacked_lower.as_deref(), Some("-0.00"));

    dim.tolerance_method = DrawingToleranceMethod::LimitsStacked;
    let lim_s = dim.format(&style);
    assert_eq!(lim_s.stacked_upper.as_deref(), Some("76.6"));
    assert_eq!(lim_s.stacked_lower.as_deref(), Some("76.6"));

    dim.tolerance_method = DrawingToleranceMethod::LimitsLinear;
    assert_eq!(dim.format(&style).primary_text, "76.6 - 76.6");

    dim.tolerance_method = DrawingToleranceMethod::Max;
    assert_eq!(dim.format(&style).primary_text, "76.6 MAX");

    dim.tolerance_method = DrawingToleranceMethod::Min;
    assert_eq!(dim.format(&style).primary_text, "76.6 MIN");
}

#[test]
fn formats_fits_hidden_value_and_inspection_shape() {
    let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    let mut dim = DrawingDimensionDefinition::new(
        "Dim1",
        "VIEW1",
        DrawingDimensionKind::LinearHorizontal,
        [0.0, 0.0],
        [76.582, 0.0],
        [38.0, -10.0],
        76.582,
    );
    dim.tolerance_method = DrawingToleranceMethod::LimitsFitsStacked;
    let stacked = dim.format(&style);
    assert_eq!(stacked.primary_text, "76.58");
    assert_eq!(stacked.stacked_upper.as_deref(), Some("H7"));
    assert_eq!(stacked.stacked_lower.as_deref(), Some("h7"));
    assert!(stacked.stacked_divider);

    dim.tolerance_method = DrawingToleranceMethod::LimitsFitsLinear;
    assert_eq!(dim.format(&style).primary_text, "76.58 H7/h7");

    dim.tolerance_method = DrawingToleranceMethod::LimitsFitsShowTolerance;
    dim.hole_fit = "H8".into();
    let show_tol = dim.format(&style);
    assert_eq!(show_tol.primary_text, "76.58 H8");
    assert!(show_tol.stacked_in_parens);

    dim.hide_dimension_value = true;
    dim.text_template.clear();
    assert_eq!(dim.format(&style).primary_text, "<TEXT>");

    dim.hide_dimension_value = false;
    dim.inspection_enabled = true;
    dim.inspection_shape = DrawingInspectionShape::Rounded;
    assert_eq!(
        dim.format(&style).inspection_shape,
        DrawingInspectionShape::Rounded
    );
}

#[test]
fn document_dimension_crud_and_independent_style_copy() {
    let mut doc = DrawingDocument::new();
    let mut dim = DrawingDimensionDefinition::new(
        "",
        "VIEW1",
        DrawingDimensionKind::LinearHorizontal,
        [0.0, 0.0],
        [25.4, 0.0],
        [12.7, -8.0],
        25.4,
    );
    let name = doc.add_drawing_dimension(0, dim.clone()).expect("add dim");
    assert_eq!(name, "Dim1");
    assert_eq!(doc.dimensions_on_sheet(0).len(), 1);

    dim.name = name.clone();
    dim.first_arrowhead_style = DrawingArrowheadStyle::Open;
    dim.second_arrowhead_style = DrawingArrowheadStyle::Circle;
    doc.update_drawing_dimension(0, dim.clone())
        .expect("update dim");
    let stored = doc.dimensions_on_sheet(0)[0];
    assert_eq!(stored.first_arrowhead_style, DrawingArrowheadStyle::Open);
    assert_eq!(stored.second_arrowhead_style, DrawingArrowheadStyle::Circle);

    let mut copied = doc
        .copy_dimension_style("Default (ISO)", "Copy of Default (ISO)", true)
        .expect("copy style");
    copied.linear_unit = DrawingLinearUnit::Inches;
    copied.unit_string = true;
    doc.save_dimension_style(copied).expect("save copy");

    let orig = doc.resolve_dimension_style(None);
    assert!(!orig.unit_string);
    let resolved_copy = doc.resolve_dimension_style(Some("Copy of Default (ISO)"));
    assert!(resolved_copy.unit_string);
    assert_eq!(dim.format(&resolved_copy).primary_text, "1.00 in");
    assert_eq!(dim.format(&orig).primary_text, "25.40");
}

#[test]
fn text_template_suffix_and_baseline_set_batch_update() {
    let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    let mut dim = DrawingDimensionDefinition::new(
        "Dim1",
        "VIEW1",
        DrawingDimensionKind::LinearHorizontal,
        [0.0, 0.0],
        [28.0, 0.0],
        [14.0, -10.0],
        28.0,
    );
    dim.precision = Some(0);
    dim.text_template = "<<>> TYP".into();
    assert_eq!(dim.format(&style).primary_text, "28 TYP");

    let mut doc = DrawingDocument::new();
    let set_id = doc.next_baseline_set_id(0);
    assert_eq!(set_id, "BaselineSet1");
    dim.baseline_set_id = Some(set_id.clone());
    doc.add_drawing_dimension(0, dim.clone()).expect("add");
    assert_eq!(doc.next_baseline_set_id(0), "BaselineSet2");

    dim.precision = Some(2);
    doc.update_drawing_dimensions(0, vec![dim])
        .expect("batch update");
    assert_eq!(doc.dimensions_on_sheet(0)[0].precision, Some(2));
    assert_eq!(
        doc.dimensions_on_sheet(0)[0].baseline_set_id.as_deref(),
        Some("BaselineSet1")
    );
}

fn sample_linear_dim(value_mm: f64) -> DrawingDimensionDefinition {
    DrawingDimensionDefinition::new(
        "L1",
        "VIEW1",
        DrawingDimensionKind::LinearHorizontal,
        [0.0, 0.0],
        [value_mm, 0.0],
        [value_mm * 0.5, -8.0],
        value_mm,
    )
}

#[test]
fn wire_text_formats_limits_stacked_prefix_suffix_and_hidden() {
    let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    let mut lin = sample_linear_dim(20.0);
    lin.tolerance_method = DrawingToleranceMethod::LimitsStacked;
    lin.upper_tolerance = 0.05;
    lin.lower_tolerance = 0.02;
    assert_eq!(lin.format_wire_text("horizontal", &style), "20.05 / 19.98");
    lin.tolerance_method = DrawingToleranceMethod::Default;
    lin.prefix = "TYP ".into();
    lin.suffix = " mm".into();
    assert_eq!(lin.format_wire_text("horizontal", &style), "TYP 20.00 mm");
    lin.prefix.clear();
    lin.suffix.clear();
    lin.text_template = "NOTE <<>> REF".into();
    lin.hide_dimension_value = true;
    assert_eq!(lin.format_wire_text("horizontal", &style), "NOTE  REF");
}

#[test]
fn wire_text_unifies_diameter_symbol_across_normal_and_limits_stacked() {
    let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    let mut dia = sample_linear_dim(40.0);
    dia.kind = DrawingDimensionKind::Radius;
    dia.tolerance_method = DrawingToleranceMethod::Reference;
    assert_eq!(dia.format_wire_text("diameter", &style), "(Ø40.00)");
    dia.tolerance_method = DrawingToleranceMethod::Default;
    dia.text_template = "2X <<>>".into();
    assert_eq!(dia.format_wire_text("diameter", &style), "2X Ø40.00");
    dia.tolerance_method = DrawingToleranceMethod::LimitsStacked;
    dia.upper_tolerance = 0.05;
    dia.lower_tolerance = 0.02;
    assert_eq!(
        dia.format_wire_text("diameter", &style),
        "2X Ø40.05 / 39.98"
    );
}

#[test]
fn wire_text_orders_override_after_hidden_and_places_dual_unit_before_suffix() {
    let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    let mut dim = sample_linear_dim(25.4);
    dim.prefix = "TYP ".into();
    dim.suffix = " mm".into();
    dim.dual_unit = true;
    assert_eq!(
        dim.format_wire_text("horizontal", &style),
        "TYP 25.40 [1.000 in] mm"
    );
    dim.dual_unit = false;
    dim.override_displayed_value = true;
    dim.displayed_value_override = "42".into();
    assert_eq!(dim.format_wire_text("diameter", &style), "TYP Ø42 mm");
    dim.hide_dimension_value = true;
    assert_eq!(dim.format_wire_text("diameter", &style), "TYP  mm");
}

#[test]
fn limits_linear_and_sheet_limits_stacked_emit_diameter_symbol() {
    let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    let mut dia = sample_linear_dim(40.0);
    dia.wire_type = Some("diameter".into());
    dia.upper_tolerance = 0.05;
    dia.lower_tolerance = 0.02;
    dia.tolerance_method = DrawingToleranceMethod::LimitsStacked;
    assert_eq!(dia.format(&style).primary_text, "Ø");
    dia.tolerance_method = DrawingToleranceMethod::LimitsLinear;
    assert_eq!(dia.format(&style).primary_text, "Ø39.98 - 40.05");
    assert_eq!(dia.format_wire_text("diameter", &style), "Ø39.98 - 40.05");
}

#[test]
fn limits_linear_and_sheet_limits_stacked_emit_radius_symbol() {
    let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    let mut rad = sample_linear_dim(20.0);
    rad.kind = DrawingDimensionKind::Radius;
    rad.upper_tolerance = 0.05;
    rad.lower_tolerance = 0.02;
    rad.tolerance_method = DrawingToleranceMethod::LimitsStacked;
    assert_eq!(rad.format(&style).primary_text, "R");
    rad.tolerance_method = DrawingToleranceMethod::LimitsLinear;
    assert_eq!(rad.format(&style).primary_text, "R19.98 - 20.05");
    assert_eq!(rad.format_wire_text("radius", &style), "R19.98 - 20.05");
}

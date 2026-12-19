// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::DRAFTING_ISO;

#[test]
fn ordinate_origin_and_dimensions_crud_and_visibility() {
    let mut doc = DrawingDocument::new();
    let origin = DrawingOrdinateOrigin::new("", "VIEW1", [100.0, 120.0]);
    let origin_name = doc.add_ordinate_origin(0, origin).unwrap();
    assert_eq!(origin_name, "OrdOrigin1");
    assert!(doc.ordinate_origins_on_sheet(0)[0].indicator_visible);

    let dim = DrawingOrdinateDimension::new(
        "",
        "VIEW1",
        &origin_name,
        DrawingOrdinateAxis::Vertical,
        [130.0, 145.0],
        [180.0, 145.0],
        25.0,
    );
    let dim_name = doc.add_ordinate_dimension(0, dim).unwrap();
    assert_eq!(dim_name, "Ord1");
    let style = doc.resolve_dimension_style(None);
    assert_eq!(
        doc.ordinate_dimensions_on_sheet(0)[0].format(&style),
        "25.00"
    );

    doc.set_ordinate_origin_visibility(0, &origin_name, false)
        .unwrap();
    assert!(!doc.ordinate_origins_on_sheet(0)[0].indicator_visible);
    assert_eq!(doc.ordinate_dimensions_on_sheet(0).len(), 1);

    doc.set_ordinate_origin_visibility(0, &origin_name, true)
        .unwrap();
    assert!(doc.ordinate_origins_on_sheet(0)[0].indicator_visible);

    assert!(doc.delete_ordinate_dimension(0, &dim_name).unwrap());
    assert!(doc.ordinate_dimensions_on_sheet(0).is_empty());
}

#[test]
fn ordinate_precision_and_template_formatting() {
    let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    let mut dim = DrawingOrdinateDimension::new(
        "Ord1",
        "VIEW1",
        "OrdOrigin1",
        DrawingOrdinateAxis::Horizontal,
        [112.5, 120.0],
        [112.5, 170.0],
        12.5,
    );
    dim.precision = Some(3);
    dim.text_template = "<<>> TYP".into();
    assert_eq!(dim.format(&style), "12.500 TYP");
}

#[test]
fn ordinate_set_signed_formatting_and_direction_reversal() {
    let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    let mut neg_side = DrawingOrdinateDimension::new(
        "Ord1",
        "VIEW1",
        "OrdOrigin1",
        DrawingOrdinateAxis::Vertical,
        [100.0, 105.0],
        [180.0, 105.0],
        15.0,
    );
    neg_side.ordinate_set_id = Some("OrdSet1".into());
    neg_side.signed_delta_mm = Some(-15.0);

    let mut origin_zero = DrawingOrdinateDimension::new(
        "Ord2",
        "VIEW1",
        "OrdOrigin1",
        DrawingOrdinateAxis::Vertical,
        [100.0, 120.0],
        [180.0, 120.0],
        0.0,
    );
    origin_zero.ordinate_set_id = Some("OrdSet1".into());
    origin_zero.signed_delta_mm = Some(0.0);

    // Positive Both Directions enabled: nonzero stays positive even when reversed.
    neg_side.set_options.reverse_direction = true;
    assert_eq!(neg_side.format(&style), "15.00");
    assert_eq!(origin_zero.format(&style), "0.00");

    // Turning off Positive Both Directions shows opposite signs while keeping zero unsigned.
    neg_side.set_options.positive_both_directions = false;
    origin_zero.set_options.positive_both_directions = false;
    origin_zero.set_options.reverse_direction = true;
    assert_eq!(neg_side.format(&style), "15.00");
    assert_eq!(origin_zero.format(&style), "0.00");

    // Reversing direction again flips the sign of nonzero members without altering magnitude or zero.
    neg_side.set_options.reverse_direction = false;
    assert_eq!(neg_side.format(&style), "-15.00");
    assert_eq!(origin_zero.format(&style), "0.00");
}

#[test]
fn unit_string_suffix_follows_the_style_unit_and_toggle() {
    let mut style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
    assert_eq!(style.unit_string_suffix(), "");
    style.unit_string = true;
    assert_eq!(style.unit_string_suffix(), " mm");
    style.linear_unit = crate::model::dimension_style::DrawingLinearUnit::Inches;
    assert_eq!(style.unit_string_suffix(), " in");
}

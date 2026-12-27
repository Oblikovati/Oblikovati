// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the angular-dimension apex helper in `wire_dimensions_ext`.

use crate::slices::wire_dimensions_ext::line_intersection;

#[test]
fn line_intersection_finds_the_apex_of_two_crossing_edges() {
    let (da, db) = ([1.0, 0.0], [0.0, 1.0]);
    let cross = da[0] * db[1] - da[1] * db[0];
    let apex = line_intersection([-5.0, 2.0], da, [3.0, -7.0], db, cross);
    assert_eq!(apex, [3.0, 2.0]);
}

#[test]
fn line_intersection_extends_edges_that_do_not_touch() {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let (da, db) = ([s, s], [s, -s]);
    let cross = da[0] * db[1] - da[1] * db[0];
    let apex = line_intersection([0.0, 0.0], da, [10.0, 0.0], db, cross);
    // tol:metric — two rounded 1/sqrt(2) products; 1e-12 mm is far below sheet resolution.
    assert!(
        (apex[0] - 5.0).abs() < 1e-12 && (apex[1] - 5.0).abs() < 1e-12,
        "{apex:?}"
    );
}

fn sample_dim(
    name: &str,
    kind: crate::model::DrawingDimensionKind,
    val: f64,
) -> crate::model::DrawingDimensionDefinition {
    crate::model::DrawingDimensionDefinition::new(
        name,
        "Front",
        kind,
        [0.0, 0.0],
        [val, 0.0],
        [val * 0.5, -8.0],
        val,
    )
}

#[test]
fn workspace_host_set_text_style_formats_limits_stacked_and_dual_unit() {
    use crate::model::{DrawingDimensionKind, DrawingDocument, DrawingToleranceMethod};
    use oblikovati_api::wire::{DimensionResult, METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE};
    let mut doc = DrawingDocument::new();
    let mut dim = sample_dim("L1", DrawingDimensionKind::LinearHorizontal, 25.4);
    dim.tolerance_method = DrawingToleranceMethod::LimitsStacked;
    dim.upper_tolerance = 0.05;
    dim.lower_tolerance = 0.02;
    doc.add_drawing_dimension(0, dim).expect("add dim");
    let args = r#"{"name":"L1","prefix":"TYP ","suffix":" mm","dualUnit":true}"#;
    let raw = crate::slices::wire_dimensions::try_dispatch_dimensions(
        &mut doc,
        &crate::models::DrawingModels::default(),
        METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE,
        args,
    )
    .expect("dispatch")
    .expect("setTextStyle ok");
    let res: DimensionResult = serde_json::from_str(&raw).expect("decode result");
    assert_eq!(res.dimension.text, "TYP 25.45 / 25.38 [1.000 in] mm");
    assert!(res.dimension.dual_unit);
}

#[test]
fn workspace_host_to_dim_info_preserves_angular_prefix_suffix_and_template() {
    use crate::model::{DrawingDimensionKind, DrawingDocument};
    let doc = DrawingDocument::new();
    let mut ang = sample_dim("A1", DrawingDimensionKind::LinearAligned, 0.0);
    ang.wire_type = Some("angular".into());
    ang.value_deg = 45.0;
    ang.prefix = "CHAMFER ".into();
    ang.suffix = " TYP".into();
    ang.text_template = "(<<>>)".into();
    let info = crate::slices::wire_dimensions_fmt::to_dim_info(&doc, &ang);
    assert_eq!(info.text, "CHAMFER (45.00°) TYP");
}

#[test]
fn limits_stacked_and_linear_honor_override_displayed_value() {
    use crate::model::{DrawingDimensionKind, DrawingDocument, DrawingToleranceMethod};
    let style = DrawingDocument::new().resolve_dimension_style(None);
    let mut dim = sample_dim("L2", DrawingDimensionKind::LinearHorizontal, 25.0);
    dim.upper_tolerance = 0.05;
    dim.lower_tolerance = 0.02;
    dim.override_displayed_value = true;
    dim.displayed_value_override = "CUSTOM".into();
    for method in [
        DrawingToleranceMethod::LimitsStacked,
        DrawingToleranceMethod::LimitsLinear,
    ] {
        dim.tolerance_method = method;
        assert_eq!(dim.format(&style).primary_text, "CUSTOM");
        assert_eq!(dim.format_wire_text("horizontal", &style), "CUSTOM");
    }
}

#[test]
fn radius_limits_stacked_wire_text_preserves_r_prefix() {
    use crate::model::{DrawingDimensionKind, DrawingDocument, DrawingToleranceMethod};
    let style = DrawingDocument::new().resolve_dimension_style(None);
    let mut rad = sample_dim("R1", DrawingDimensionKind::Radius, 20.0);
    rad.tolerance_method = DrawingToleranceMethod::LimitsStacked;
    rad.upper_tolerance = 0.05;
    rad.lower_tolerance = 0.02;
    assert_eq!(rad.format_wire_text("radius", &style), "R20.05 / 19.98");
}

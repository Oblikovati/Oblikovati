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

#[test]
fn workspace_host_to_dim_info_formats_limits_stacked_and_dual_unit() {
    use crate::model::{
        DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument, DrawingToleranceMethod,
    };
    let doc = DrawingDocument::new();
    let mut dim = DrawingDimensionDefinition::new(
        "L1",
        "Front",
        DrawingDimensionKind::LinearHorizontal,
        [0.0, 0.0],
        [25.4, 0.0],
        [12.7, -8.0],
        25.4,
    );
    dim.tolerance_method = DrawingToleranceMethod::LimitsStacked;
    dim.upper_tolerance = 0.05;
    dim.lower_tolerance = 0.02;
    dim.dual_unit = true;
    dim.text_template = "TYP <<>> mm".into();
    let info = crate::slices::wire_dimensions_fmt::to_dim_info(&doc, &dim);
    assert_eq!(info.text, "TYP 25.45 / 25.38 [1.000 in] mm");
    assert!(info.dual_unit);
}

#[test]
fn workspace_host_to_dim_info_preserves_angular_prefix_suffix_and_template() {
    use crate::model::{DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument};
    let doc = DrawingDocument::new();
    let mut ang = DrawingDimensionDefinition::new(
        "A1",
        "Front",
        DrawingDimensionKind::LinearAligned,
        [0.0, 0.0],
        [10.0, 0.0],
        [5.0, 5.0],
        0.0,
    );
    ang.wire_type = Some("angular".into());
    ang.value_deg = 45.0;
    ang.prefix = "CHAMFER ".into();
    ang.suffix = " TYP".into();
    ang.text_template = "(<<>>)".into();
    let info = crate::slices::wire_dimensions_fmt::to_dim_info(&doc, &ang);
    assert_eq!(info.text, "CHAMFER (45.00°) TYP");
}

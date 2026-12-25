// SPDX-License-Identifier: GPL-2.0-only
//! The text and the lines of the dimension labels that a document gives (#4308).

use crate::document_sketch::{DocumentSketchId, DocumentSketches, SketchLineStyle};
use crate::sketch::SketchPlane;
use crate::slices::SketchConstraintSlice;
use crate::tests::shape_fixture::*;
use oblikovati_api::types::*;
use oblikovati_api::wire::AddDimensionArgs;
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use oblikovati_parameters::ParameterSheet;

const SKETCH: DocumentSketchId = DocumentSketchId(500);
const PARAMETER: u64 = 91;

fn dimension(kind: &str, entities: &[u64]) -> AddDimensionArgs {
    AddDimensionArgs {
        kind: kind.into(),
        entities: Some(entities.to_vec()),
        ..Default::default()
    }
}

fn sheet(source: &str) -> ParameterSheet {
    let mut sheet = no_parameters();
    let added = sheet.insert_expression(PARAMETER, "d0", MODEL_PARAM, source);
    added.unwrap_or_else(|cause| panic!("{source}: {cause}"));
    sheet
}

fn document(request: &AddDimensionArgs) -> DocumentSketches {
    let mut sketch = sketch_of_each_shape();
    let added = SketchConstraintSlice::add_dimension(&mut sketch, request, 90, PARAMETER);
    added.unwrap_or_else(|cause| panic!("{}: {cause}", request.kind));
    let mut sketches = DocumentSketches::default();
    let added = sketches.add(SKETCH, "Sketch1", SketchPlane::xy(), sketch);
    added.expect("sketch");
    sketches
}

fn annotations(sketches: &DocumentSketches, sheet: &ParameterSheet) -> Vec<SketchAnnotation> {
    sketches.annotations(sheet, |_| Ok((SketchPlane::xy(), Vec::new(), None)))
}

fn label(request: &AddDimensionArgs, sheet: &ParameterSheet) -> SketchDimensionLabel {
    let mut found = annotations(&document(request), sheet);
    match (found.pop(), found.len()) {
        (Some(SketchAnnotation::Dimension(label)), 0) => *label,
        other => panic!("{other:?}: expected one label"),
    }
}

/// The text of a radius of 1 cm with a parameter of 40 mm.
fn text(sheet: &ParameterSheet) -> String {
    label(&dimension("radius", &[CIRCLE]), sheet).text
}

#[test]
fn every_dimension_has_a_label_near_its_geometry() {
    let cases: [(&str, &[u64], [f64; 2], bool); 12] = [
        ("distance", &[1, 4], [-0.4, 1.0], true),
        ("radius", &[CIRCLE], [13.4, 1.4], true),
        ("diameter", &[CIRCLE], [13.4, 1.4], true),
        ("arcLength", &[ARC], [2.8, 10.8], true),
        (
            "ellipseRadius",
            &[ELLIPSE],
            [10.0 - 3.0 * 0.1_f64.cos(), 8.0 - 3.0 * 0.1_f64.sin()],
            false,
        ),
        (
            "ellipseMinorRadius",
            &[ELLIPSE],
            [10.0 - 3.0 * 0.1_f64.cos(), 8.0 - 3.0 * 0.1_f64.sin()],
            false,
        ),
        // On the bisector below the flat line, at the distance of its middle from the corner. The
        // place between the lines is in the sector of the supplement.
        (
            "angle",
            &[FLAT_LINE, STEEP_LINE],
            [3.437472242291, -3.175696174410],
            true,
        ),
        ("threePointAngle", &[14, 15, 16], [1.0, 9.0], false),
        ("offsetDim", &[4, FLAT_LINE], [1.0, 1.05], true),
        (
            "tangentDistance",
            &[STEEP_LINE, CIRCLE],
            [(19.1 + 0.5_f64.sqrt()) / 2.0, (1.5 + 0.5_f64.sqrt()) / 2.0],
            false,
        ),
        ("distance", &[FLAT_LINE], [1.96, 0.9], true),
        ("offsetSplineDim", &[OFFSET_SPLINE], [0.0, -5.0], false),
    ];
    for (kind, entities, at, has_line) in cases {
        let angle = matches!(kind, "angle" | "threePointAngle");
        let label = label(
            &dimension(kind, entities),
            &sheet(if angle { "30 deg" } else { "40 mm" }),
        );
        assert_eq!((label.constraint, label.parameter.as_str()), (90, "d0"));
        assert_eq!(label.line.is_some(), has_line, "{kind}");
        let miss = (label.at[0] - at[0]).hypot(label.at[1] - at[1]);
        assert!(miss < 1e-9, "{kind}: {:?}, expected {at:?}", label.at);
        let expected = if angle {
            ("30.00", "\u{00B0}")
        } else {
            ("40", "mm")
        };
        assert_eq!(
            (label.text.as_str(), label.unit.as_str()),
            expected,
            "{kind}"
        );
    }
}

#[test]
fn the_label_stays_where_the_user_put_it() {
    let mut request = dimension("distance", &[1, 4]);
    request.text_point = Some(vec![-3., 1.]);
    let label = label(&request, &sheet("40 mm"));
    assert_eq!(label.at, [-3., 1., 0.]);
    assert_eq!(label.line, Some([[-3., 0., 0.], [-3., 2., 0.]]));
    assert_eq!(label.witnesses, Some([[0.; 3], [0., 2., 0.]]));
}

#[test]
fn a_linear_diameter_has_the_diameter_sign() {
    for (kind, entities) in [
        ("offsetDim", [4, FLAT_LINE]),
        ("tangentDistance", [STEEP_LINE, CIRCLE]),
    ] {
        let mut request = dimension(kind, &entities);
        request.linear_diameter = true;
        assert_eq!(label(&request, &sheet("40 mm")).text, "\u{2300}40");
    }
}

fn shown(mode: DimensionDisplayType, source: &str) -> ParameterSheet {
    let mut sheet = sheet(source);
    let mut settings = sheet.settings().clone();
    settings.dimension_display_type = mode;
    sheet.set_settings(settings).expect("settings");
    sheet
}

#[test]
fn the_document_selects_what_the_text_says() {
    let mut driven = dimension("radius", &[CIRCLE]);
    driven.driven = true;
    for (mode, driving, measured) in [
        (DIMENSION_DISPLAY_VALUE, "41", "(10)"),
        (DIMENSION_DISPLAY_NAME, "d0", "(d0)"),
        (
            DIMENSION_DISPLAY_EXPRESSION,
            "d0 = 40 mm + 1 mm",
            "(d0 = 10)",
        ),
        (DIMENSION_DISPLAY_PRECISE_VALUE, "10", "(10)"),
    ] {
        let sheet = shown(mode, "40 mm + 1 mm");
        assert_eq!(text(&sheet), driving, "{mode:?}");
        let label = label(&driven, &sheet);
        assert_eq!(
            (label.text.as_str(), label.driven),
            (measured, true),
            "{mode:?}"
        );
    }
    assert_eq!(text(&shown(DIMENSION_DISPLAY_VALUE, "-1 mm")), "-1");
}

/// `2*6` had the sign too, and the user looked for the parameter that it follows.
#[test]
fn only_a_size_that_follows_a_parameter_has_the_sign() {
    let mut sheet = no_parameters();
    for (id, name, source) in [(92, "width", "40 mm"), (PARAMETER, "d0", "width + 1 mm")] {
        let added = sheet.insert_expression(id, name, MODEL_PARAM, source);
        added.expect("parameter");
    }
    assert_eq!(text(&sheet), "fx:41");
    assert_eq!(text(&shown(DIMENSION_DISPLAY_VALUE, "2 mm * 6")), "12");
}

#[test]
fn a_tolerance_is_part_of_the_text() {
    let cases = [
        (TOLERANCE_MAX, "40 MAX"),
        (TOLERANCE_MIN, "40 MIN"),
        (TOLERANCE_SYMMETRIC, "40 \u{00B1} 0.2"),
        (TOLERANCE_DEVIATION, "40 +0.2 / -0.1"),
        (TOLERANCE_LIMITS_STACKED, "40.2 / 39.9"),
        (TOLERANCE_LIMIT_LINEAR, "39.9 - 40.2"),
        (TOLERANCE_LIMITS_FITS_LINEAR, "40 H7/g6"),
        (TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE, "40 H7/g6 +0.2 / -0.1"),
        (TOLERANCE_LIMITS_FITS_SHOW_SIZE, "40 H7/g6 40.2 / 39.9"),
        (TOLERANCE_REFERENCE, "40"),
    ];
    for (kind, expected) in cases {
        let mut sheet = shown(DIMENSION_DISPLAY_TOLERANCE, "40 mm");
        let tolerance = Tolerance {
            type_: kind,
            upper: 0.02,
            lower: -0.01,
            hole_tolerance: "H7".into(),
            shaft_tolerance: "g6".into(),
        };
        sheet
            .set_tolerance(PARAMETER, tolerance)
            .expect("tolerance");
        assert_eq!(text(&sheet), expected);
    }
}

#[test]
fn a_basic_dimension_has_a_frame() {
    let mut sheet = sheet("40 mm");
    sheet
        .set_bandless(PARAMETER, TOLERANCE_BASIC)
        .expect("basic");
    let label = label(&dimension("radius", &[CIRCLE]), &sheet);
    assert_eq!((label.text.as_str(), label.basic_box), ("40", true));
}

#[test]
fn the_standard_tolerance_of_the_precision_shows_with_tolerances() {
    let mut sheet = shown(DIMENSION_DISPLAY_TOLERANCE, "40 mm");
    assert_eq!(text(&sheet), "40");
    let mut settings = sheet.settings().clone();
    settings.use_standard_tolerances = true;
    settings.linear_standard_tolerance = "0.123=0.05 mm".into();
    sheet.set_settings(settings.clone()).expect("settings");
    assert_eq!(text(&sheet), "40 \u{00B1} 0.05");
    settings.linear_dimension_precision = 1;
    sheet.set_settings(settings).expect("settings");
    assert_eq!(text(&sheet), "40");
}

#[test]
fn a_lost_parameter_is_told_and_hidden_dimensions_are_left_out() {
    let mut sketches = document(&dimension("radius", &[CIRCLE]));
    let lost = annotations(&sketches, &no_parameters());
    let [SketchAnnotation::Declined { sketch: 500, cause }] = lost.as_slice() else {
        panic!("{lost:?}: expected a cause")
    };
    assert!(
        cause.contains("dimension 90") && cause.contains("parameter 91"),
        "{cause}"
    );
    let hidden = SketchLineStyle {
        dimensions_hidden: true,
        ..Default::default()
    };
    sketches.set_line_style(SKETCH, hidden).expect("style");
    assert_eq!(annotations(&sketches, &sheet("40 mm")), []);
}

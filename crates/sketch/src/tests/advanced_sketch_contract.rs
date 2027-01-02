// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract tests for equation curves, geometry text along lines/arcs, and sketch images.

use crate::tests::legacy::document_sketch::{
    DocumentSketchId, SketchImage, SketchImageOrientation,
};
use crate::tests::legacy::sketch::{
    GeometryTextDirection, GeometryTextPosition, SketchEntityId, SketchEquationCoordinateSystem,
    SketchEquationCurve2D, SketchEquationCurveInput, SketchEquationRepresentation,
    SketchGeometryTextLayout, evaluate_sketch_equation_curve,
};
use crate::tests::martensite_compat::planar_curve::sketch::{
    SketchSamplingOptionsV1, sample_geometry_text,
};
use crate::{DocumentSketches, Sketch2D, SketchPlane};
use oblikovati_api::types::{
    SketchTextStyle, TEXT_ALIGN_CENTER, TEXT_ALIGN_LEFT, TEXT_ALIGN_RIGHT,
};
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::ParameterSheet;

#[test]
fn equation_curves_evaluate_all_modes_expressions_and_roundtrip() {
    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    sheet.insert_auto_model(1, "2").unwrap();
    let inputs = [
        SketchEquationCurveInput {
            representation: SketchEquationRepresentation::Parametric,
            coordinate_system: SketchEquationCoordinateSystem::Cartesian,
            expr_a: "cos(t) * 5 mm".into(),
            expr_b: Some("sin(t) * 5 mm".into()),
            min_expr: "0".into(),
            max_expr: "2 * PI".into(),
            offset: [1.0, 2.0],
            rotation_deg: 15.0,
        },
        SketchEquationCurveInput {
            representation: SketchEquationRepresentation::Parametric,
            coordinate_system: SketchEquationCoordinateSystem::Polar,
            expr_a: "(2 + cos(3 * t)) * 1 mm".into(),
            expr_b: Some("t".into()),
            min_expr: "0".into(),
            max_expr: "2 * PI".into(),
            offset: [0.0, 0.0],
            rotation_deg: 0.0,
        },
        SketchEquationCurveInput {
            representation: SketchEquationRepresentation::Explicit,
            coordinate_system: SketchEquationCoordinateSystem::Cartesian,
            expr_a: "sin(x / 1 mm) * 2 mm + abs(x) * 0.1 + sqrt(abs(x) / 1 mm + 1) * 1 mm".into(),
            expr_b: None,
            min_expr: "-5 mm".into(),
            max_expr: "5 mm".into(),
            offset: [0.0, 0.0],
            rotation_deg: 0.0,
        },
        SketchEquationCurveInput {
            representation: SketchEquationRepresentation::Explicit,
            coordinate_system: SketchEquationCoordinateSystem::Polar,
            expr_a: "(3 + sin(a)) * 1 mm".into(),
            expr_b: None,
            min_expr: "0 deg".into(),
            max_expr: "180 deg".into(),
            offset: [0.0, 0.0],
            rotation_deg: 0.0,
        },
    ];
    let mut sketch = Sketch2D::default();
    for (idx, input) in inputs.iter().enumerate() {
        let eval = evaluate_sketch_equation_curve(input, &sheet);
        assert!(eval.can_accept, "input {idx} should accept: {eval:?}");
        assert!(eval.samples.len() >= 2);
        let id = SketchEntityId(100 + idx as u64);
        let endpoints = if eval.closed {
            None
        } else {
            let s = SketchEntityId(200 + idx as u64 * 2);
            let e = SketchEntityId(201 + idx as u64 * 2);
            sketch.add_point(s, eval.samples[0]).unwrap();
            sketch.add_point(e, *eval.samples.last().unwrap()).unwrap();
            Some([s, e])
        };
        let curve = SketchEquationCurve2D {
            id,
            ordinal: sketch.next_equation_curve_ordinal(),
            representation: input.representation,
            coordinate_system: input.coordinate_system,
            expr_a: input.expr_a.clone(),
            expr_b: input.expr_b.clone(),
            min_expr: input.min_expr.clone(),
            max_expr: input.max_expr.clone(),
            offset: input.offset,
            rotation_deg: input.rotation_deg,
            endpoints,
            samples: eval.samples.clone(),
        };
        assert!(curve.browser_name().starts_with("Equation Curve"));
        assert_eq!(curve.is_closed(), eval.closed);
        assert_eq!(curve.to_input(), *input);
        sketch.add_equation_curve(curve).unwrap();
    }
    assert_eq!(sketch.equation_curves().len(), 4);
    assert!(sketch.equation_curve(SketchEntityId(100)).is_ok());
    let _ = sketch.equation_curve_extra_dof();
    let mut updated = sketch.equation_curve(SketchEntityId(100)).unwrap().clone();
    updated.offset = [3.0, 4.0];
    sketch.replace_equation_curve(updated).unwrap();
    let restored = Sketch2D::from_recipe(&sketch.recipe()).unwrap();
    assert_eq!(restored.equation_curves().len(), 4);

    // Invalid bounds / placeholder / constant expressions rejected.
    let bad = SketchEquationCurveInput {
        representation: SketchEquationRepresentation::Explicit,
        coordinate_system: SketchEquationCoordinateSystem::Cartesian,
        expr_a: "5 mm".into(),
        expr_b: None,
        min_expr: "5 mm".into(),
        max_expr: "1 mm".into(),
        offset: [0.0, 0.0],
        rotation_deg: 0.0,
    };
    let bad_eval = evaluate_sketch_equation_curve(&bad, &sheet);
    assert!(!bad_eval.can_accept);
}

#[test]
fn geometry_text_samples_along_lines_and_arcs() {
    let mut sketch = Sketch2D::default();
    let (p0, p1, c, a0, a1) = (
        SketchEntityId(1),
        SketchEntityId(2),
        SketchEntityId(3),
        SketchEntityId(4),
        SketchEntityId(5),
    );
    sketch.add_point(p0, [0.0, 0.0]).unwrap();
    sketch.add_point(p1, [20.0, 0.0]).unwrap();
    sketch.add_point(c, [0.0, 0.0]).unwrap();
    sketch.add_point(a0, [10.0, 0.0]).unwrap();
    sketch.add_point(a1, [0.0, 10.0]).unwrap();
    let line = SketchEntityId(10);
    let arc = SketchEntityId(11);
    sketch.add_line(line, [p0, p1]).unwrap();
    sketch.add_arc(arc, c, [a0, a1], true).unwrap();

    let index = sketch.read_index();
    let opts = SketchSamplingOptionsV1 {
        working_scale: 1.0,
        deflection: 0.05,
        maximum_curve_points: 4096,
    };
    for (path, dir, pos, fit, align) in [
        (
            line,
            GeometryTextDirection::Forward,
            GeometryTextPosition::First,
            false,
            TEXT_ALIGN_LEFT,
        ),
        (
            line,
            GeometryTextDirection::Reverse,
            GeometryTextPosition::Second,
            true,
            TEXT_ALIGN_CENTER,
        ),
        (
            line,
            GeometryTextDirection::Forward,
            GeometryTextPosition::First,
            false,
            TEXT_ALIGN_RIGHT,
        ),
        (
            arc,
            GeometryTextDirection::Forward,
            GeometryTextPosition::First,
            false,
            TEXT_ALIGN_LEFT,
        ),
        (
            arc,
            GeometryTextDirection::Reverse,
            GeometryTextPosition::Second,
            true,
            TEXT_ALIGN_CENTER,
        ),
    ] {
        let style = SketchTextStyle {
            content: "AB".into(),
            height: 2.0,
            font_size: 2.0,
            h_align: align,
            ..Default::default()
        };
        let layout = SketchGeometryTextLayout {
            path,
            direction: dir,
            position: pos,
            fit_to_path: fit,
            offset_cm: 0.2,
            stretch_percent: 100.0,
            start_angle_rad: 0.1,
            character_runs: Vec::new(),
        };
        let sampled = sample_geometry_text(&index, &style, &layout, opts).unwrap();
        assert!(!sampled.is_empty());
    }
    let empty_style = SketchTextStyle {
        content: "   ".into(),
        height: 2.0,
        font_size: 2.0,
        ..Default::default()
    };
    let layout = SketchGeometryTextLayout {
        path: line,
        direction: GeometryTextDirection::Forward,
        position: GeometryTextPosition::First,
        fit_to_path: false,
        offset_cm: 0.0,
        stretch_percent: 100.0,
        start_angle_rad: 0.0,
        character_runs: Vec::new(),
    };
    assert!(
        sample_geometry_text(&index, &empty_style, &layout, opts)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn sketch_images_and_orientations_validate_and_mutate_on_document_sketches() {
    let mut o = SketchImageOrientation::default();
    assert!(!o.swaps_axes());
    o = o.rotate_ccw();
    assert!(o.swaps_axes());
    assert_eq!(o.output_dimensions(10, 20), (20, 10));
    let _ = o.map_screen_to_source(1, 2, 10, 20);
    o = o.flip_horizontal().rotate_cw().flip_vertical();
    let _ = o.map_screen_to_source(1, 2, 10, 20);

    let mut docs = DocumentSketches::default();
    let sk_id = DocumentSketchId(1);
    docs.add(sk_id, "Images", SketchPlane::xy(), Sketch2D::default())
        .unwrap();
    let mut img = SketchImage::new(
        SketchEntityId(50),
        "ref/logo.png".into(),
        [1.0, 2.0],
        10.0,
        5.0,
        0.25,
        0.8,
    );
    img.ordinal = 1;
    img.orientation = o;
    assert_eq!(img.display_name(), "Image1");
    assert_eq!(img.display_size(), [10.0, 5.0]);
    assert_eq!(img.corners().len(), 4);
    assert_eq!(img.boundary_edges().len(), 4);
    img.validate().unwrap();

    docs.add_image(sk_id, img.clone()).unwrap();
    assert_eq!(docs.get(sk_id).unwrap().images().len(), 1);
    assert_eq!(docs.get(sk_id).unwrap().image_freedom(), 4);
    assert!(docs.get(sk_id).unwrap().image(SketchEntityId(50)).is_some());
    assert_eq!(docs.get(sk_id).unwrap().next_image_ordinal(), 2);
    docs.translate_image(sk_id, SketchEntityId(50), [2.0, -1.0])
        .unwrap();
    docs.scale_image(sk_id, SketchEntityId(50), [0.0, 0.0], 2.0)
        .unwrap();
    docs.update_image(sk_id, SketchEntityId(50), |img| {
        img.opacity = 0.5;
    })
    .unwrap();
    docs.remove_image(sk_id, SketchEntityId(50)).unwrap();
    assert!(docs.get(sk_id).unwrap().images().is_empty());
}

#[test]
fn the_edges_of_an_image_turn_about_its_anchor() {
    let (id, place) = (SketchEntityId(1), [1.0, 2.0]);
    let half_turn = std::f64::consts::PI;
    let image = SketchImage::new(id, "a.png".into(), place, 3.0, 1.0, half_turn, 1.0);
    let [(start, end), ..] = image.boundary_edges();
    assert_eq!(start, place);
    let wanted = [-2.0, 2.0];
    let is_near = end
        .iter()
        .zip(wanted)
        .all(|(at, to)| (at - to).abs() < 1e-12);
    assert!(is_near, "expected {wanted:?}, got {end:?}");
}

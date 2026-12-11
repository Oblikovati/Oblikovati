// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3D sketch dimensions: formatting, parsing, angle math, validation, and recipe round-trip.
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchArc, SpatialSketchDimension, SpatialSketchDimensionKind,
        SpatialSketchLine, SpatialSketchPoint, connected_lines_shared_vertex, format_rounded_mm,
        included_angle_deg, parse_spatial_dimension_angle_deg, parse_spatial_dimension_length_mm,
        rotate_connected_endpoint_to_angle,
    },
};

#[test]
fn format_and_display_labels_match_dimension_rules() {
    assert_eq!(format_rounded_mm(30.0), "30");
    assert_eq!(format_rounded_mm(10.0), "10");
    assert_eq!(format_rounded_mm(33.1662479), "33.166");
    assert_eq!(format_rounded_mm(5.5), "5.5");

    let driving_len = SpatialSketchDimension {
        id: SketchEntityId(10),
        name: "d0".into(),
        kind: SpatialSketchDimensionKind::Length {
            line: SketchEntityId(4),
        },
        value: 33.1662479,
        driven: false,
        text_position: [0.0, 0.0, 0.0],
    };
    assert_eq!(driving_len.display_label(), "33.166");
    assert_eq!(driving_len.generated_editor_text(), "33.166248 mm");

    let driven_len = SpatialSketchDimension {
        driven: true,
        value: 30.0,
        ..driving_len.clone()
    };
    assert_eq!(driven_len.display_label(), "(30)");

    let angle = SpatialSketchDimension {
        id: SketchEntityId(11),
        name: "d1".into(),
        kind: SpatialSketchDimensionKind::Angle {
            first_line: SketchEntityId(4),
            second_line: SketchEntityId(5),
        },
        value: 90.0,
        driven: false,
        text_position: [0.0, 0.0, 0.0],
    };
    assert_eq!(angle.display_label(), "90.00");
    assert_eq!(angle.editor_text(), "90 deg");
}

#[test]
fn parse_length_and_angle_expressions() {
    assert!((parse_spatial_dimension_length_mm("10 mm").unwrap() - 10.0).abs() < 1e-9);
    assert!((parse_spatial_dimension_length_mm("5").unwrap() - 5.0).abs() < 1e-9);
    assert!((parse_spatial_dimension_length_mm("2 cm").unwrap() - 20.0).abs() < 1e-9);
    assert!((parse_spatial_dimension_length_mm("24,5 mm").unwrap() - 24.5).abs() < 1e-9);
    assert!(parse_spatial_dimension_length_mm("0 mm").is_err());
    assert!(parse_spatial_dimension_length_mm("-5 mm").is_err());

    assert!((parse_spatial_dimension_angle_deg("90 deg").unwrap() - 90.0).abs() < 1e-9);
    assert!((parse_spatial_dimension_angle_deg("45°").unwrap() - 45.0).abs() < 1e-9);
    assert!((parse_spatial_dimension_angle_deg("90").unwrap() - 90.0).abs() < 1e-9);
    assert!(parse_spatial_dimension_angle_deg("0 deg").is_err());
    assert!(parse_spatial_dimension_angle_deg("180 deg").is_err());
}

#[test]
fn angle_solver_rotates_second_segment_preserving_length_and_vertex() {
    let v = [-2.0, 4.0, 8.0];
    let p1 = [-5.0, 4.0, 8.0];
    let p2 = [-1.0, 7.0, 9.0];
    let initial = included_angle_deg(v, p1, p2).unwrap();
    assert!(initial > 90.0 && initial < 120.0, "got {initial}");
    let orig_len2 =
        ((p2[0] - v[0]).powi(2) + (p2[1] - v[1]).powi(2) + (p2[2] - v[2]).powi(2)).sqrt();
    let new_p2 = rotate_connected_endpoint_to_angle(v, p1, p2, 90.0).unwrap();
    let new_angle = included_angle_deg(v, p1, new_p2).unwrap();
    let new_len2 =
        ((new_p2[0] - v[0]).powi(2) + (new_p2[1] - v[1]).powi(2) + (new_p2[2] - v[2]).powi(2))
            .sqrt();
    assert!((new_angle - 90.0).abs() < 1e-6, "got {new_angle}");
    assert!((new_len2 - orig_len2).abs() < 1e-6);
}

#[test]
fn dimensions_validate_and_round_trip_through_recipe() {
    let p1 = SpatialSketchPoint {
        id: SketchEntityId(1),
        position: [-5.0, 4.0, 8.0],
    };
    let p2 = SpatialSketchPoint {
        id: SketchEntityId(2),
        position: [-2.0, 4.0, 8.0],
    };
    let p3 = SpatialSketchPoint {
        id: SketchEntityId(3),
        position: [-1.0, 7.0, 9.0],
    };
    let l1 = SpatialSketchLine {
        id: SketchEntityId(4),
        endpoints: [p1.id, p2.id],
        construction: false,
    };
    let l2 = SpatialSketchLine {
        id: SketchEntityId(5),
        endpoints: [p2.id, p3.id],
        construction: false,
    };
    assert_eq!(
        connected_lines_shared_vertex(l1, l2),
        Some((p2.id, p1.id, p3.id))
    );
    let ac = SpatialSketchPoint {
        id: SketchEntityId(6),
        position: [4.0, 4.0, 8.0],
    };
    let as_pt = SpatialSketchPoint {
        id: SketchEntityId(7),
        position: [2.0, 4.0, 8.0],
    };
    let ae_pt = SpatialSketchPoint {
        id: SketchEntityId(8),
        position: [6.0, 4.0, 8.0],
    };
    let arc = SpatialSketchArc {
        id: SketchEntityId(9),
        center: ac.id,
        start: as_pt.id,
        end: ae_pt.id,
        normal: [0.0, 0.0, 1.0],
        radius: 2.0,
        sweep_radians: std::f64::consts::PI,
        construction: false,
    };
    let sketch = SpatialSketch::with_complete_geometry(
        DocumentSketchId(1),
        Some("DimensionChain".into()),
        vec![p1, p2, p3, ac, as_pt, ae_pt],
        vec![l1, l2],
        vec![arc],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        true,
    )
    .unwrap();
    assert_eq!(sketch.next_dimension_name(), "d0");
    let dims = vec![
        SpatialSketchDimension {
            id: SketchEntityId(10),
            name: "d0".into(),
            kind: SpatialSketchDimensionKind::Length { line: l1.id },
            value: 30.0,
            driven: false,
            text_position: [-3.5, 5.0, 8.0],
        },
        SpatialSketchDimension {
            id: SketchEntityId(11),
            name: "d1".into(),
            kind: SpatialSketchDimensionKind::Angle {
                first_line: l1.id,
                second_line: l2.id,
            },
            value: 90.0,
            driven: false,
            text_position: [-2.5, 5.5, 8.5],
        },
        SpatialSketchDimension {
            id: SketchEntityId(12),
            name: "d2".into(),
            kind: SpatialSketchDimensionKind::Radius { arc: arc.id },
            value: 20.0,
            driven: true,
            text_position: [4.0, 6.5, 8.0],
        },
    ];
    let updated = sketch
        .with_points_arcs_and_dimensions(vec![p1, p2, p3, ac, as_pt, ae_pt], vec![arc], dims)
        .unwrap();
    assert_eq!(updated.next_dimension_name(), "d3");
    let recipe = updated.recipe();
    let restored = SpatialSketch::from_recipe(&recipe).unwrap();
    assert!(updated.same_recipe(&restored));
    assert_eq!(restored.dimensions().len(), 3);
}

// SPDX-License-Identifier: GPL-2.0-only
//! Standalone coverage tests for `Sketch2D` part helpers and dimensional constraint validation.

use crate::tests::model_compat::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    feature::work_axis::WorkAxisReference,
    sketch::{
        DistanceMeasure, MeasuredDimensionOperands, PlanarConstraint, SeededDimensionOperands,
        Sketch2D, SketchDimensionalConstraintCreation, SketchEntityId, SketchPlane,
        TangentDistanceOptions,
    },
};

fn build_geometry_sketch() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let points = [
        (1, [0.0, 0.0]),
        (2, [10.0, 0.0]),
        (3, [10.0, 10.0]),
        (4, [0.0, 10.0]),
        (5, [5.0, 5.0]),
        (6, [7.0, 5.0]),
        (7, [5.0, 7.0]),
    ];
    for (id, pos) in points {
        sketch.add_point(SketchEntityId(id), pos).unwrap();
    }
    sketch
        .add_line(SketchEntityId(10), [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    sketch
        .add_line(SketchEntityId(11), [SketchEntityId(2), SketchEntityId(3)])
        .unwrap();
    sketch
        .add_circle(SketchEntityId(12), SketchEntityId(5), 2.0)
        .unwrap();
    sketch
        .add_arc(
            SketchEntityId(13),
            SketchEntityId(5),
            [SketchEntityId(6), SketchEntityId(7)],
            true,
        )
        .unwrap();
    sketch
}

#[test]
fn part_helpers_add_constraints_splines_and_rebind_distance_parameters() {
    let mut sketch = build_geometry_sketch();
    sketch
        .add_fix_constraint(100, SketchEntityId(1), [0.0, 0.0])
        .unwrap();
    sketch
        .add_horizontal_constraint(101, [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    sketch
        .add_vertical_constraint(102, [SketchEntityId(2), SketchEntityId(3)])
        .unwrap();
    sketch
        .add_axis_distance_constraint(103, [SketchEntityId(1), SketchEntityId(2)], 50, true)
        .unwrap();
    sketch
        .add_axis_distance_constraint(104, [SketchEntityId(2), SketchEntityId(3)], 51, false)
        .unwrap();
    sketch
        .add_coincident_constraint(105, [SketchEntityId(4), SketchEntityId(999)])
        .unwrap_err();
    sketch
        .add_coincident_constraint(106, [SketchEntityId(3), SketchEntityId(4)])
        .unwrap();
    sketch
        .add_radius_constraint(107, SketchEntityId(12), 52)
        .unwrap();
    sketch
        .add_control_spline(
            108,
            vec![
                SketchEntityId(1),
                SketchEntityId(2),
                SketchEntityId(3),
                SketchEntityId(4),
            ],
            false,
        )
        .unwrap();
    let rebound = sketch.with_rebound_distance_parameter(99).unwrap();
    assert!(
        rebound
            .recipe()
            .constraints
            .iter()
            .filter_map(|c| match c.relation {
                PlanarConstraint::Distance { parameter, .. } => Some(parameter),
                _ => None,
            })
            .all(|param| param == 99)
    );
}

#[test]
fn part_helpers_orient_sketch_planes_and_document_sketches() {
    let plane_x = SketchPlane::xy()
        .with_axis_orientation([0.0, 1.0, 0.0], false, false, Some([1.0, 2.0, 0.0]))
        .unwrap();
    assert!((plane_x.recipe().x_axis[1] - 1.0).abs() < 1e-9);
    let plane_y = SketchPlane::xy()
        .with_axis_orientation([1.0, 0.0, 0.0], true, true, None)
        .unwrap();
    assert!((plane_y.recipe().y_axis[0] + 1.0).abs() < 1e-9);

    let mut sketches = DocumentSketches::default();
    let id = DocumentSketchId(1);
    let mut geometry = Sketch2D::default();
    geometry.add_point(SketchEntityId(1), [0.0, 0.0]).unwrap();
    sketches
        .add(id, "Sketch1", SketchPlane::xy(), geometry)
        .unwrap();
    sketches
        .set_axis_orientation(id, WorkAxisReference::OriginX, false)
        .unwrap();
    sketches
        .set_axis_orientation(id, WorkAxisReference::OriginY, true)
        .unwrap();
    sketches
        .set_origin_point_projection(id, SketchEntityId(1))
        .unwrap();
}

#[test]
fn dimensional_authoring_validation_covers_measured_and_seeded_variants() {
    let sketch = build_geometry_sketch();
    let measured =
        SketchDimensionalConstraintCreation::Measured(MeasuredDimensionOperands::Distance {
            points: [SketchEntityId(1), SketchEntityId(2)],
            measure: DistanceMeasure::Aligned,
        });
    measured.validate(&sketch).unwrap();
    assert!(!measured.requires_current_seed());

    let seeded_ok = [
        SeededDimensionOperands::Angle([SketchEntityId(10), SketchEntityId(11)]),
        SeededDimensionOperands::ArcSweep(SketchEntityId(13)),
        SeededDimensionOperands::LineAngle(SketchEntityId(10)),
        SeededDimensionOperands::PointAngle([SketchEntityId(1), SketchEntityId(2)]),
        SeededDimensionOperands::ThreePointAngle([
            SketchEntityId(2),
            SketchEntityId(1),
            SketchEntityId(3),
        ]),
        SeededDimensionOperands::Offset {
            point_line: [SketchEntityId(3), SketchEntityId(10)],
            linear_diameter: false,
        },
        SeededDimensionOperands::TangentDistance {
            line_curve: [SketchEntityId(10), SketchEntityId(12)],
            options: TangentDistanceOptions::default(),
        },
    ];
    for operands in seeded_ok {
        let creation = SketchDimensionalConstraintCreation::Seeded(operands);
        assert!(creation.requires_current_seed());
        creation.validate(&sketch).unwrap();
    }
    let missing_offset =
        SketchDimensionalConstraintCreation::Seeded(SeededDimensionOperands::OffsetSpline {
            offset: SketchEntityId(999),
        });
    assert!(missing_offset.validate(&sketch).is_err());
}

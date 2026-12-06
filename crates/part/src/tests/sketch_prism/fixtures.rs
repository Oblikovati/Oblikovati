// SPDX-License-Identifier: GPL-2.0-only
//! Shared rectangular sketch-prism fixtures for migrated Part bounded-context tests.

use crate::eval_source::PartEvalSnapshot;
use crate::feature::{
    AuthoredFeature, FeatureId,
    sketch_prism::{SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection},
    work_geometry::DatumLength,
};
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::ParameterCollection;
use oblikovati_sketch::{
    DocumentSketchId, DocumentSketches, Sketch2D, SketchEntityId, SketchPlane,
};

pub const SKETCH: DocumentSketchId = DocumentSketchId(1);

pub fn selected_sketch_document() -> PartEvalSnapshot {
    let mut sketches = DocumentSketches::default();
    sketches
        .add(SKETCH, "Profile", SketchPlane::xy(), rectangle())
        .unwrap();
    let mut document = PartEvalSnapshot {
        sketches,
        parameters: parameters(),
        ..PartEvalSnapshot::default()
    };
    solve_selected_sketches(&mut document);
    document
}

fn rectangle() -> Sketch2D {
    let mut geometry = Sketch2D::default();
    add_ring(
        &mut geometry,
        1,
        101,
        [[0., 0.], [4., 0.], [4., 3.], [0., 3.]],
    );
    add_rectangle_constraints(&mut geometry);
    geometry
}

fn add_ring(geometry: &mut Sketch2D, first_point: u64, first_line: u64, positions: [[f64; 2]; 4]) {
    for (index, position) in positions.into_iter().enumerate() {
        geometry
            .add_point(SketchEntityId(first_point + index as u64), position)
            .unwrap();
    }
    for index in 0..4 {
        let endpoints = [first_point + index, first_point + (index + 1) % 4].map(SketchEntityId);
        geometry
            .add_line(SketchEntityId(first_line + index), endpoints)
            .unwrap();
    }
}

pub fn selected_sketch_line_ring(first_line: u64) -> Vec<SketchDirectedCurve> {
    (first_line..first_line + 4)
        .map(|id| SketchDirectedCurve {
            curve: SketchEntityId(id),
            reversed: false,
        })
        .collect()
}

pub fn selected_sketch_boundary() -> SketchPrismSelection {
    SketchPrismSelection {
        outer: selected_sketch_line_ring(101),
        holes: Vec::new(),
    }
}

pub fn solve_selected_sketches(document: &mut PartEvalSnapshot) {
    document.sketches = document
        .sketches
        .solve_pending(&document.parameters, Default::default(), || false)
        .candidate;
}

pub fn add_fixed_sketch_hole(document: &mut PartEvalSnapshot) {
    let mut geometry = document.sketches.get(SKETCH).unwrap().geometry().clone();
    let positions = [[1., 1.], [1., 2.], [3., 2.], [3., 1.]];
    add_ring(&mut geometry, 11, 111, positions);
    for (index, position) in positions.into_iter().enumerate() {
        geometry
            .add_fix_constraint(
                11 + index as u64,
                SketchEntityId(11 + index as u64),
                position,
            )
            .unwrap();
    }
    document
        .sketches
        .replace_geometry(SKETCH, geometry)
        .unwrap();
}

pub fn reverse_profile_source_line(document: &mut PartEvalSnapshot, line: u64) {
    let mut recipe = document.sketches.get(SKETCH).unwrap().geometry().recipe();
    recipe
        .lines
        .iter_mut()
        .find(|curve| curve.id == SketchEntityId(line))
        .unwrap()
        .endpoints
        .reverse();
    document
        .sketches
        .replace_geometry(SKETCH, Sketch2D::from_recipe(&recipe).unwrap())
        .unwrap();
}

fn parameters() -> ParameterCollection<u64> {
    let mut parameters = ParameterCollection::new(UnitsOfMeasure::default());
    parameters
        .insert_expression(1, "width", oblikovati_api::types::USER_PARAM, "4 cm")
        .unwrap();
    parameters
        .insert_expression(2, "height", oblikovati_api::types::USER_PARAM, "3 cm")
        .unwrap();
    parameters
}

fn add_rectangle_constraints(geometry: &mut Sketch2D) {
    let ids = [1, 2, 3, 4].map(SketchEntityId);
    geometry.add_fix_constraint(1, ids[0], [0.; 2]).unwrap();
    geometry
        .add_horizontal_constraint(2, [ids[0], ids[1]])
        .unwrap();
    geometry
        .add_vertical_constraint(3, [ids[1], ids[2]])
        .unwrap();
    geometry
        .add_vertical_constraint(4, [ids[0], ids[3]])
        .unwrap();
    geometry
        .add_horizontal_constraint(5, [ids[2], ids[3]])
        .unwrap();
    geometry
        .add_axis_distance_constraint(6, [ids[0], ids[1]], 1, true)
        .unwrap();
    geometry
        .add_axis_distance_constraint(7, [ids[1], ids[2]], 2, false)
        .unwrap();
}

pub fn selected_prism_document() -> PartEvalSnapshot {
    let mut document = selected_sketch_document();
    document
        .parameters
        .insert_expression(3, "depth", oblikovati_api::types::USER_PARAM, "2 cm")
        .unwrap();
    let feature = AuthoredFeature::sketch_prism(
        FeatureId(1),
        "Prism",
        selected_prism_definition(),
        &document,
    )
    .unwrap();
    document.work_geometry.append(feature).unwrap();
    document
}

pub fn selected_prism_definition() -> SketchPrismDefinition {
    SketchPrismDefinition::new(
        SKETCH,
        selected_sketch_boundary(),
        [
            DatumLength::Constant(0.),
            DatumLength::Constant(0.),
            DatumLength::Parameter(3),
        ],
    )
    .unwrap()
}

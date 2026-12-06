// SPDX-License-Identifier: GPL-2.0-only
use crate::document_snapshot;
use oblikovati_api::types::USER_PARAM;
use oblikovati_model::{
    feature::{
        AuthoredFeature, FeatureId, FeatureSequence,
        work_geometry::{DatumLength, WorkGeometryDefinition},
        work_plane::WorkPlaneReference,
    },
    parameter::ParameterCollection,
    sketch::SketchPlane,
    units::UnitsOfMeasure,
};

fn fixed_frame() -> SketchPlane {
    SketchPlane::new(
        [1.0, 2.0, 3.0],
        [1.0, 0.0, -0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .unwrap()
}
fn sequence() -> FeatureSequence<WorkGeometryDefinition> {
    let mut sequence = FeatureSequence::default();
    sequence
        .append(AuthoredFeature::datum(
            FeatureId(1),
            "Base",
            WorkGeometryDefinition::Fixed(fixed_frame()),
        ))
        .unwrap();
    let offset = WorkGeometryDefinition::Offset {
        base: WorkPlaneReference::Feature(FeatureId(1)),
        distance: DatumLength::Parameter(1),
    };
    sequence
        .append(AuthoredFeature::datum(FeatureId(2), "Offset", offset))
        .unwrap();
    sequence
}
fn parameters() -> ParameterCollection<u64> {
    let mut parameters = ParameterCollection::new(UnitsOfMeasure::default());
    parameters
        .insert_expression(1, "offset", USER_PARAM, "2 cm")
        .unwrap();
    parameters
}

mod history;

// SPDX-License-Identifier: GPL-2.0-only
use crate::document_snapshot;
use oblikovati_model::{
    feature::{
        AuthoredFeature, FeatureId, FeatureSequence,
        work_geometry::{DatumLength, WorkGeometryDefinition, WorkPlaneDisplaySettings},
    },
    sketch::SketchPlane,
};

fn corners() -> [[f64; 3]; 2] {
    [[1.0, -0.0, 0.0], [3.0, 4.0, 2.0]]
}
fn settings() -> WorkPlaneDisplaySettings {
    WorkPlaneDisplaySettings::default()
        .edited(Some(true), Some(true), Some(corners()))
        .unwrap()
}
fn program() -> FeatureSequence<WorkGeometryDefinition> {
    let mut program = FeatureSequence::default();
    program
        .append(AuthoredFeature::datum(
            FeatureId(1),
            "Plane",
            WorkGeometryDefinition::Fixed(SketchPlane::xy()),
        ))
        .unwrap();
    program
}

mod history;

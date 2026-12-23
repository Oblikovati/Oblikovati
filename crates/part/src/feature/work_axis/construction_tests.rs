// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::{
    AuthoredFeature, FeatureId, FeatureSequence, work_geometry::WorkGeometryDefinition,
    work_plane::WorkPlaneOrigin,
};
use oblikovati_parameters::ParameterCollection;

fn origin(plane: WorkPlaneOrigin) -> WorkPlaneReference {
    WorkPlaneReference::Origin(plane)
}

/// Program version 99 has the first linked axis; an older program cannot have it.
#[test]
fn a_linked_axis_stays_the_same_in_a_saved_program() {
    let axis = WorkAxisConstruction::NormalToPlane {
        plane: origin(WorkPlaneOrigin::YZ),
        point: WorkPlaneVertexReference::Origin,
    };
    assert!(!axis.requires_topology());
    let definition = WorkGeometryDefinition::WorkAxis(Box::new(axis));
    let mut sequence = FeatureSequence::default();
    let feature = AuthoredFeature::datum(FeatureId(1), "Axis", definition);
    sequence.append(feature).unwrap();
    let mut recipe = sequence.work_geometry_recipe().unwrap();
    assert_eq!(recipe.version, 99);
    let restored = FeatureSequence::from_work_geometry_recipe(&recipe).unwrap();
    assert!(sequence.same_work_geometry_recipe(&restored));
    let parameters = ParameterCollection::new(crate::units::UnitsOfMeasure::default());
    let datums = restored.evaluate_work_geometry(&parameters).unwrap();
    assert_eq!(
        datums.axis(FeatureId(1)).unwrap().direction(),
        [1.0, 0.0, 0.0]
    );
    recipe.version = 98;
    assert!(FeatureSequence::from_work_geometry_recipe(&recipe).is_err());
}

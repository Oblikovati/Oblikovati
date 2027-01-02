// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::{
    AuthoredFeature, FeatureId, FeatureSequence,
    work_geometry::WorkGeometryDefinition,
    work_plane::{WorkPlaneExtendedDefinition, extended::WorkPlaneExtendedRecipe},
};

#[test]
fn a_placed_plane_keeps_its_source_in_the_new_version() {
    let placed = PlacedPlane::new(PlaneSource::Slice, SketchPlane::xz());
    let plane = WorkPlaneExtendedDefinition::Placed(placed);
    assert!(!plane.requires_topology() && plane.reads().keys().is_empty());
    let plane = WorkGeometryDefinition::WorkPlaneExtended(Box::new(plane));
    let mut program = FeatureSequence::default();
    let feature = AuthoredFeature::datum(FeatureId(1), "Cut", plane);
    program.append(feature).unwrap();
    let mut recipe = program.work_plane_recipe().unwrap();
    assert_eq!(recipe.version, 103);
    let restored = FeatureSequence::from_work_plane_recipe(&recipe).unwrap();
    assert!(restored.same_work_plane_recipe(&program));
    assert_eq!(placed.plane().unwrap(), SketchPlane::xz());
    assert_eq!(placed.source(), PlaneSource::Slice);
    recipe.version = 102;
    assert!(FeatureSequence::from_work_plane_recipe(&recipe).is_err());
}

#[test]
fn a_saved_frame_without_two_directions_is_refused() {
    let mut placed = PlacedPlane::new(PlaneSource::View, SketchPlane::xy());
    placed.frame.y_axis = placed.frame.x_axis;
    let definition = WorkPlaneExtendedDefinition::Placed(placed);
    let recipe = WorkPlaneExtendedRecipe { definition };
    assert!(WorkPlaneExtendedDefinition::from_recipe(recipe).is_err());
}

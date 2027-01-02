// SPDX-License-Identifier: GPL-2.0-only
use crate::feature::{
    AuthoredFeature, FeatureId, FeatureSequence,
    work_geometry::{DatumLength, WorkGeometryDefinition},
};
use oblikovati_sketch::SketchPlane;

fn program() -> FeatureSequence<WorkGeometryDefinition> {
    let mut program = FeatureSequence::default();
    let point = WorkGeometryDefinition::Point([DatumLength::Constant(0.0); 3]);
    let plane = WorkGeometryDefinition::Fixed(SketchPlane::xy());
    for (id, definition) in (1..).zip([plane, point]) {
        let name = format!("Datum{id}");
        let feature = AuthoredFeature::datum(FeatureId(id), &name, definition);
        program.append(feature).unwrap();
    }
    program
}

#[test]
fn a_shown_name_needs_the_new_version_and_stays_in_the_recipe() {
    let mut program = program();
    assert!(program.work_plane_recipe().unwrap().version < 103);
    let hidden = program.clone();
    program.set_shows_name(FeatureId(2), true).unwrap();
    assert!(!program.same_work_plane_recipe(&hidden));
    let mut recipe = program.work_plane_recipe().unwrap();
    assert_eq!(recipe.version, 103);
    let restored = FeatureSequence::from_work_plane_recipe(&recipe).unwrap();
    assert!(restored.same_work_plane_recipe(&program));
    assert!(restored.get(FeatureId(2)).unwrap().shows_name());
    recipe.version = 102;
    assert!(FeatureSequence::from_work_plane_recipe(&recipe).is_err());
}

#[test]
fn an_unknown_feature_has_no_name_to_show() {
    let error = program().set_shows_name(FeatureId(9), true).unwrap_err();
    assert!(error.to_string().contains('9'), "{error}");
}

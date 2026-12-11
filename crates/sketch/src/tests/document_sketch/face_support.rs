// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::tests::model_compat::feature::{
    FeatureId, FeatureReadKey, work_plane::WorkPlaneFaceReference,
};
use crate::tests::model_compat::identity::SemanticReferenceName;

fn face_reference() -> WorkPlaneFaceReference {
    WorkPlaneFaceReference::new(
        SemanticReferenceName::new(
            "11111111-2222-3333-4444-555555555555".parse().unwrap(),
            9,
            1,
            "sketch-prism",
            "side",
            &[1, 101],
        )
        .unwrap()
        .encode()
        .unwrap(),
    )
    .unwrap()
}
struct NamedFaceResolver {
    reference: WorkPlaneFaceReference,
    height: f64,
}
impl crate::tests::model_compat::document_sketch::SketchPlaneResolver for NamedFaceResolver {
    fn resolve_plane(
        &self,
        id: FeatureId,
    ) -> Result<SketchPlane, crate::tests::model_compat::document_sketch::SketchPlaneLookupError>
    {
        Err(
            crate::tests::model_compat::document_sketch::SketchPlaneLookupError::Unavailable {
                feature: id,
                expected: "plane",
            },
        )
    }
    fn resolve_face(
        &self,
        reference: &WorkPlaneFaceReference,
    ) -> Result<SketchPlane, crate::tests::model_compat::document_sketch::SketchPlaneLookupError>
    {
        if reference != &self.reference {
            return Err(
                crate::tests::model_compat::document_sketch::SketchPlaneLookupError::BodyReference(
                    "unexpected face key".into(),
                ),
            );
        }
        SketchPlane::new(
            [0., 0., self.height],
            [1., 0., 0.],
            [0., 1., 0.],
            Default::default(),
        )
        .map_err(crate::tests::model_compat::document_sketch::SketchPlaneLookupError::Frame)
    }
}
#[test]
fn face_support_round_trips_the_name_and_resolves_current_frames() {
    let reference = face_reference();
    let mut sketches = DocumentSketches::default();
    sketches
        .add_on_face(
            DocumentSketchId(1),
            "Face sketch",
            reference.clone(),
            Sketch2D::default(),
        )
        .unwrap();
    let placed = sketches.get(DocumentSketchId(1)).unwrap();
    assert!(
        placed
            .read_footprint()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(9)))
    );
    assert!(placed.plane(None).is_err());
    let resolver = |height| NamedFaceResolver {
        reference: reference.clone(),
        height,
    };
    assert_eq!(
        placed.plane(Some(&resolver(2.))).unwrap().recipe().origin[2],
        2.
    );
    assert_eq!(
        placed.plane(Some(&resolver(3.))).unwrap().recipe().origin[2],
        3.
    );
    let recipe = sketches.recipe();
    assert_eq!(recipe.version, 12);
    let encoded = serde_json::to_string(&recipe).unwrap();
    let restored = DocumentSketches::from_recipe(&serde_json::from_str(&encoded).unwrap()).unwrap();
    assert!(restored.same_recipe(&sketches));
    let mut old = recipe.clone();
    old.version = 11;
    assert!(DocumentSketches::from_recipe(&old).is_err());
    let mut ambiguous = recipe;
    ambiguous.sketches[0].plane_feature = Some(FeatureId(4));
    assert!(DocumentSketches::from_recipe(&ambiguous).is_err());
}

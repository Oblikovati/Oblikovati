// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::{
        AuthoredFeature, FeatureSequence,
        part::{PartFeatureDefinition, PartFeatureProgramRecipe},
    },
    identity::{DocumentGuid, SemanticReferenceName},
};

fn sample_ref(doc: DocumentGuid, id: u64, kind: u32, tag: &str) -> Vec<u8> {
    SemanticReferenceName::new(doc, id, kind, "thicken-offset", tag, &[1])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn surface_trim_validates_tools_reads_and_program_v75_source_v65_round_trip() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let target_body = sample_ref(doc, 2, 4, "body");
    let tool_body = sample_ref(doc, 3, 4, "body");
    let tool_face = sample_ref(doc, 3, 1, "face");

    let recipe = SurfaceTrimRecipe {
        version: 1,
        tool: SurfaceTrimTool::OriginPlane(HoleOriginPlane::Xz),
        target_body: target_body.clone(),
        remove_side: SurfaceTrimSide::Negative,
    };
    let def = SurfaceTrimDefinition::from_recipe(recipe.clone()).unwrap();
    assert_eq!(def.body_source(), FeatureId(2));
    assert_eq!(def.remove_side(), SurfaceTrimSide::Negative);
    assert_eq!(def.remove_side().opposite(), SurfaceTrimSide::Positive);
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(2)))
    );

    let mut seq = FeatureSequence::default();
    seq.append(AuthoredFeature::new(
        FeatureId(2),
        "BasePlane",
        PartFeatureDefinition::Fixed(SketchPlane::xy()),
        FeatureReadFootprint::default(),
    ))
    .unwrap();
    seq.append(AuthoredFeature::new(
        FeatureId(5),
        "Trim1",
        PartFeatureDefinition::SurfaceTrim(Box::new(def.clone())),
        def.reads(),
    ))
    .unwrap();
    let program = seq.part_recipe().unwrap();
    assert_eq!(program.version, 75);
    assert_eq!(program.features[1].definition.version, 65);
    let json = serde_json::to_string(&program).unwrap();
    let decoded: PartFeatureProgramRecipe = serde_json::from_str(&json).unwrap();
    let restored = FeatureSequence::from_part_recipe(&decoded).unwrap();
    assert!(seq.same_work_plane_recipe(&restored));

    let face_tool = SurfaceTrimRecipe {
        version: 1,
        tool: SurfaceTrimTool::SurfaceFace {
            body: tool_body,
            face: tool_face,
        },
        target_body: target_body.clone(),
        remove_side: SurfaceTrimSide::Positive,
    };
    let face_def = SurfaceTrimDefinition::from_recipe(face_tool).unwrap();
    assert_eq!(face_def.tool_body_source(), Some(FeatureId(3)));
    assert!(
        face_def
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(3)))
    );

    // Reject unsupported version and zero work plane id.
    assert!(
        SurfaceTrimDefinition::from_recipe(SurfaceTrimRecipe {
            version: 2,
            ..recipe
        })
        .is_err()
    );
    assert!(
        SurfaceTrimDefinition::from_recipe(SurfaceTrimRecipe {
            version: 1,
            tool: SurfaceTrimTool::WorkPlane(FeatureId(0)),
            target_body,
            remove_side: SurfaceTrimSide::Positive,
        })
        .is_err()
    );
}

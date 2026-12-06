// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn sample_ref(doc: DocumentGuid, id: u64, kind: u32, tag: &str) -> Vec<u8> {
    SemanticReferenceName::new(doc, id, kind, "prism", tag, &[1])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn split_definition_validates_modes_targets_and_reads() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let body = sample_ref(doc, 1, 4, "body");
    let face = sample_ref(doc, 1, 1, "top");

    let all_faces = SplitRecipe {
        version: 1,
        mode: SplitMode::Faces,
        tool: SplitTool::SketchCurve {
            sketch: DocumentSketchId(2),
            entity: SketchEntityId(3),
        },
        target: SplitTarget::AllFaces { body: body.clone() },
        keep_side: SplitKeepSide::Both,
    };
    let def = SplitDefinition::from_recipe(all_faces).unwrap();
    assert_eq!(def.body_source(), FeatureId(1));
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(1)))
    );

    let one_face = SplitRecipe {
        version: 1,
        mode: SplitMode::Faces,
        tool: SplitTool::SketchCurve {
            sketch: DocumentSketchId(2),
            entity: SketchEntityId(3),
        },
        target: SplitTarget::Faces {
            body: body.clone(),
            faces: vec![face],
        },
        keep_side: SplitKeepSide::Both,
    };
    assert!(SplitDefinition::from_recipe(one_face).is_ok());

    let solid = SplitRecipe {
        version: 1,
        mode: SplitMode::Solid,
        tool: SplitTool::WorkPlane(FeatureId(4)),
        target: SplitTarget::Solid { body: body.clone() },
        keep_side: SplitKeepSide::SideA,
    };
    let solid_def = SplitDefinition::from_recipe(solid).unwrap();
    assert!(
        solid_def
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(4)))
    );

    // Reject empty faces list
    let empty = SplitRecipe {
        version: 1,
        mode: SplitMode::Faces,
        tool: SplitTool::OriginPlane(HoleOriginPlane::Xy),
        target: SplitTarget::Faces {
            body: body.clone(),
            faces: vec![],
        },
        keep_side: SplitKeepSide::Both,
    };
    assert!(SplitDefinition::from_recipe(empty).is_err());

    // Reject mode/target mismatch
    let mismatch = SplitRecipe {
        version: 1,
        mode: SplitMode::Solid,
        tool: SplitTool::OriginPlane(HoleOriginPlane::Xy),
        target: SplitTarget::AllFaces { body },
        keep_side: SplitKeepSide::Both,
    };
    assert!(SplitDefinition::from_recipe(mismatch).is_err());
}

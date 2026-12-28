// SPDX-License-Identifier: GPL-2.0-only

use super::*;

#[test]
fn constraint_set_emits_three_flush_requests_for_ucs_planes() {
    let mut draft = GuiConstraintDraft {
        kind: GuiConstraintKind::ConstraintSet,
        suppressed: true,
        ..GuiConstraintDraft::default()
    };
    draft.sides[0].push(GuiRelationshipSide {
        component: 0,
        entity: "ucs/1".into(),
        ..GuiRelationshipSide::default()
    });
    draft.sides[1].push(GuiRelationshipSide {
        component: 2,
        entity: "ucs/4".into(),
        ..GuiRelationshipSide::default()
    });
    let built = requests(&draft, &DraftValues::default()).expect("3 flush requests");
    assert_eq!(built.len(), 3);
    for (req, plane) in built.iter().zip(["xy", "yz", "xz"]) {
        assert_eq!(req.method, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH);
        assert!(req.suppressed);
        assert!(req.arguments.contains(&format!("ucs/1/{plane}")));
        assert!(req.arguments.contains(&format!("ucs/4/{plane}")));
    }
}

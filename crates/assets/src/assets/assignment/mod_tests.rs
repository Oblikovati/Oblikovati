// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn a_body_reads_its_own_appearance_or_else_the_parts() {
    let body = AssignmentReference::new("ab", vec![]).unwrap();
    let mut assignments = AssetAssignments::default();
    assert_eq!(assignments.effective_appearance_id(&body), None);
    assignments.set_part_appearance("part").unwrap();
    assert_eq!(assignments.effective_appearance_id(&body), Some("part"));
    assert_eq!(assignments.body_appearance_id(&body), None);
    assignments.set_body_appearance(&body, "own").unwrap();
    assert_eq!(assignments.effective_appearance_id(&body), Some("own"));
    assignments.set_body_appearance(&body, "").unwrap();
    assert_eq!(assignments.body_appearance_id(&body), None);
}

// SPDX-License-Identifier: GPL-2.0-only
//! Files with forms from before #4405.
use crate::{
    codec::PartCodec,
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::FeatureId,
    kernel::body_queries::{decode_hex_key, hex_key},
};

const PLANE: &str = include_str!(
    "../../../../../../test-utilities/fixtures/old-freeform/edited-plane-delete-face.opd"
);
const CYLINDER: &str = include_str!(
    "../../../../../../test-utilities/fixtures/old-freeform/edited-cylinder-delete-face.opd"
);
const DIVIDED: &str = include_str!(
    "../../../../../../test-utilities/fixtures/old-freeform/creased-cylinder-divided-face.opd"
);

fn open(file: &[u8]) -> PartDocument {
    PartCodec::load_opd(file).unwrap()
}

fn evaluate(part: &mut PartDocument) -> EvaluatedPart {
    PartEvaluationService::new().evaluate(part).unwrap()
}

/// The keys of the faces of the only body.
fn face_keys(part: &EvaluatedPart) -> Vec<String> {
    let bodies: Vec<_> = part.evaluation().ordered_body_slots().collect();
    assert_eq!(bodies.len(), 1);
    let keys = bodies[0].1;
    let keys = keys.face_reference_keys(part.scope(), part.document_guid());
    keys.unwrap().iter().map(|key| hex_key(key)).collect()
}

/// Before the forms had their own name, the number 1 was a larger face at another place, and the
/// feature removed it without a message.
#[test]
fn delete_face_on_an_old_form_fails_and_removes_no_other_face() {
    for (file, faces) in [(PLANE, 4), (CYLINDER, 12)] {
        let mut part = open(file.as_bytes());
        let evaluated = evaluate(&mut part);
        assert_eq!(evaluated.feature_health_summary(FeatureId(2)), "");
        let cause = evaluated.feature_health_summary(FeatureId(3));
        assert!(cause.contains("Form1 has a new shape"), "{cause}");
        let keys = face_keys(&evaluated);
        assert_eq!(keys.len(), faces);
        let old_name = b"base-surface";
        for key in keys {
            let key = decode_hex_key(&key).unwrap();
            assert!(!key.windows(old_name.len()).any(|name| name == old_name));
        }
    }
}

#[test]
fn an_old_form_keeps_the_name_of_its_body() {
    let mut part = open(PLANE.as_bytes());
    let evaluated = evaluate(&mut part);
    let bodies: Vec<_> = evaluated.evaluation().ordered_body_slots().collect();
    let key = bodies[0].1;
    let key = key.body_reference_key(evaluated.scope(), evaluated.document_guid());
    assert_eq!(part.body_name(&hex_key(key.unwrap())), Some("Old sheet"));
}

/// Face 0 of the old cage went from end to end. It is only the lower half in the present cage.
#[test]
fn a_tool_on_a_cage_with_other_numbers_fails_and_leaves_the_form() {
    let mut part = open(DIVIDED.as_bytes());
    let evaluated = evaluate(&mut part);
    let cause = evaluated.feature_health_summary(FeatureId(3));
    assert!(cause.contains("has a new shape"), "{cause}");
    assert_eq!(face_keys(&evaluated).len(), 12 * 4);
    let cage = part.freeform_cage(2).unwrap();
    let creases: Vec<_> = cage.edge_creases.keys().copied().collect();
    assert_eq!(creases, [[0, 1], [0, 12], [6, 12]]);
}

#[test]
fn a_saved_file_has_only_present_forms() {
    for file in [PLANE, CYLINDER, DIVIDED] {
        let part = open(file.as_bytes());
        assert_eq!(part.opened_file_notes().len(), 1);
        let saved = PartCodec::save_opd(&part).unwrap();
        let again = open(&saved);
        assert!(again.opened_file_notes().is_empty());
        assert_eq!(PartCodec::save_opd(&again).unwrap(), saved);
    }
}

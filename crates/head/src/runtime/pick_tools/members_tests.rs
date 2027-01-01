// SPDX-License-Identifier: GPL-2.0-only
//! Which bodies a hit on a member of a group takes (#4405).
use super::*;

fn body(index: i64, key: &str) -> BodyInfo {
    BodyInfo {
        index,
        key: key.into(),
        face_keys: Some(vec![format!("{key}f")]),
        ..Default::default()
    }
}

#[test]
fn a_face_of_a_member_takes_each_body_of_its_group_one_time() {
    let bodies = [body(0, "0a"), body(1, "0b"), body(2, "0c")];
    let groups = BodyGroups::from([("G".into(), vec!["0c".into(), "0a".into()])]);
    let taken = |hit: &[&str]| {
        let hit = hit.iter().map(|item| (*item).to_owned());
        with_members(&groups, &bodies, hit.collect())
    };
    assert_eq!(taken(&["face:0af"]), ["body/2", "body/0"]);
    assert_eq!(taken(&["body/0", "body/2"]), ["body/2", "body/0"]);
    assert_eq!(taken(&["face:0bf"]), ["face:0bf"], "no group");
    assert_eq!(taken(&["light:1"]), ["light:1"], "no body");
}

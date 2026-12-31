// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn states(change: Change) -> [Option<bool>; 4] {
    let cases = [(true, true), (true, false), (false, true), (false, false)];
    cases.map(|(visible, picked)| change.new_state(visible, picked))
}

#[test]
fn each_command_changes_only_its_bodies() {
    assert_eq!(states(Change::HidePicked), [Some(false), None, None, None]);
    assert_eq!(states(Change::HideOthers), [None, Some(false), None, None]);
    let swapped = [Some(false), Some(false), Some(true), Some(true)];
    assert_eq!(states(Change::Swap), swapped);
    assert_eq!(states(Change::ShowPicked), [None, None, Some(true), None]);
    let shown = [None, None, Some(true), Some(true)];
    assert_eq!(states(Change::ShowAll), shown);
}

#[test]
fn a_face_an_edge_and_a_browser_row_pick_their_body() {
    let body = BodyInfo {
        index: 3,
        key: "0c".into(),
        feature_id: 7,
        face_keys: Some(vec!["0a".into()]),
        edge_keys: Some(vec!["0b".into()]),
        ..Default::default()
    };
    for item in ["face:0a", "edge:0b", "body/3", "feature:7", "0c"] {
        assert!(is_picked(&body, &[item.to_owned()]), "{item}");
    }
    for item in ["face:0b", "edge:0a", "body/7", "feature:3", "sketch:7"] {
        assert!(!is_picked(&body, &[item.to_owned()]), "{item}");
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Names, members and the exclusive state of the selection sets.
use super::*;

fn set(name: &str, exclusive: bool, members: &[&str]) -> SelectionSet {
    SelectionSet {
        name: name.into(),
        exclusive,
        members: members.iter().map(|&key| key.into()).collect(),
    }
}

fn sets(list: &[SelectionSet]) -> SelectionSets {
    let mut sets = SelectionSets::default();
    for set in list {
        sets.add(set.clone()).unwrap();
    }
    sets
}

#[test]
fn an_exclusive_set_takes_its_bodies_from_the_other_exclusive_sets() {
    let mut sets = sets(&[
        set("hood", true, &["a", "b"]),
        set("all", false, &["a", "b"]),
    ]);
    sets.add(set("roof", true, &["b"])).unwrap();
    let members = |name: &str| sets.get(name).unwrap().members.clone();
    assert_eq!([members("hood"), members("roof")], [["a"], ["b"]]);
    assert_eq!(members("all"), ["a", "b"]);
}

#[test]
fn a_name_is_used_one_time() {
    let mut sets = sets(&[set("set#1", false, &["a"])]);
    assert!(
        sets.add(set("set#1", false, &[]))
            .unwrap_err()
            .contains("already exists")
    );
    assert_eq!(sets.free_name(), "set#2");
    sets.delete("set#1");
    assert_eq!(sets.text(), Ok(None));
}

#[test]
fn a_copy_has_the_same_bodies_and_is_not_exclusive() {
    let mut sets = sets(&[set("hood", true, &["a", "b"])]);
    assert_eq!(sets.duplicate("hood").as_deref(), Some("hood#2"));
    assert_eq!(sets.get("hood#2"), Some(&set("hood#2", false, &["a", "b"])));
    assert_eq!(sets.get("hood").unwrap().members.len(), 2);
    let text = sets.text().unwrap().unwrap();
    assert_eq!(SelectionSets::parse(&text), Ok(sets));
    assert!(
        SelectionSets::parse("{}")
            .unwrap_err()
            .contains("expected a list")
    );
}

#[test]
fn the_sets_of_a_body_come_in_their_order() {
    let mut sets = sets(&[set("A", false, &["a"]), set("B", false, &["a", "b"])]);
    let keys = ["a".to_owned()];
    let names = |sets: &SelectionSets| -> Vec<String> {
        sets.with_any(&keys).map(|set| set.name.clone()).collect()
    };
    assert_eq!(names(&sets), ["A", "B"]);
    sets.assign("B", vec!["b".into()]);
    assert_eq!(names(&sets), ["A"]);
}

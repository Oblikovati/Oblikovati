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
            .to_string()
            .contains("already exists")
    );
    assert_eq!(sets.free_name(), "set#2");
    sets.delete("set#1").unwrap();
    assert!(sets.is_empty());
    assert_eq!(sets.add(SelectionSet::default()).unwrap(), "set#1");
}

#[test]
fn a_copy_has_the_same_bodies_and_is_not_exclusive() {
    let mut sets = sets(&[set("hood", true, &["a", "b"])]);
    assert_eq!(sets.duplicate("hood").unwrap(), "hood#2");
    assert_eq!(sets.get("hood#2"), Some(&set("hood#2", false, &["a", "b"])));
    assert_eq!(sets.get("hood").unwrap().members.len(), 2);
}

#[test]
fn a_set_gets_new_bodies() {
    let mut sets = sets(&[set("A", true, &["a"]), set("B", true, &["b"])]);
    sets.assign("B", vec!["a".into()]).unwrap();
    assert!(sets.get("A").unwrap().members.is_empty());
    assert_eq!(sets.get("B"), Some(&set("B", true, &["a"])));
}

#[test]
fn an_unknown_name_is_refused() {
    let mut sets = sets(&[set("hood", false, &["a"])]);
    let causes = [
        sets.set_exclusive("roof", true).unwrap_err(),
        sets.assign("roof", Vec::new()).unwrap_err(),
        sets.duplicate("roof").unwrap_err(),
        sets.delete("roof").unwrap_err(),
    ];
    for cause in causes.map(|cause| cause.to_string()) {
        assert!(
            cause.contains("\"roof\"") && cause.contains("1 sets"),
            "{cause}"
        );
    }
}

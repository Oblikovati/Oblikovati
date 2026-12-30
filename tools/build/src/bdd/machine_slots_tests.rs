// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the variables for the machine limit.

use super::{default_slots, slot_variables};
use crate::tree::tests::FixtureTree;

#[test]
fn half_of_the_cores_run_scenarios() {
    assert_eq!([1, 2, 32].map(default_slots), [1, 1, 16]);
}

#[test]
fn the_limit_is_in_the_git_folder_and_the_caller_can_change_it() {
    let tree = FixtureTree::new();
    assert!(slot_variables(tree.root(), &|_| None).is_empty());
    let made = std::process::Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(tree.root())
        .status();
    assert!(made.unwrap().success());
    let variables = slot_variables(tree.root(), &|_| Some("5".into()));
    assert!(
        variables[0].1.ends_with("oblikovati-bdd-slots"),
        "{variables:?}"
    );
    assert_eq!(variables[1], ("OBK_BDD_SLOTS".to_owned(), "5".to_owned()));
}

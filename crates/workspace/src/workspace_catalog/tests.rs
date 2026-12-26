// SPDX-License-Identifier: GPL-2.0-only
//! A refused command does not stop the application, and it does not disappear without a message.

use super::*;

#[test]
fn all_commands_and_keys_of_the_application_are_accepted() {
    let runtime = build_command_runtime();
    assert_eq!(runtime.problems, Vec::<String>::new());
    assert!(!runtime.keymap.catalog().is_empty());
}

#[test]
fn a_refused_command_is_named_and_the_next_one_is_there() {
    let mut registry = SliceRegistry::default();
    registry.register(&ManageParametersSlice);
    registry.register(&ManageParametersSlice);
    registry.register(&CheckForUpdatesSlice);
    let id = |slice: &dyn CommandSlice| slice.command_descriptor().into_option().unwrap().id;
    let (twice, next) = (id(&ManageParametersSlice), id(&CheckForUpdatesSlice));
    assert!(!registry.problems.is_empty());
    let named = registry.problems.iter().any(|one| one.contains(&*twice));
    assert!(named, "{twice:?}: {:?}", registry.problems);
    assert!(registry.catalog.get(&next).is_some());
}

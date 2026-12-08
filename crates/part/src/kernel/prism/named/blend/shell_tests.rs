// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn ambiguous_opening_names_are_refused_before_construction() {
    let key = vec![1, 2, 3];
    let sources = vec![
        (key.clone(), Shape::default()),
        (key.clone(), Shape::default()),
    ];
    let error = unique_source_face(&sources, &key).err().unwrap();
    assert!(error.contains("matches 2"), "{error}");
}

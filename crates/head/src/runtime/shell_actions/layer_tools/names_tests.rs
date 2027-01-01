// SPDX-License-Identifier: GPL-2.0-only
//! The names and the numbers of the layers.

use super::*;

fn layers(names: &[&str]) -> Vec<BodyCollectionInfo> {
    let layer = |name: &&str| BodyCollectionInfo {
        id: format!("id-{name}"),
        name: (*name).into(),
        ..Default::default()
    };
    names.iter().map(layer).collect()
}

#[test]
fn a_copy_has_the_next_free_number() {
    assert_eq!(copy_name("body", |_| false), "body#2");
    assert_eq!(copy_name("body#2", |name| name == "body#2"), "body#3");
    assert_eq!(original("#2"), ("#2", 1));
    assert_eq!(original("a#b"), ("a#b", 1));
}

#[test]
fn duplicates_start_with_the_original() {
    let layers = layers(&["body#3", "trim", "body", "body#2", "lone#2"]);
    let sets = duplicates(&layers);
    let names: Vec<&str> = sets["body"].iter().map(|it| it.name.as_str()).collect();
    assert_eq!((sets.len(), names), (1, vec!["body", "body#2", "body#3"]));
}

#[test]
fn a_range_takes_numbered_layers_in_each_sequence() {
    let layers = layers(&["L2", "L3", "Layer04", "Deck", "L10"]);
    let wanted = ["id-L3", "id-Layer04"];
    assert_eq!(in_range(&layers, [3, 9]), wanted);
    assert_eq!(in_range(&layers, [9, 3]), wanted);
}

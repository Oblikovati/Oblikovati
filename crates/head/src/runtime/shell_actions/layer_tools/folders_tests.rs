// SPDX-License-Identifier: GPL-2.0-only
//! The order and the content of the folders.

use super::*;

fn layers(ids: &[&str]) -> Vec<BodyCollectionInfo> {
    let layer = |id: &&str| BodyCollectionInfo {
        id: (*id).into(),
        name: id.to_uppercase(),
        ..Default::default()
    };
    ids.iter().map(layer).collect()
}

fn ids(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| (*id).into()).collect()
}

fn outline(folders: &LayerFolders, layers: &[BodyCollectionInfo]) -> Vec<(usize, String)> {
    let rows = folders.rows(layers).into_iter();
    rows.map(|row| match row {
        LayerRow::Layer(depth, layer) => (depth, layer.id.clone()),
        LayerRow::Folder(depth, folder) => (depth, folder.id.clone()),
    })
    .collect()
}

fn row(depth: usize, id: &str) -> (usize, String) {
    (depth, id.into())
}

#[test]
fn a_folder_keeps_the_order_of_its_layers() {
    let mut folders = LayerFolders::default();
    folders.create("Body", &ids(&["c2", "c1"]));
    let read = outline(&folders, &layers(&["c1", "c2", "c3"]));
    assert_eq!(
        read,
        [row(0, "f1"), row(1, "c2"), row(1, "c1"), row(0, "c3")]
    );
    let stored = folders.text().unwrap().unwrap();
    assert_eq!(LayerFolders::parse(&stored).unwrap(), folders);
    assert!(
        LayerFolders::parse("{}")
            .unwrap_err()
            .contains("expected a list")
    );
}

#[test]
fn a_folder_goes_into_the_folder_of_its_first_member() {
    let mut folders = LayerFolders::default();
    folders.create("Outer", &ids(&["c1"]));
    folders.create("Inner", &ids(&["c1"]));
    let read = outline(&folders, &layers(&["c1"]));
    assert_eq!(read, [row(0, "f1"), row(1, "f2"), row(2, "c1")]);
    folders.put_in("f2", &ids(&["f1"]));
    assert_eq!(
        outline(&folders, &layers(&["c1"])),
        read,
        "a folder in itself"
    );
    folders.dissolve("f2");
    assert_eq!(
        outline(&folders, &layers(&["c1"])),
        [row(0, "f1"), row(1, "c1")]
    );
}

#[test]
fn a_folder_without_a_live_layer_is_unused() {
    let mut folders = LayerFolders::default();
    folders.create("Empty", &[]);
    folders.create("Inner", &ids(&["c1"]));
    folders.create("Outer", &ids(&["f2"]));
    assert_eq!(folders.unused(&ids(&["c1"])), ["f1"]);
    assert_eq!(folders.unused(&[]), ["f1", "f2", "f3"]);
}

#[test]
fn a_folder_in_itself_ends() {
    let text =
        r#"[{"id":"f1","name":"A","members":["f2"]},{"id":"f2","name":"B","members":["f1"]}]"#;
    let folders = LayerFolders::parse(text).unwrap();
    assert_eq!(folders.below("f1"), ["f1", "f2"]);
    assert!(outline(&folders, &[]).is_empty());
}

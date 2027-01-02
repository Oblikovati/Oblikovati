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
    rows.map(|(depth, id)| row(depth, id)).collect()
}

fn row(depth: usize, id: &str) -> (usize, String) {
    (depth, id.into())
}

#[test]
fn a_folder_keeps_the_order_of_its_layers() {
    let mut folders = LayerFolders::default();
    folders.create("Body", &ids(&["c2", "c1"])).unwrap();
    let read = outline(&folders, &layers(&["c1", "c2", "c3"]));
    assert_eq!(
        read,
        [row(0, "f1"), row(1, "c2"), row(1, "c1"), row(0, "c3")]
    );
}

#[test]
fn a_folder_goes_into_the_folder_of_its_first_member() {
    let mut folders = LayerFolders::default();
    folders.create("Outer", &ids(&["c1"])).unwrap();
    folders.create("Inner", &ids(&["c1"])).unwrap();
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
    folders.create("Empty", &[]).unwrap();
    folders.create("Inner", &ids(&["c1"])).unwrap();
    folders.create("Outer", &ids(&["f2"])).unwrap();
    assert_eq!(folders.unused(&ids(&["c1"])), ["f1"]);
    assert_eq!(folders.unused(&[]), ["f1", "f2", "f3"]);
}

#[test]
fn a_folder_in_itself_ends() {
    let text =
        r#"[{"id":"f1","name":"A","members":["f2"]},{"id":"f2","name":"B","members":["f1"]}]"#;
    let folders: LayerFolders = serde_json::from_str(text).unwrap();
    assert_eq!(folders.below("f1"), ["f1", "f2"]);
    assert!(outline(&folders, &[]).is_empty());
}

#[test]
fn a_name_is_new_and_a_color_can_go_away() {
    let mut folders = LayerFolders::default();
    let [body, roof] = ["Body", " Roof "].map(|name| folders.create(name, &[]).unwrap());
    assert!(folders.has_name("Roof"));
    let refused = folders.rename(&roof, "Body").unwrap_err().to_string();
    assert!(
        refused.contains("\"Body\"") && refused.contains("a new name"),
        "{refused}"
    );
    assert!(folders.create("  ", &[]).is_err());
    folders.rename(&body, "Body").unwrap();
    folders.rename(&body, "Hood").unwrap();
    folders.set_color(&body, Some([1, 2, 3])).unwrap();
    assert_eq!(folders.get(&body).unwrap().color, Some([1, 2, 3]));
    folders.set_color(&body, None).unwrap();
    let names: Vec<_> = folders
        .iter()
        .map(|it| (it.name.as_str(), it.color))
        .collect();
    assert_eq!(names, [("Hood", None), ("Roof", None)]);
    let unknown = folders.set_color("f9", None).unwrap_err().to_string();
    assert!(
        unknown.contains("\"f9\"") && unknown.contains("2 folders"),
        "{unknown}"
    );
}

#[test]
fn a_part_tells_its_rows_and_the_folders_that_become_empty() {
    let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    let mut doc = PartDocument::new(id, "Part1");
    doc.mutate_collections(|items| items.extend(layers(&["c1", "c2"])));
    let before = doc.generation();
    doc.change_layer_tree(|_| ());
    assert_eq!(doc.generation(), before, "no change");
    let made = doc.change_layer_tree(|folders| folders.create("Roof", &ids(&["c1", "c9"])));
    assert!(doc.generation() > before);
    assert_eq!(doc.layer_rows(), [row(0, "f1"), row(1, "c1"), row(0, "c2")]);
    assert_eq!(doc.layer_row_content(&made.unwrap()), ["f1", "c1", "c9"]);
    assert!(doc.unused_layer_folders(&ids(&["c2"])).is_empty());
    assert_eq!(doc.unused_layer_folders(&ids(&["c1"])), ["f1"]);
    assert_eq!(doc.layer_folders()[0].name, "Roof");
}

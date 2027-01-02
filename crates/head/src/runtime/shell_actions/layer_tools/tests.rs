// SPDX-License-Identifier: GPL-2.0-only
//! The layer commands on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_box},
};
use oblikovati_api::wire::{
    BodyCollectionInfo, METHOD_COLLECTIONS_CREATE, METHOD_FEATURES_ADD, METHOD_TRANSACTION_REDO,
    METHOD_TRANSACTION_UNDO,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

pub(super) type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A box and two lines beside it, and a layer for each name. The first layer has the two lines.
pub(super) fn part_with_layers(names: &[&str]) -> Runtime {
    let mut rt = runtime_over_box();
    for y in [-0.5, -1.0] {
        let args = json!({"shape": "line", "points": [[0.0, y, 0.0], [2.0, y, 0.0]]});
        let line = json!({"kind": "keypointCurve", "args": args});
        call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    }
    let bodies = rt.listed_bodies().unwrap();
    let lines: Vec<String> = bodies[1..].iter().map(|it| it.key.clone()).collect();
    for (at, name) in names.iter().enumerate() {
        let keys = if at == 0 { &lines[..] } else { &[] };
        let layer = json!({"name": name, "visible": true, "bodyKeys": keys});
        call_wire(&mut rt, METHOD_COLLECTIONS_CREATE, layer);
    }
    frame(&mut rt);
    rt
}

pub(super) fn layer(rt: &mut Runtime, name: &str) -> BodyCollectionInfo {
    let layers = rt.listed_layers().unwrap().into_iter();
    let mut named = layers.filter(|it| it.name == name);
    named.next().expect("the layer")
}

fn select(rt: &mut Runtime, names: &[&str]) {
    frame(rt);
    let rows = rt.frame.projection.browser().unwrap().layers.clone();
    for (at, name) in names.iter().enumerate() {
        let row = rows.iter().find(|row| row.name == *name).unwrap();
        let (id, toggle) = (row.id.clone(), at > 0);
        let choice = GuiBrowserChoice::Layers(GuiLayerChoice::Select { id, toggle });
        rt.layer_choice(&choice).unwrap().unwrap();
    }
}

fn run(rt: &mut Runtime, command: &str) {
    rt.start_command(command).unwrap();
    frame(rt);
}

fn accept(rt: &mut Runtime, command: &str, fields: &[(&str, &str)]) {
    run(rt, command);
    for (field, value) in fields {
        let value = match *field {
            "Mode" => PanelValue::Choice((*value).into()),
            _ => PanelValue::Text((*value).into()),
        };
        change(rt, field, value);
    }
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(rt);
}

/// Each row as its depth, its name and its number of members.
fn rows(rt: &mut Runtime) -> Vec<(usize, String, usize)> {
    frame(rt);
    let rows = rt.frame.projection.browser().unwrap().layers.iter();
    rows.map(|row| (row.depth, row.name.clone(), row.member_count))
        .collect()
}

fn row(depth: usize, name: &str, members: usize) -> (usize, String, usize) {
    (depth, name.into(), members)
}

fn undo(rt: &mut Runtime) {
    call_wire(rt, METHOD_TRANSACTION_UNDO, json!({}));
}

fn selected(rt: &mut Runtime) -> Vec<String> {
    let rows = rt.frame.projection.browser().unwrap().layers.iter();
    rows.filter(|row| row.is_selected)
        .map(|row| row.name.clone())
        .collect()
}

#[test]
fn a_new_folder_takes_the_selected_layers_in_their_order() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_layers(&["A", "B", "C"]);
    select(&mut rt, &["C", "A"]);
    accept(&mut rt, NEW_FOLDER, &[]);
    let wanted = [
        row(0, "Folder1", 2),
        row(1, "C", 0),
        row(1, "A", 2),
        row(0, "B", 0),
    ];
    assert_eq!(rows(&mut rt), wanted);
    accept(&mut rt, NEW_FOLDER, &[(NAME, "Folder1")]);
    assert!(
        rt.status_message.contains("expected a new name"),
        "{}",
        rt.status_message
    );
    undo(&mut rt);
    assert_eq!(rows(&mut rt).len(), 3, "the folder is one undo step");
}

#[test]
fn a_range_and_the_picks_select_layers() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_layers(&["L1", "L2", "L3"]);
    accept(&mut rt, RANGE, &[(FROM, "3"), (TO, "2")]);
    assert_eq!(selected(&mut rt), ["L2", "L3"]);
    select(&mut rt, &["L1"]);
    run(&mut rt, "Layers.PickObjects");
    assert_eq!(rt.picked_bodies().unwrap().len(), 2);
    rt.clear_layer_rows();
    run(&mut rt, "Layers.Select");
    assert_eq!(selected(&mut rt), ["L1"]);
}

#[test]
fn random_colors_keep_the_color_of_a_layer() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_layers(&["A", "B", "C"]);
    select(&mut rt, &["A"]);
    accept(
        &mut rt,
        colors::COMMAND,
        &[("Mode", "One Color"), ("Color", "200 40 10")],
    );
    rt.clear_layer_rows();
    accept(&mut rt, colors::COMMAND, &[]);
    frame(&mut rt);
    let layers = &rt.frame.projection.browser().unwrap().layers;
    let mut colors: Vec<[u8; 3]> = layers.iter().filter_map(|row| row.color).collect();
    assert_eq!(colors[0], [200, 40, 10]);
    colors.sort_unstable();
    colors.dedup();
    assert_eq!(colors.len(), 3);
}

#[test]
fn a_copy_of_a_folder_has_copies_of_the_bodies() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_layers(&["body"]);
    select(&mut rt, &["body"]);
    accept(&mut rt, NEW_FOLDER, &[]);
    run(&mut rt, "Layers.Duplicate");
    let wanted = [
        row(0, "Folder1", 1),
        row(1, "body", 2),
        row(0, "Folder1#2", 1),
        row(1, "body#2", 2),
    ];
    assert_eq!(rows(&mut rt), wanted);
    run(&mut rt, "Layers.MergeDuplicates");
    let wanted = [
        row(0, "Folder1", 1),
        row(1, "body", 4),
        row(0, "Folder1#2", 0),
    ];
    assert_eq!(rows(&mut rt), wanted);
    run(&mut rt, "Layers.DeleteUnused");
    assert_eq!(rows(&mut rt), wanted[..2]);
}

#[test]
fn the_deletion_of_a_folder_takes_its_bodies_in_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_layers(&["body", "B"]);
    select(&mut rt, &["body"]);
    accept(&mut rt, NEW_FOLDER, &[(NAME, "Inner")]);
    accept(&mut rt, NEW_FOLDER, &[(NAME, "Outer")]);
    run(&mut rt, "Layers.DeleteWithContents");
    let text = rt.frame.sheet_notice.as_ref().map(|it| it.text.to_string());
    assert_eq!(
        text.as_deref(),
        Some("Delete 3 layers and folders with 2 objects?")
    );
    run(&mut rt, "Layers.DeleteWithContents.Confirm");
    assert_eq!(rows(&mut rt), [row(0, "B", 0)]);
    assert_eq!(rt.listed_bodies().unwrap().len(), 1);
    undo(&mut rt);
    assert_eq!(rows(&mut rt).len(), 4);
}

#[test]
fn the_bar_hides_the_unused_layers_or_all_of_them() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_layers(&["used", "empty"]);
    run(&mut rt, "Layers.ToggleUnused");
    assert_eq!(rows(&mut rt), [row(0, "used", 2)]);
    run(&mut rt, "Layers.LayerBar");
    assert!(rows(&mut rt).is_empty());
    run(&mut rt, "Layers.LayerBar");
    run(&mut rt, "Layers.ToggleUnused");
    assert_eq!(rows(&mut rt).len(), 2);
}

#[test]
fn a_menu_moves_the_layers_and_deletes_only_the_folder() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_layers(&["A", "B"]);
    accept(&mut rt, NEW_FOLDER, &[]);
    select(&mut rt, &["A", "B"]);
    for (choice, folders) in [
        (GuiLayerChoice::TakeSelected("f1".into()), vec![0, 1, 1]),
        (GuiLayerChoice::TakeOut("c2".into()), vec![0, 1, 0]),
        (GuiLayerChoice::DeleteFolder("f1".into()), vec![0, 0]),
    ] {
        rt.layer_choice(&GuiBrowserChoice::Layers(choice))
            .unwrap()
            .unwrap();
        let depths: Vec<usize> = rows(&mut rt).into_iter().map(|(depth, ..)| depth).collect();
        assert_eq!(depths, folders);
    }
}

#[test]
fn no_color_is_one_step_that_undo_and_redo_repeat() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_layers(&["A", "B"]);
    let colored = |rt: &mut Runtime| {
        let layers = rt.listed_layers().unwrap();
        layers.iter().filter(|it| it.color.is_some()).count()
    };
    accept(&mut rt, colors::COMMAND, &[]);
    assert_eq!(colored(&mut rt), 2);
    accept(&mut rt, colors::COMMAND, &[("Mode", "No Color")]);
    assert_eq!(colored(&mut rt), 0);
    undo(&mut rt);
    assert_eq!(colored(&mut rt), 2);
    call_wire(&mut rt, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(colored(&mut rt), 0);
}

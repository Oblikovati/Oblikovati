// SPDX-License-Identifier: GPL-2.0-only
use super::super::tests::{Runtime, layer, part_with_layers};
use super::*;
use crate::runtime::tests::{call_wire, part_panel_picks_tests::change};
use oblikovati_api::wire::METHOD_TRANSACTION_UNDO;
use serde_json::json;

const LAYERS: [&str; 3] = ["Body", "Trim", "Glass"];

fn press(rt: &mut Runtime, button: &str) {
    change(rt, button, PanelValue::Toggle(true));
}

/// Add a category `name` with the first `count` layers.
fn add_category(rt: &mut Runtime, name: &str, count: usize) {
    rt.start_command(COMMAND).unwrap();
    press(rt, NEW);
    change(rt, NAME, PanelValue::Text(name.into()));
    for name in &LAYERS[..count] {
        let id = layer(rt, name).id;
        press(rt, &id);
    }
}

fn visible(rt: &mut Runtime) -> [bool; 3] {
    LAYERS.map(|name| layer(rt, name).visible)
}

#[test]
fn a_layer_is_visible_only_when_no_category_hides_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_layers(&LAYERS);
    add_category(&mut rt, "outer", 2);
    press(&mut rt, HIDE);
    assert_eq!(
        visible(&mut rt),
        [false, false, true],
        "{}",
        rt.status_message()
    );
    add_category(&mut rt, "first", 1);
    press(&mut rt, HIDE);
    change(&mut rt, CATEGORY, PanelValue::Choice("outer".into()));
    press(&mut rt, SHOW);
    assert_eq!(visible(&mut rt), [false, true, true]);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(visible(&mut rt), [false, false, true], "one step to undo");
}

#[test]
fn a_deleted_category_keeps_its_layers_and_shows_them() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_layers(&LAYERS);
    add_category(&mut rt, "trim", 2);
    press(&mut rt, HIDE);
    press(&mut rt, DELETE);
    assert_eq!(rt.layer_categories().unwrap(), LayerCategories::default());
    assert_eq!(visible(&mut rt), [true; 3]);
}

#[test]
fn two_categories_cannot_have_the_same_name() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_layers(&LAYERS);
    add_category(&mut rt, "trim", 1);
    add_category(&mut rt, "trim", 1);
    assert!(
        rt.status_message().contains("expected a new name"),
        "{}",
        rt.status_message()
    );
    let names: Vec<String> = rt
        .layer_categories()
        .unwrap()
        .0
        .into_iter()
        .map(|it| it.name)
        .collect();
    assert_eq!(names, ["trim", "Category1"]);
}

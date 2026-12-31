// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::GuiModelBrowser;
use oblikovati_foundation::SketchLocalEntityId;

fn placed(sketch: u64, definition: &str) -> GuiBrowserBlockInstance {
    GuiBrowserBlockInstance {
        sketch: DocumentSketchId(sketch),
        id: SketchLocalEntityId(9),
        definition: definition.into(),
        ordinal: 1,
        style: Default::default(),
    }
}

fn state(edits_sketch_block: bool) -> GuiCommandState {
    let browser = GuiModelBrowser {
        block_instances: vec![placed(1, "Rib"), placed(2, "Lug")],
        ..Default::default()
    };
    GuiCommandState {
        active_sketch: Some(DocumentSketchId(1)),
        edits_sketch_block,
        browser: Some(browser),
        ..Default::default()
    }
}

fn enabled(rows: [ChoiceRow; 2]) -> [bool; 2] {
    rows.map(|(_, enabled, _)| enabled)
}

#[test]
fn a_definition_can_open_only_with_a_block_of_the_open_sketch() {
    let open = state(false);
    assert_eq!(enabled(definition_choices(&open, "Rib")), [true, true]);
    assert_eq!(enabled(definition_choices(&open, "Lug")), [true, false]);
    let closed = GuiCommandState::default();
    assert_eq!(enabled(definition_choices(&closed, "Rib")), [false, false]);
}

#[test]
fn no_block_row_has_an_effect_while_a_block_is_open() {
    let rib = placed(1, "Rib");
    assert_eq!(enabled(instance_choices(&state(false), &rib)), [true; 2]);
    assert_eq!(enabled(instance_choices(&state(true), &rib)), [false; 2]);
    let lug = placed(2, "Lug");
    assert_eq!(enabled(instance_choices(&state(false), &lug)), [false; 2]);
}

#[test]
fn an_instance_has_the_name_of_its_definition_and_its_number() {
    let mut block = GuiBrowserBlockInstance {
        sketch: DocumentSketchId(1),
        id: SketchLocalEntityId(9),
        definition: "Rib".into(),
        ordinal: 2,
        style: Default::default(),
    };
    assert_eq!(instance_label(&block), "Rib:2");
    block.definition.clear();
    assert_eq!(instance_label(&block), ":2");
}

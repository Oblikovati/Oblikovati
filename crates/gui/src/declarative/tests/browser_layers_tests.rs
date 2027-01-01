// SPDX-License-Identifier: GPL-2.0-only
//! The body collections in the Model Browser (#4429).

use super::browser_rows_tests::{Probe, asks};
use crate::*;

fn part_with(layers: Vec<GuiBrowserLayer>) -> Probe {
    Probe::new(GuiCommandState {
        document: Some(12),
        browser: Some(GuiModelBrowser {
            name: "Hull".into(),
            layers,
            ..Default::default()
        }),
        ..Default::default()
    })
}

#[test]
fn a_collection_has_a_row_whose_menu_changes_it() {
    let _lease = crate::test_context::acquire();
    let mut probe = part_with(vec![GuiBrowserLayer {
        id: "c1".into(),
        name: "Deck".into(),
        visible: true,
        is_locked: false,
        member_count: 2,
        ..Default::default()
    }]);
    probe.find("Collections / Layers");
    let id = || String::from("c1");
    let cases = [
        (
            "Visibility",
            GuiBrowserChoice::LayerVisible {
                id: id(),
                visible: false,
            },
        ),
        (
            "Reference",
            GuiBrowserChoice::LayerLocked {
                id: id(),
                locked: true,
            },
        ),
        ("Delete", GuiBrowserChoice::DeleteLayer(id())),
    ];
    for (row, expected) in cases {
        assert!(asks(&probe.choose("Deck", row), &expected), "{row}");
    }
}

#[test]
fn a_part_without_collections_has_no_branch() {
    let _lease = crate::test_context::acquire();
    let mut probe = part_with(Vec::new());
    assert!(!probe.labels().iter().any(|it| it == "Collections / Layers"));
}

fn row(name: &str, depth: usize, is_folder: bool) -> GuiBrowserLayer {
    GuiBrowserLayer {
        id: format!("id-{name}"),
        name: name.into(),
        visible: true,
        depth,
        is_folder,
        ..Default::default()
    }
}

#[test]
fn a_click_selects_a_layer_or_a_folder() {
    let _lease = crate::test_context::acquire();
    let mut probe = part_with(vec![row("Body", 0, true), row("Deck", 1, false)]);
    for name in ["Body", "Deck"] {
        let (id, toggle) = (format!("id-{name}"), false);
        let wanted = GuiBrowserChoice::Layers(GuiLayerChoice::Select { id, toggle });
        let pressed = probe.press(name, GuiPointerButton::Left);
        assert!(asks(&pressed, &wanted), "{name}: {pressed:?}");
    }
}

#[test]
fn the_menus_change_the_folders() {
    let _lease = crate::test_context::acquire();
    let mut probe = part_with(vec![row("Body", 0, true), row("Deck", 1, false)]);
    let id = |name: &str| format!("id-{name}");
    for (name, item, choice) in [
        (
            "Body",
            "Move Selected Layers Here",
            GuiLayerChoice::TakeSelected(id("Body")),
        ),
        (
            "Body",
            "Delete Folder",
            GuiLayerChoice::DeleteFolder(id("Body")),
        ),
        (
            "Deck",
            "Move out of Folder",
            GuiLayerChoice::TakeOut(id("Deck")),
        ),
    ] {
        let chosen = probe.choose(name, item);
        assert!(asks(&chosen, &GuiBrowserChoice::Layers(choice)), "{item}");
    }
}

#[test]
fn the_arrow_of_a_folder_hides_its_layers() {
    let _lease = crate::test_context::acquire();
    let mut probe = part_with(vec![
        row("Body", 0, true),
        row("Deck", 1, false),
        row("Loose", 0, false),
    ]);
    probe.expand("Body");
    let labels = probe.labels();
    assert!(!labels.iter().any(|it| it == "Deck"), "{labels:?}");
    assert!(labels.iter().any(|it| it == "Loose"), "{labels:?}");
    probe.expand("Body");
    probe.find("Deck");
}

#[test]
fn a_long_list_has_an_arrow_at_each_end() {
    let _lease = crate::test_context::acquire();
    let rows = (1..=25).map(|at| row(&format!("L{at:02}"), 0, false));
    let mut probe = part_with(rows.collect());
    let shows = |probe: &mut Probe, name: &str| probe.labels().iter().any(|it| it == name);
    assert!(!probe.find("Scroll Up").enabled);
    assert!(shows(&mut probe, "L01") && !shows(&mut probe, "L25"));
    probe.press("Scroll Down", GuiPointerButton::Left);
    assert!(!shows(&mut probe, "L01") && shows(&mut probe, "L25"));
    assert!(!probe.find("Scroll Down").enabled);
    probe.press("Scroll Up", GuiPointerButton::Left);
    assert!(shows(&mut probe, "L01"));
}

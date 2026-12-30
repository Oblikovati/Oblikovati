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

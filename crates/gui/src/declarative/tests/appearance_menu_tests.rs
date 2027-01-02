// SPDX-License-Identifier: GPL-2.0-only
//! The row menus of the Appearance Browser delete and move an appearance (#4429).

use super::browser_rows_tests::Probe;
use crate::{
    GuiAppearanceAction as Ask, GuiAppearanceBrowser, GuiAppearanceWindows, GuiCommandState,
    GuiPointerButton::{Left, Right},
    GuiShellAction,
};
use oblikovati_command_core::AppearanceRow;
use std::sync::Arc;

fn row(id: &str, name: &str, in_document: bool) -> AppearanceRow {
    AppearanceRow {
        id: id.into(),
        name: name.into(),
        kind: "Generic".into(),
        category: "Metal".into(),
        in_document,
        picture: Default::default(),
    }
}

fn browser() -> Probe {
    let shown = GuiAppearanceBrowser {
        document: Arc::new(vec![row("own", "Own Steel", true)]),
        library: Arc::new(vec![row("lib", "Brass Polished", false)]),
        ..Default::default()
    };
    let windows = GuiAppearanceWindows {
        browser: Some(shown),
        refusal: "Own Steel is in use by Hull".into(),
        ..Default::default()
    };
    Probe::new(GuiCommandState {
        document: Some(1),
        appearance: Some(Arc::new(windows)),
        ..Default::default()
    })
}

fn has(actions: &[GuiShellAction], ask: Ask) -> bool {
    actions.contains(&GuiShellAction::Appearance(ask))
}

#[test]
fn delete_is_for_the_document_and_the_browser_tells_a_refusal() {
    let _lease = crate::test_context::acquire();
    let mut probe = browser();
    probe.find("Own Steel is in use by Hull");
    probe.press("Own Steel", Right);
    let asked = probe.press("Delete", Left);
    assert!(has(&asked, Ask::Delete("own".into())), "{asked:?}");
    probe.press("Brass Polished", Right);
    assert!(!probe.find("Delete").enabled && !probe.find("Rename").enabled);
}

#[test]
fn add_to_goes_to_the_other_side() {
    let _lease = crate::test_context::acquire();
    for (name, place, ask) in [
        (
            "Own Steel",
            "Project Library",
            Ask::AddToProject("own".into()),
        ),
        (
            "Brass Polished",
            "Document",
            Ask::AddToDocument("lib".into()),
        ),
    ] {
        let mut probe = browser();
        probe.press(name, Right);
        probe.press("Add to", Left);
        let asked = probe.press(place, Left);
        assert!(has(&asked, ask), "{name}: {asked:?}");
    }
}

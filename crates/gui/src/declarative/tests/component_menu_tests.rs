// SPDX-License-Identifier: GPL-2.0-only
//! The menu, the Properties window, and the edited row of a component of an assembly (#4433).

use super::browser_rows_tests::{Probe, asks, assembly, bolt};
use crate::*;
use oblikovati_api::types::{BOM_DEFAULT, BOM_REFERENCE};

fn grease() -> Probe {
    let mut probe = assembly();
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.occurrences = vec![GuiBrowserOccurrence {
        name: "Grease:1".into(),
        virtual_: true,
        bom_default: "purchased".into(),
        ..bolt()
    }];
    probe
}

/// Open the BOM Structure list of the menu of Grease.
fn open_structures(probe: &mut Probe) {
    probe.press("Grease:1", GuiPointerButton::Right);
    let _ = probe.press("BOM Structure", GuiPointerButton::Left);
}

#[test]
fn a_virtual_component_has_no_document_to_open() {
    let _lease = crate::test_context::acquire();
    let mut probe = grease();
    probe.press("Grease:1", GuiPointerButton::Right);
    for (label, enabled) in [
        ("Open", false),
        ("Copy", false),
        ("Substitute", false),
        ("Add to New Folder", false),
        ("BOM Structure", true),
        ("Suppress", true),
        ("Properties", true),
    ] {
        assert_eq!(probe.find(label).enabled, enabled, "{label}");
    }
}

#[test]
fn the_menu_sets_and_clears_the_structure() {
    let _lease = crate::test_context::acquire();
    let mut probe = grease();
    let path = bolt().path;
    open_structures(&mut probe);
    assert_eq!(probe.find("Default (Purchased)").checked, Some(true));
    let structure = BOM_REFERENCE;
    let own = GuiBrowserChoice::SetOccurrenceStructure { path, structure };
    let chosen = probe.press("Reference", GuiPointerButton::Left);
    assert!(asks(&chosen, &own), "{chosen:?}");
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.occurrences[0].bom_override = "reference".into();
    open_structures(&mut probe);
    assert_eq!(probe.find("Reference").checked, Some(true));
    let clear = GuiBrowserChoice::SetOccurrenceStructure {
        path: bolt().path,
        structure: BOM_DEFAULT,
    };
    let chosen = probe.press("Default (Purchased)", GuiPointerButton::Left);
    assert!(asks(&chosen, &clear), "{chosen:?}");
}

#[test]
fn a_component_with_a_file_opens_and_copies() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    let path = bolt().path;
    for (label, choice) in [
        ("Open", GuiBrowserChoice::OpenOccurrence(path.clone())),
        ("Copy", GuiBrowserChoice::CopyOccurrence(path.clone())),
        ("Properties", GuiBrowserChoice::OccurrenceProperties(path)),
    ] {
        assert!(asks(&probe.choose("Bolt:1", label), &choice), "{label}");
    }
}

fn properties(is_virtual: bool) -> GuiComponentProperties {
    GuiComponentProperties {
        path: bolt().path,
        name: "Grease:1".into(),
        structure: "Default (Purchased)".into(),
        is_virtual,
        suppressed: false,
        visible: true,
        enabled: true,
        grounded: false,
        appearance: "As Material".into(),
        offsets: std::array::from_fn(|_| "0.000 mm".into()),
        rows: vec![(GuiPropertyTab::Project, "Part Number".into(), "GR-1".into())],
        mass: Err("no mass".into()),
    }
}

#[test]
fn the_window_shows_each_value_on_its_tab() {
    let _lease = crate::test_context::acquire();
    let mut probe = grease();
    probe.request.commands.component_properties = Some(properties(true));
    probe.press("Project", GuiPointerButton::Left);
    assert_eq!(probe.find("GR-1").label, "GR-1");
    probe.press("Physical", GuiPointerButton::Left);
    assert_eq!(probe.find("no mass").label, "no mass");
    probe.press("Occurrence", GuiPointerButton::Left);
    for label in ["Appearance", "X", "Rz", "Visible", "Grounded"] {
        assert!(!probe.find(label).enabled, "{label}");
    }
    let suppress = GuiBrowserChoice::SetOccurrenceSuppressed {
        path: bolt().path,
        suppressed: true,
    };
    let chosen = probe.press("Suppress", GuiPointerButton::Left);
    assert!(asks(&chosen, &suppress), "{chosen:?}");
    let closed = probe.press("Done", GuiPointerButton::Left);
    assert!(closed.contains(&GuiShellAction::CloseComponentProperties));
}

#[test]
fn an_edited_component_is_a_row_between_the_other_ones() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.edited_in = vec![GuiEditedLevel {
        assembly: "Machine".into(),
        components: vec!["Base:1".into(), "Frame:1".into(), "Cover:1".into()],
        edited: 1,
    }];
    let top = |probe: &mut Probe, label: &str| probe.find(label).bounds[1];
    let rows = ["Machine", "Base:1", "Frame:1", "Bolt:1", "Cover:1"];
    let tops = rows.map(|label| top(&mut probe, label));
    assert!(tops.is_sorted(), "{tops:?}");
    assert!(!probe.find("Cover:1").enabled);
}

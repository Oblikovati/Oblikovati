// SPDX-License-Identifier: GPL-2.0-only
//! The measurement locators in the Model Browser (#4405).

use super::browser_rows_tests::{Probe, asks};
use crate::*;

fn part_with(locators: Vec<GuiBrowserLocator>) -> Probe {
    Probe::new(GuiCommandState {
        document: Some(12),
        browser: Some(GuiModelBrowser {
            name: "Hull".into(),
            locators,
            ..Default::default()
        }),
        ..Default::default()
    })
}

#[test]
fn a_locator_has_a_row_with_its_values_whose_menu_changes_it() {
    let _lease = crate::test_context::acquire();
    let mut probe = part_with(vec![GuiBrowserLocator {
        id: 3,
        name: "Distance1".into(),
        visible: true,
        details: vec!["Distance: 10 mm".into()],
        problem: None,
        selected: false,
    }]);
    probe.find("Locators");
    probe.find("Distance: 10 mm");
    let hide = GuiBrowserChoice::LocatorVisible {
        id: 3,
        visible: false,
    };
    for (row, expected) in [
        ("Visibility", hide),
        ("Edit", GuiBrowserChoice::EditLocator(3)),
        ("Delete", GuiBrowserChoice::DeleteLocator(3)),
    ] {
        assert!(asks(&probe.choose("Distance1", row), &expected), "{row}");
    }
    let edit = GuiBrowserChoice::EditLocator(3);
    let mut press = || probe.press("Distance1", GuiPointerButton::Left);
    assert!(!asks(&press(), &edit), "one click");
    assert!(asks(&press(), &edit), "a double-click");
}

#[test]
fn the_row_of_a_picked_locator_is_marked() {
    let _lease = crate::test_context::acquire();
    let row = |name: &str, selected| GuiBrowserLocator {
        id: 1,
        name: name.into(),
        visible: true,
        details: Vec::new(),
        problem: None,
        selected,
    };
    let mut probe = part_with(vec![row("Distance1", true), row("Radius1", false)]);
    assert_eq!(probe.find("Distance1").checked, Some(true));
    assert_eq!(probe.find("Radius1").checked, Some(false));
}

#[test]
fn a_part_without_locators_has_no_branch() {
    let _lease = crate::test_context::acquire();
    let mut probe = part_with(Vec::new());
    assert!(!probe.labels().iter().any(|it| it == "Locators"));
}

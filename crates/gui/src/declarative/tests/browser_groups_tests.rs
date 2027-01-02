// SPDX-License-Identifier: GPL-2.0-only
//! The row of a group in the Model Browser (#4405).

use super::browser_rows_tests::{Probe, asks};
use crate::*;

fn member(name: &str, id: u64) -> GuiBrowserBody {
    GuiBrowserBody {
        name: name.into(),
        feature: oblikovati_foundation::DatumFeatureId(id),
        key: name.into(),
        index: 0,
        visible: true,
        faces: 1,
        appearance: String::new(),
        physical: None,
    }
}

#[test]
fn a_group_shows_its_members_and_a_press_picks_it() {
    let _lease = crate::test_context::acquire();
    let mut probe = Probe::new(GuiCommandState {
        document: Some(12),
        browser: Some(GuiModelBrowser {
            name: "Hull".into(),
            groups: vec![GuiBrowserGroup {
                name: "Deck".into(),
                members: vec![member("Left", 1), member("Right", 2)],
            }],
            ..Default::default()
        }),
        ..Default::default()
    });
    let rows = probe.labels();
    assert!(
        ["Left", "Right"]
            .iter()
            .all(|name| rows.iter().any(|it| it == name)),
        "{rows:?}"
    );
    let pressed = probe.press("Deck", GuiPointerButton::Left);
    assert!(asks(&pressed, &GuiBrowserChoice::Group("Deck".into())));
}

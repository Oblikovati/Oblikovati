// SPDX-License-Identifier: GPL-2.0-only
//! Each control of the windows for appearances asks the host for the change that it names (#4429).

use super::browser_rows_tests::Probe;
use crate::*;
use oblikovati_command_core::{
    AppearanceRow, SurfaceControl, SurfaceField, SurfaceNumber, SurfaceSection, SurfaceValue,
};
use std::sync::Arc;

const LEFT: GuiPointerButton = GuiPointerButton::Left;

fn field(id: &str, label: &str, control: SurfaceControl) -> SurfaceField {
    SurfaceField {
        id: id.into(),
        label: label.into(),
        enabled: true,
        control,
    }
}

fn section(
    id: &str,
    title: &str,
    switch: Option<bool>,
    fields: Vec<SurfaceField>,
) -> SurfaceSection {
    SurfaceSection {
        id: id.into(),
        title: title.into(),
        switch,
        is_open: switch.is_none(),
        fields,
    }
}

fn sections() -> Vec<SurfaceSection> {
    let image = SurfaceControl::Image {
        shown: None,
        is_file: false,
        kinds: vec!["Checker".into()],
    };
    let count = SurfaceControl::Number(SurfaceNumber {
        value: 3.,
        least: 1.,
        most: 50.,
        decimals: 0,
        unit: "",
    });
    let color = field("color", "Color", SurfaceControl::Color([1, 2, 3]));
    vec![
        section(
            "generic",
            "Generic",
            None,
            vec![
                color,
                field("image", "Image", image),
                field("number", "Number", count),
            ],
        ),
        section("tint", "Tint", Some(false), Vec::new()),
    ]
}

fn windows() -> GuiAppearanceWindows {
    let row = AppearanceRow {
        id: "a".into(),
        name: "Ocean".into(),
        kind: "Generic".into(),
        category: "Uncategorized".into(),
        in_document: true,
        ..Default::default()
    };
    GuiAppearanceWindows {
        kinds: vec!["Generic".into(), "Ceramic".into()],
        browser: Some(GuiAppearanceBrowser {
            document: Arc::new(vec![row]),
            ..Default::default()
        }),
        editor: Some(GuiAppearanceEditor {
            sections: sections(),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn probe(windows: GuiAppearanceWindows) -> Probe {
    Probe::new(GuiCommandState {
        document: Some(1),
        appearance: Some(Arc::new(windows)),
        ..Default::default()
    })
}

fn asked(actions: &[GuiShellAction]) -> Vec<GuiAppearanceAction> {
    let asked = actions.iter().filter_map(|action| match action {
        GuiShellAction::Appearance(it) => Some(it.clone()),
        _ => None,
    });
    asked.collect()
}

fn change(field: &str, value: SurfaceValue) -> GuiAppearanceAction {
    GuiAppearanceAction::Change {
        slot: None,
        field: field.into(),
        value,
    }
}

#[test]
fn the_form_tells_its_values_and_sends_changes() {
    let _lease = crate::test_context::acquire();
    let mut probe = probe(windows());
    let color = probe.find("Generic Color");
    assert_eq!(color.value.as_deref(), Some("RGB 1 2 3"));
    let image = probe.find("Generic Image");
    assert_eq!(image.value.as_deref(), Some("No image selected"));
    let actions = probe.press("Increase Generic Number", LEFT);
    assert_eq!(
        asked(&actions),
        [change("number", SurfaceValue::Number(4.))]
    );
    let switch = probe.find("Tint");
    assert_eq!(switch.value.as_deref(), Some("Collapsed"));
}

#[test]
fn the_image_menu_offers_textures_and_no_edit_without_an_image() {
    let _lease = crate::test_context::acquire();
    let mut probe = probe(windows());
    probe.press("Generic Image Menu", LEFT);
    assert!(!probe.find("Edit Image").enabled);
    assert!(!probe.find("Remove Image").enabled);
    let actions = probe.press("Checker", LEFT);
    let texture = SurfaceValue::Texture("Checker".into());
    assert_eq!(asked(&actions), [change("image", texture)]);
}

#[test]
fn ok_and_apply_wait_for_a_change() {
    let _lease = crate::test_context::acquire();
    let mut shown = windows();
    assert!(!probe(shown.clone()).find("Apply").enabled);
    shown.editor.as_mut().unwrap().is_changed = true;
    let actions = probe(shown).press("Apply", LEFT);
    assert_eq!(asked(&actions), [GuiAppearanceAction::Apply]);
}

#[test]
fn a_row_of_the_browser_has_a_menu_to_edit_it() {
    let _lease = crate::test_context::acquire();
    let mut shown = windows();
    shown.editor = None;
    let mut probe = probe(shown);
    let row = probe.find("Ocean");
    assert_eq!(row.value.as_deref(), Some("Generic, Uncategorized"));
    let actions = probe.press("Ocean", LEFT);
    assert_eq!(asked(&actions), [GuiAppearanceAction::Select("a".into())]);
    probe.press("Ocean", GuiPointerButton::Right);
    let actions = probe.press("Edit", LEFT);
    assert_eq!(asked(&actions), [GuiAppearanceAction::Edit("a".into())]);
}

#[test]
fn the_question_has_three_answers() {
    let _lease = crate::test_context::acquire();
    let mut shown = windows();
    shown.question = "Ocean".into();
    let mut probe = probe(shown);
    assert!(probe.find("Yes").enabled && probe.find("No").enabled);
    let actions = probe.press("No", LEFT);
    let answer = GuiAppearanceAction::AnswerSave(GuiSaveAnswer::No);
    assert_eq!(asked(&actions), [answer]);
}

/// A browser without an editor, over a part whose body has the appearance.
fn browser_over_part() -> Probe {
    let mut shown = windows();
    shown.editor = None;
    let body = GuiBrowserBody {
        name: "Solid1".into(),
        feature: oblikovati_foundation::DatumFeatureId(1),
        key: "solid:1".into(),
        index: 0,
        visible: true,
        faces: 6,
        appearance: "a".into(),
        physical: None,
    };
    let mut probe = probe(shown);
    probe.request.commands.browser = Some(GuiModelBrowser {
        name: "Hull".into(),
        bodies: vec![body],
        ..Default::default()
    });
    probe
}

#[test]
fn rename_asks_the_host_for_the_typed_name() {
    let _lease = crate::test_context::acquire();
    let mut probe = browser_over_part();
    probe.press("Ocean", GuiPointerButton::Right);
    probe.press("Rename", LEFT);
    assert_eq!(
        probe.find("Appearance Name").value.as_deref(),
        Some("Ocean")
    );
    probe.frame(vec![GuiInputEvent::Text("Lake".into())]);
    let actions = probe.press("OK", LEFT);
    let [GuiAppearanceAction::Rename { id, name }] = &asked(&actions)[..] else {
        panic!("expected one Rename, got {actions:?}");
    };
    assert_eq!((id.as_str(), name.contains("Lake")), ("a", true));
}

#[test]
fn where_used_names_the_body() {
    let _lease = crate::test_context::acquire();
    let mut probe = browser_over_part();
    probe.press("Ocean", GuiPointerButton::Right);
    let before = probe.labels();
    probe.press("Where Used", LEFT);
    let after = probe.labels();
    let count = |labels: &[String]| labels.iter().filter(|it| *it == "Solid1").count();
    assert_eq!(count(&after), count(&before) + 1, "{after:?}");
}

/// The first right click closes only the old menu when a row waits for the press (#4405).
#[test]
fn a_right_click_beside_an_open_menu_opens_the_menu_of_the_row() {
    let _lease = crate::test_context::acquire();
    let mut probe = browser_over_part();
    let [left, top, _, bottom] = probe.find("Ocean").bounds;
    probe.press("Ocean", GuiPointerButton::Right);
    probe.press("Where Used", LEFT);
    for pressed in [true, false] {
        let key = GuiKey::Escape;
        probe.frame(vec![GuiInputEvent::Key { key, pressed }]);
    }
    let beside = [left + 8., (top + bottom) / 2.];
    probe.press_at(beside, GuiPointerButton::Right);
    assert!(probe.labels().iter().any(|it| it == "Where Used"));
}

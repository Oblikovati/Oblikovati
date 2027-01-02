// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Model State and Design View representation browser rows (#4429).

use super::browser_rows_tests::{Probe, open_branch};
use crate::declarative::browser_representations_dialogs::{PendingNewState, RepresentationUiState};
use crate::declarative::browser_view_options::{
    ScaleInputStatus, classify_scale_input, format_annotation_scale,
};
use crate::declarative::view_models::part_views::{
    GuiModelStateMember, GuiModelStateMembers, GuiPartDesignView, GuiPartDesignViews,
};
use crate::*;
use oblikovati_api::types::{
    PART_ANNOTATION_SCALE_AUTO, PART_ANNOTATION_SCALE_CUSTOM, PartAnnotationScale,
};

fn part_probe() -> Probe {
    let mut states = GuiModelStateMembers::default();
    states.insert(2, "Short").unwrap();
    let browser = GuiModelBrowser {
        name: "Plate".into(),
        model_states: Some(states),
        part_design_views: Some(GuiPartDesignViews::default()),
        bodies: vec![GuiBrowserBody {
            key: "body-1".into(),
            index: 0,
            name: "Solid1".into(),
            visible: true,
            appearance: String::new(),
            faces: 6,
            physical: None,
            feature: oblikovati_foundation::DatumFeatureId(1),
        }],
        ..Default::default()
    };
    Probe::new(GuiCommandState {
        document: Some(7),
        authoring: GuiAuthoringContext::Part,
        browser: Some(browser),
        ..Default::default()
    })
}

fn asks(actions: &[GuiShellAction], expected: &GuiBrowserChoice) -> bool {
    actions.iter().any(|action| {
        matches!(
            action,
            GuiShellAction::BrowserChoice { document: 7, choice } if choice == expected
        )
    })
}

#[test]
fn design_view_context_menu_offers_copy_and_bulk_visibility() {
    let _lease = crate::test_context::acquire();
    let mut probe = part_probe();
    open_branch(&mut probe, "View: Primary");
    let copy_actions = probe.choose("Primary", "Copy");
    assert!(asks(&copy_actions, &GuiBrowserChoice::CopyPartView(1)));
    let hide_actions = probe.choose("Primary", "All Hidden");
    assert!(asks(
        &hide_actions,
        &GuiBrowserChoice::BodyVisible {
            key: "body-1".into(),
            visible: false,
        }
    ));
    let show_actions = probe.choose("Primary", "All Visible");
    assert!(asks(
        &show_actions,
        &GuiBrowserChoice::BodyVisible {
            key: "body-1".into(),
            visible: true,
        }
    ));
}

#[test]
fn scale_validation_accepts_positive_ratios_and_rejects_invalid_text() {
    assert_eq!(classify_scale_input("Auto"), ScaleInputStatus::Auto);
    assert_eq!(classify_scale_input("auto"), ScaleInputStatus::Auto);
    assert_eq!(classify_scale_input("3:2"), ScaleInputStatus::ValidCustom);
    assert_eq!(classify_scale_input("1.5"), ScaleInputStatus::ValidCustom);
    assert_eq!(classify_scale_input("0"), ScaleInputStatus::Invalid);
    assert_eq!(classify_scale_input("1:0"), ScaleInputStatus::Invalid);
    assert_eq!(classify_scale_input("-2:1"), ScaleInputStatus::Invalid);
    assert_eq!(classify_scale_input("abc"), ScaleInputStatus::Invalid);
    assert_eq!(classify_scale_input(""), ScaleInputStatus::Invalid);
}

#[test]
fn format_annotation_scale_handles_auto_and_ratio() {
    let auto = PartAnnotationScale {
        mode: PART_ANNOTATION_SCALE_AUTO,
        numerator: 0,
        denominator: 0,
    };
    assert_eq!(format_annotation_scale(&auto), "Auto");
    let ratio = PartAnnotationScale {
        mode: PART_ANNOTATION_SCALE_CUSTOM,
        numerator: 3,
        denominator: 2,
    };
    assert_eq!(format_annotation_scale(&ratio), "3:2");
}

#[test]
fn pending_view_and_state_arm_inline_rename_and_optional_activation() {
    let mut ui = RepresentationUiState {
        pending_new_view_ids: Some(vec![1]),
        ..Default::default()
    };
    let views = vec![
        GuiPartDesignView {
            id: 1,
            name: "Primary".into(),
            built_in: true,
            active: true,
            locked: false,
            published: true,
            autosave_camera: true,
            annotation_scale: PartAnnotationScale::default(),
            standard_orientation: Default::default(),
            camera: None,
        },
        GuiPartDesignView {
            id: 6,
            name: "View1".into(),
            built_in: false,
            active: false,
            locked: false,
            published: true,
            autosave_camera: true,
            annotation_scale: PartAnnotationScale::default(),
            standard_orientation: Default::default(),
            camera: None,
        },
    ];
    ui.resolve_pending_view(&views);
    assert_eq!(ui.selected_view, Some(6));
    assert_eq!(
        ui.inline_rename.as_ref().map(|r| (r.id, r.buffer.as_str())),
        Some((6, "View1"))
    );

    ui.pending_new_state = Some(PendingNewState {
        existing_ids: vec![1],
        activate: true,
    });
    let members = vec![
        GuiModelStateMember {
            id: 1,
            name: "Primary".into(),
            primary: true,
        },
        GuiModelStateMember {
            id: 2,
            name: "Model State1".into(),
            primary: false,
        },
    ];
    let mut actions = Vec::new();
    ui.resolve_pending_state(7, &members, &mut actions);
    assert_eq!(
        actions,
        vec![GuiShellAction::BrowserChoice {
            document: 7,
            choice: GuiBrowserChoice::ActivateModelState(2),
        }]
    );
    assert_eq!(
        ui.inline_rename.as_ref().map(|r| (r.id, r.buffer.as_str())),
        Some((2, "Model State1"))
    );
}

fn view_option(option: GuiPartViewOption) -> GuiBrowserChoice {
    GuiBrowserChoice::SetPartViewOption { id: 1, option }
}

/// Open a menu below the menu of the Primary view, and press one of its rows.
fn choose_below(probe: &mut Probe, menu: &str, item: &str) -> Vec<GuiShellAction> {
    probe.choose("Primary", menu);
    probe.press(item, GuiPointerButton::Left)
}

/// The rows had a mark, but a press on them asked for nothing (#4429).
#[test]
fn the_option_rows_of_a_view_ask_for_the_other_value() {
    let _lease = crate::test_context::acquire();
    let mut probe = part_probe();
    open_branch(&mut probe, "View: Primary");
    let actions = probe.choose("Primary", "Publish");
    let hidden = view_option(GuiPartViewOption::Published(false));
    assert!(asks(&actions, &hidden), "{actions:?}");
    let actions = choose_below(&mut probe, "Camera View", "Autosave Camera");
    let kept = view_option(GuiPartViewOption::AutosaveCamera(false));
    assert!(asks(&actions, &kept), "{actions:?}");
}

#[test]
fn a_fixed_annotation_scale_asks_for_its_ratio() {
    let _lease = crate::test_context::acquire();
    let mut probe = part_probe();
    open_branch(&mut probe, "View: Primary");
    let actions = choose_below(&mut probe, "Annotation Scale", "1:2");
    let scale = GuiAnnotationScale::Fixed([1, 2]);
    let wanted = view_option(GuiPartViewOption::AnnotationScale(scale));
    assert!(asks(&actions, &wanted), "{actions:?}");
}

#[test]
fn a_custom_annotation_scale_asks_for_its_ratio_after_ok() {
    let _lease = crate::test_context::acquire();
    let mut probe = part_probe();
    open_branch(&mut probe, "View: Primary");
    choose_below(&mut probe, "Annotation Scale", "Custom");
    // The field gets the focus, with its text selected, in the first frames of the dialog.
    probe.labels();
    probe.frame(vec![GuiInputEvent::Text("3:2".into())]);
    let actions = probe.press("OK", GuiPointerButton::Left);
    let scale = GuiAnnotationScale::Custom([3, 2]);
    let wanted = view_option(GuiPartViewOption::AnnotationScale(scale));
    assert!(asks(&actions, &wanted), "{actions:?}");
}

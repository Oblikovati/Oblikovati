// SPDX-License-Identifier: GPL-2.0-only
//! The property dialogs of a feature, a body, and the part change the live document (#4308).

use super::*;
use oblikovati_api::wire::*;
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::{
    GuiFeatureCondition, GuiFeatureEdit, GuiModelBrowser, GuiPartAssetKind, GuiShellAction,
};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn part_with_block() -> (Runtime, u64) {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "Block", "20 mm");
    let document = rt.workspace().active_document_id().unwrap().raw();
    (rt, document)
}

fn browser(rt: &mut Runtime) -> GuiModelBrowser {
    rt.sync_display_from_workspace().unwrap();
    rt.refresh_document_projection();
    rt.build_frame_commands().browser.unwrap()
}

/// What Feature Properties sends when the user changes nothing.
fn unchanged_edit(rt: &mut Runtime) -> GuiFeatureEdit {
    let browser = browser(rt);
    let row = browser.features.first().unwrap();
    GuiFeatureEdit {
        feature: row.id,
        name: row.name.clone(),
        always_suppressed: row.suppressed,
        condition: None,
        adaptive: false,
        appearance: None,
    }
}

fn history_position(rt: &mut Runtime) -> i64 {
    let history = call_wire(rt, METHOD_TRANSACTION_HISTORY, json!({}));
    history["position"].as_i64().unwrap()
}

#[test]
fn a_new_name_and_suppression_are_one_undo_step() {
    let _guard = lock_gui_runtime();
    let (mut rt, document) = part_with_block();
    let mut edit = unchanged_edit(&mut rt);
    edit.name = "Base".into();
    edit.always_suppressed = true;
    let before = history_position(&mut rt);
    rt.handle_shell_action(&GuiShellAction::EditFeature { document, edit });
    assert_eq!(history_position(&mut rt), before + 1);
    let row = browser(&mut rt).features[0].clone();
    assert_eq!((row.name.as_str(), row.suppressed), ("Base", true));
    rt.handle_shell_action(&GuiShellAction::Undo);
    let row = browser(&mut rt).features[0].clone();
    assert_ne!(row.name, "Base");
    assert!(!row.suppressed);
}

#[test]
fn feature_properties_without_a_change_make_no_undo_step() {
    let _guard = lock_gui_runtime();
    let (mut rt, document) = part_with_block();
    let edit = unchanged_edit(&mut rt);
    let before = history_position(&mut rt);
    rt.handle_shell_action(&GuiShellAction::EditFeature { document, edit });
    assert_eq!(history_position(&mut rt), before);
}

#[test]
fn feature_choices_without_a_store_are_refused_by_name() {
    let _guard = lock_gui_runtime();
    let (mut rt, document) = part_with_block();
    let plain = unchanged_edit(&mut rt);
    let condition = GuiFeatureCondition {
        parameter: "d0".into(),
        comparison: 0,
        value: "5".into(),
    };
    let refused = [
        (
            "Suppress If",
            GuiFeatureEdit {
                condition: Some(condition),
                ..plain.clone()
            },
        ),
        (
            "Adaptive",
            GuiFeatureEdit {
                adaptive: true,
                ..plain.clone()
            },
        ),
        (
            "Feature Appearance",
            GuiFeatureEdit {
                appearance: Some("Steel".into()),
                ..plain
            },
        ),
    ];
    for (name, mut edit) in refused {
        edit.name = "Changed".into();
        rt.handle_shell_action(&GuiShellAction::EditFeature { document, edit });
        let expected = format!("{name} is not available in this version");
        assert_eq!(rt.status_message(), expected);
        assert_ne!(browser(&mut rt).features[0].name, "Changed");
    }
}

#[test]
fn edit_feature_opens_the_panel_of_that_feature() {
    let _guard = lock_gui_runtime();
    let (mut rt, _) = part_with_block();
    let feature = browser(&mut rt).features[0].id;
    rt.handle_shell_action(&GuiShellAction::OpenFeatureEdit(feature));
    assert!(
        rt.shell.property_panel().is_open(),
        "{}",
        rt.status_message()
    );
    assert!(rt.workspace().repl().active_tool().is_some());
    let missing = GuiShellAction::OpenFeatureEdit(DatumFeatureId(9999));
    rt.handle_shell_action(&missing);
    assert!(
        rt.status_message().contains("9999"),
        "{}",
        rt.status_message()
    );
}

#[test]
fn update_shows_the_physical_values_until_the_model_changes() {
    let _guard = lock_gui_runtime();
    let (mut rt, document) = part_with_block();
    assert!(browser(&mut rt).bodies[0].physical.is_none());
    let update = GuiShellAction::UpdateBodyProperties { document, body: 0 };
    rt.handle_shell_action(&update);
    let measured = browser(&mut rt).bodies[0].physical.clone().unwrap();
    let reply = call_wire(&mut rt, METHOD_BODY_PHYSICAL_PROPS, json!({"bodyIndex": 0}));
    let volume = reply["volumeMm3"].as_f64().unwrap();
    assert!(volume > 0.0);
    assert_eq!(measured.volume, format!("{volume:.3} mm^3"));
    let mut edit = unchanged_edit(&mut rt);
    edit.name = "Base".into();
    rt.handle_shell_action(&GuiShellAction::EditFeature { document, edit });
    assert!(browser(&mut rt).bodies[0].physical.is_none());
}

#[test]
fn the_part_takes_a_material_and_an_appearance_from_the_lists() {
    let _guard = lock_gui_runtime();
    let (mut rt, document) = part_with_block();
    let shown = browser(&mut rt);
    let material = shown.materials.first().expect("materials").id.clone();
    let look = shown.appearances.first().expect("appearances").id.clone();
    for (kind, id) in [
        (GuiPartAssetKind::Material, &material),
        (GuiPartAssetKind::Appearance, &look),
    ] {
        let id = id.clone();
        rt.handle_shell_action(&GuiShellAction::AssignPartAsset { document, kind, id });
    }
    let shown = browser(&mut rt);
    assert_eq!(shown.part_material, Some(material));
    assert_eq!(shown.part_appearance, Some(look));
}

#[test]
fn a_body_takes_and_clears_an_appearance_while_open_clear_is_refused() {
    let _guard = lock_gui_runtime();
    let (mut rt, document) = part_with_block();
    let shown = browser(&mut rt);
    let appearance = shown.appearances[0].id.clone();
    let key = shown.bodies[0].key.clone();
    let set = |appearance: String| GuiShellAction::SetBodyAppearance {
        document,
        key: key.clone(),
        appearance,
    };
    rt.handle_shell_action(&set(appearance.clone()));
    assert_eq!(browser(&mut rt).bodies[0].appearance, appearance);
    rt.handle_shell_action(&GuiShellAction::OpenClearBodyAppearance { document });
    assert!(
        rt.status_message()
            .ends_with("use Undo to remove an appearance")
    );
    assert_eq!(browser(&mut rt).bodies[0].appearance, appearance);
    rt.handle_shell_action(&set(String::new()));
    assert!(browser(&mut rt).bodies[0].appearance.is_empty());
}

#[test]
fn a_late_property_action_does_not_change_another_document() {
    let _guard = lock_gui_runtime();
    let (mut rt, document) = part_with_block();
    let edit = unchanged_edit(&mut rt);
    let other = document + 100;
    for action in [
        GuiShellAction::EditFeature {
            document: other,
            edit,
        },
        GuiShellAction::UpdateBodyProperties {
            document: other,
            body: 0,
        },
    ] {
        rt.handle_shell_action(&action);
        assert!(rt.status_message().contains("expected the active document"));
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! The Material Editor changes one material of the document in one undo step (#4429).

use super::*;
use crate::runtime::tests::call_wire;
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_MATERIALS_CREATE, METHOD_MATERIALS_LIST,
    METHOD_MODEL_ASSIGN_MATERIAL, METHOD_TRANSACTION_UNDO,
};
use oblikovati_gui::GuiShellAction;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Desktop = DesktopRuntime<MemoryDocumentFiles>;

/// A part that owns a copy of a library material, whose editor is open.
fn part_with_material() -> (Desktop, String) {
    let mut desktop = Desktop::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({"type": "part", "name": "Hull"});
    call_wire(&mut desktop, METHOD_DOCUMENTS_CREATE, part);
    let known = call_wire(&mut desktop, METHOD_MATERIALS_LIST, json!({}));
    let copy = json!({"baseId": known["materials"][0]["id"], "name": "Steel"});
    call_wire(&mut desktop, METHOD_MATERIALS_CREATE, copy);
    let known = call_wire(&mut desktop, METHOD_MATERIALS_LIST, json!({}));
    let known = known["materials"].as_array().unwrap();
    let steel = known
        .iter()
        .find(|row| row["displayName"] == "Steel")
        .unwrap();
    let assign = json!({"materialId": steel["id"]});
    call_wire(&mut desktop, METHOD_MODEL_ASSIGN_MATERIAL, assign);
    let steel = steel["id"].as_str().unwrap().to_owned();
    ask(&mut desktop, Ask::Open(steel.clone())).unwrap();
    (desktop, steel)
}

fn ask(desktop: &mut Desktop, action: Ask) -> Result<(), String> {
    let done = desktop.run_action(&GuiShellAction::Material(action));
    desktop.refresh_material_editor();
    done
}

fn shown(desktop: &Desktop) -> Option<Arc<GuiMaterialEditor>> {
    desktop.build_frame_commands().material_editor
}

fn changed(desktop: &Desktop) -> GuiMaterial {
    let mut material = shown(desktop).unwrap().material.clone();
    material.name = "Hull steel".into();
    material.manufacturer = "Foundry".into();
    material.material_type = "Metal".into();
    material.physical.specific_heat = 0.46;
    material
}

#[test]
fn apply_stores_the_values_and_undo_brings_the_old_ones_back() {
    let _lease = crate::test_context::acquire();
    let (mut desktop, steel) = part_with_material();
    let before = shown(&desktop).unwrap();
    let wanted = changed(&desktop);
    ask(&mut desktop, Ask::Apply(Box::new(wanted.clone()))).unwrap();
    assert_eq!(shown(&desktop).unwrap().material, wanted);
    let (info, more) = desktop.workspace.owned_material(&steel).unwrap();
    assert_eq!(
        (info.display_name.as_str(), more.manufacturer.as_str()),
        ("Hull steel", "Foundry")
    );
    assert!((info.thermal.specific_heat - 460.).abs() < 1e-9);
    call_wire(&mut desktop, METHOD_TRANSACTION_UNDO, json!({}));
    desktop.refresh_material_editor();
    assert_eq!(shown(&desktop).unwrap().material, before.material);
}

#[test]
fn ok_closes_the_editor_and_a_refusal_keeps_it_open_with_the_cause() {
    let _lease = crate::test_context::acquire();
    let (mut desktop, steel) = part_with_material();
    let mut unnamed = changed(&desktop);
    unnamed.name = " ".into();
    assert!(ask(&mut desktop, Ask::Accept(Box::new(unnamed))).is_err());
    let refusal = shown(&desktop).unwrap().refusal.clone();
    assert!(
        refusal.contains(&steel) && refusal.contains("\" \""),
        "{refusal}"
    );
    let wanted = changed(&desktop);
    ask(&mut desktop, Ask::Accept(Box::new(wanted))).unwrap();
    assert!(shown(&desktop).is_none());
    let (info, _) = desktop.workspace.owned_material(&steel).unwrap();
    assert_eq!(info.display_name, "Hull steel");
}

#[test]
fn cancel_changes_nothing_and_another_document_closes_the_editor() {
    let _lease = crate::test_context::acquire();
    let (mut desktop, steel) = part_with_material();
    ask(&mut desktop, Ask::Close).unwrap();
    assert!(shown(&desktop).is_none());
    ask(&mut desktop, Ask::Open(steel)).unwrap();
    let part = json!({"type": "part", "name": "Other"});
    call_wire(&mut desktop, METHOD_DOCUMENTS_CREATE, part);
    desktop.refresh_material_editor();
    assert!(shown(&desktop).is_none());
    let missing = ask(&mut desktop, Ask::Open("wood".into())).unwrap_err();
    assert!(missing.contains("\"wood\""), "{missing}");
}

#[test]
fn each_type_of_the_editor_is_a_type_of_the_document() {
    for label in ["Metal", "Paint/Coating", "Wood"] {
        let kind: Result<serde_json::Value, _> = kind_from_label(label);
        assert!(kind.is_ok(), "{label}");
    }
}

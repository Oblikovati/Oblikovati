// SPDX-License-Identifier: GPL-2.0-only
//! The windows for appearances ask before they drop changes, and they follow the document (#4429).

use super::*;
use oblikovati_api::wire::METHOD_DOCUMENTS_CREATE;
use oblikovati_command_core::{SurfacePicture, SurfaceValue};
use oblikovati_gui::{
    GuiAppearanceAction as Action, GuiAppearanceWindows, GuiSaveAnswer, GuiShellAction,
};
use serde_json::json;
use std::sync::Arc;

type Desktop = DesktopRuntime<MemoryDocumentFiles>;

fn ask(desktop: &mut Desktop, action: Action) -> Arc<GuiAppearanceWindows> {
    desktop.handle_shell_action(&GuiShellAction::Appearance(action));
    desktop.refresh_appearance_windows();
    let shown = desktop.build_frame_commands().appearance;
    shown.unwrap_or_else(|| panic!("no window: {}", desktop.status_message()))
}

fn part_with_browser() -> Desktop {
    let mut desktop = Desktop::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let args = json!({"type": "part", "name": "Hull"});
    call_wire(&mut desktop, METHOD_DOCUMENTS_CREATE, args);
    desktop.start_command("Tools.AppearanceBrowser").unwrap();
    desktop
}

fn change(field: &str, value: SurfaceValue) -> Action {
    Action::Change {
        slot: None,
        field: field.into(),
        value,
    }
}

fn choose(field: &str, text: &str) -> Action {
    change(field, SurfaceValue::Choice(text.into()))
}

/// The part with a Generic appearance, and a Ceramic one whose finish has an open change.
fn with_open_change() -> (Desktop, String, String) {
    let mut desktop = part_with_browser();
    let shown = ask(&mut desktop, Action::Create("Generic".into()));
    let generic = shown.browser.as_ref().unwrap().selected.clone();
    let shown = ask(&mut desktop, Action::Create("Ceramic".into()));
    let ceramic = shown.browser.as_ref().unwrap().selected.clone();
    let shown = ask(&mut desktop, choose("finish", "Matte"));
    assert!(shown.editor.as_ref().unwrap().is_changed);
    (desktop, generic, ceramic)
}

#[test]
fn a_new_appearance_is_selected_and_opens_its_editor() {
    let _lease = lock_gui_runtime();
    let mut desktop = part_with_browser();
    let shown = ask(&mut desktop, Action::Create("Metal".into()));
    let editor = shown.editor.as_ref().unwrap();
    assert_eq!(editor.information.name, "Default Metal");
    assert!(!editor.is_changed);
    let browser = shown.browser.as_ref().unwrap();
    assert_eq!(browser.document[0].id, browser.selected);
    assert_eq!(*browser.library, desktop.workspace.library_appearances());
    assert!(!browser.library.is_empty());
}

#[test]
fn a_close_with_changes_waits_for_the_answer() {
    let _lease = lock_gui_runtime();
    let (mut desktop, ..) = with_open_change();
    let shown = ask(&mut desktop, Action::Close);
    assert_eq!(shown.question, "Default Ceramic");
    let shown = ask(&mut desktop, Action::AnswerSave(GuiSaveAnswer::Cancel));
    assert!(shown.question.is_empty());
    assert!(shown.editor.as_ref().unwrap().is_changed);
    ask(&mut desktop, Action::Close);
    let shown = ask(&mut desktop, Action::AnswerSave(GuiSaveAnswer::No));
    assert!(shown.editor.is_none());
}

#[test]
fn another_selection_keeps_the_change_until_the_appearance_opens_again() {
    let _lease = lock_gui_runtime();
    let (mut desktop, generic, ceramic) = with_open_change();
    let shown = ask(&mut desktop, Action::Select(generic));
    assert!(shown.editor.is_none() && shown.question.is_empty());
    let shown = ask(&mut desktop, Action::Edit(ceramic));
    assert_eq!(shown.question, "Default Ceramic");
    let shown = ask(&mut desktop, Action::AnswerSave(GuiSaveAnswer::Yes));
    let editor = shown.editor.as_ref().unwrap();
    assert!(!editor.is_changed);
    assert!(format!("{:?}", editor.sections).contains("selected: \"Matte\""));
}

#[test]
fn a_computed_texture_opens_its_editor_and_a_chosen_picture_does_not() {
    let _lease = lock_gui_runtime();
    let mut desktop = part_with_browser();
    ask(&mut desktop, Action::Create("Generic".into()));
    let checker = change("image", SurfaceValue::Texture("Checker".into()));
    let shown = ask(&mut desktop, checker);
    let texture = shown.editor.as_ref().unwrap().texture.as_ref();
    assert_eq!(texture.unwrap().name, "Checker");
    ask(&mut desktop, Action::CloseTexture);
    let shown = ask(&mut desktop, Action::ChoosePicture("image".into()));
    assert!(shown.editor.as_ref().unwrap().wants_picture);
    let rgb = Arc::new(vec![[0, 0, 255], [255, 200, 0]]);
    let picture = SurfacePicture {
        extent: [2, 1],
        rgb,
    };
    let shown = ask(&mut desktop, Action::PickPicture("two.png".into(), picture));
    let editor = shown.editor.as_ref().unwrap();
    assert!(!editor.wants_picture && editor.texture.is_none());
    let shown = ask(&mut desktop, Action::OpenTexture("image".into()));
    let texture = shown.editor.as_ref().unwrap().texture.as_ref();
    assert_eq!(texture.unwrap().name, "two.png");
}

#[test]
fn a_canceled_picture_keeps_the_old_choice() {
    let _lease = lock_gui_runtime();
    let mut desktop = part_with_browser();
    ask(&mut desktop, Action::Create("Ceramic".into()));
    ask(&mut desktop, change("bumps", SurfaceValue::Flag(true)));
    let shown = ask(&mut desktop, choose("bump.type", "Custom"));
    assert!(shown.editor.as_ref().unwrap().wants_picture, "{shown:?}");
    let shown = ask(&mut desktop, Action::CancelPicture);
    let editor = shown.editor.as_ref().unwrap();
    assert!(!editor.wants_picture);
    assert!(format!("{:?}", editor.sections).contains("selected: \"Wavy\""));
}

#[test]
fn a_refused_change_tells_its_cause() {
    let _lease = lock_gui_runtime();
    let mut desktop = part_with_browser();
    ask(&mut desktop, Action::Create("Generic".into()));
    let shown = ask(&mut desktop, choose("no-field", "x"));
    assert!(shown.refusal.contains("no-field"), "{}", shown.refusal);
}

/// Delete was gray, and nothing told who has the appearance (#4429).
#[test]
fn the_browser_deletes_an_unused_appearance_and_tells_who_uses_another() {
    let _lease = lock_gui_runtime();
    let mut desktop = part_with_browser();
    let shown = ask(&mut desktop, Action::Create("Metal".into()));
    let id = shown.browser.as_ref().unwrap().selected.clone();
    ask(&mut desktop, Action::Assign(id.clone()));
    let shown = ask(&mut desktop, Action::Delete(id.clone()));
    assert_eq!(shown.refusal, "Default Metal is in use by Hull");
    let library = shown.browser.as_ref().unwrap().library[0].clone();
    let shown = ask(&mut desktop, Action::AddToDocument(library.id.clone()));
    let names = |shown: &GuiAppearanceWindows| {
        let rows = shown.browser.as_ref().unwrap().document.iter();
        rows.map(|row| row.id.clone()).collect::<Vec<_>>()
    };
    assert!(names(&shown).contains(&library.id), "{}", shown.refusal);
    ask(&mut desktop, Action::Edit(library.id.clone()));
    let shown = ask(&mut desktop, Action::Delete(library.id.clone()));
    assert!(shown.editor.is_none() && shown.refusal.is_empty());
    assert_eq!(names(&shown), [id]);
}

#[test]
fn an_assigned_appearance_belongs_to_the_part() {
    let _lease = lock_gui_runtime();
    let mut desktop = part_with_browser();
    let shown = ask(&mut desktop, Action::Create("Metal".into()));
    let id = shown.browser.as_ref().unwrap().selected.clone();
    let shown = ask(&mut desktop, Action::Assign(id.clone()));
    assert!(shown.refusal.is_empty(), "{}", shown.refusal);
    let document = desktop.workspace.active_document().unwrap();
    let assets = document.assets().unwrap();
    assert!(format!("{assets:?}").contains(&id));
}

#[test]
fn assigned_appearances_change_viewport_face_colors_with_face_precedence_and_undo_redo() {
    use oblikovati_api::wire::*;
    use serde_json::json;

    let _lease = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.172.0").unwrap();
    super::call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "CopperProbe"}),
    );
    let sk = super::call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}))["sketchIndex"]
        .clone();
    super::call_wire(
        &mut rt,
        METHOD_SKETCH_RECTANGLE,
        json!({"sketchIndex": sk, "width": "40 mm", "height": "30 mm"}),
    );
    super::call_wire(
        &mut rt,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketchIndex": sk, "distance": "20 mm"}}),
    );

    let scene_colors = |rt: &mut DesktopRuntime<MemoryDocumentFiles>| {
        let snap = rt.workspace.active_display_snapshot().unwrap().unwrap();
        let scene = crate::runtime::scene_upload::build_viewport_scene(&snap);
        let colors: Vec<[f32; 4]> = scene.triangles.iter().map(|t| t.color).collect();
        (snap, colors)
    };
    let (snap0, before_colors) = scene_colors(&mut rt);
    assert!(!before_colors.is_empty());
    let face_hex: String = snap0.faces[0]
        .face_key
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();

    // Assign copper to part -> all faces change color.
    super::call_wire(
        &mut rt,
        METHOD_MODEL_ASSIGN_APPEARANCE,
        json!({"scope": "part", "key": "", "appearanceId": "copper"}),
    );
    let (_, part_colors) = scene_colors(&mut rt);
    assert_ne!(
        part_colors, before_colors,
        "part appearance must change viewport colors"
    );

    // Assign gold to a single face -> face overrides part color.
    super::call_wire(
        &mut rt,
        METHOD_MODEL_ASSIGN_APPEARANCE,
        json!({"scope": "face", "key": face_hex, "appearanceId": "gold"}),
    );
    let (_, face_colors) = scene_colors(&mut rt);
    assert_ne!(
        face_colors, part_colors,
        "face appearance must override part color"
    );

    // Undo and redo restore and reapply the face override.
    super::call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(scene_colors(&mut rt).1, part_colors);
    super::call_wire(&mut rt, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(scene_colors(&mut rt).1, face_colors);
}

#[test]
fn a_new_name_keeps_the_open_edit_and_waits_for_its_changes() {
    let _lease = lock_gui_runtime();
    let mut desktop = part_with_browser();
    let shown = ask(&mut desktop, Action::Create("Metal".into()));
    let id = shown.browser.as_ref().unwrap().selected.clone();
    let rename = |name: &str| Action::Rename {
        id: id.clone(),
        name: name.into(),
    };
    let names = |shown: &GuiAppearanceWindows| {
        let rows = &shown.browser.as_ref().unwrap().document;
        rows.iter().map(|row| row.name.clone()).collect::<Vec<_>>()
    };
    let shown = ask(&mut desktop, rename("Hull Metal"));
    assert_eq!(names(&shown), ["Hull Metal"], "{}", shown.refusal);
    let editor = shown.editor.as_ref().expect("the open edit");
    assert_eq!(editor.information.name, "Hull Metal");
    let mut information = editor.information.clone();
    information.keywords = "sea".into();
    ask(&mut desktop, Action::SetInformation(information));
    let shown = ask(&mut desktop, rename("Deck Metal"));
    assert_eq!(shown.question, "Hull Metal");
    let shown = ask(&mut desktop, Action::AnswerSave(GuiSaveAnswer::Yes));
    assert_eq!(names(&shown), ["Deck Metal"]);
    let information = &shown.editor.as_ref().unwrap().information;
    assert_eq!(information.keywords, "sea");
}

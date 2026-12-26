// SPDX-License-Identifier: GPL-2.0-only
//! Recent files, the desktop programs, closed files, and drawing sheets (#4308).

use super::*;
use crate::runtime::desktop_open::DesktopOpener;
use oblikovati_api::wire::*;
use oblikovati_gui::{GuiDrawingSheetAction, GuiRecentAction, GuiShellAction, GuiTemplateKind};
use std::{
    path::Path,
    sync::{Arc, Mutex},
};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// Keeps the targets in place of a start of a program.
#[derive(Clone, Default)]
struct FakeOpener(Arc<Mutex<Vec<String>>>);

impl DesktopOpener for FakeOpener {
    fn open(&self, target: &str) -> Result<(), String> {
        self.0.lock().unwrap().push(target.to_owned());
        Ok(())
    }
}

fn runtime() -> Runtime {
    DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap()
}

fn save_as(rt: &mut Runtime, path: &str) -> u64 {
    let id = rt.workspace.active_document_id().unwrap().raw();
    call_wire(
        rt,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"document": id, "newFullDocumentName": path}),
    );
    rt.note_open_files();
    id
}

fn recent_paths(rt: &Runtime) -> Vec<String> {
    let rows = rt.build_frame_commands().recent_documents;
    rows.into_iter().map(|row| row.path).collect()
}

#[test]
fn a_saved_file_is_recent_and_the_options_file_keeps_it() {
    let _guard = lock_gui_runtime();
    let folder = tempfile::tempdir().unwrap();
    let options = folder.path().join("options.yaml");
    std::fs::write(&options, "sketch:\n  gridVisible: true\n").unwrap();
    let mut rt = runtime()
        .with_prompt_prefs_path(Some(options.clone()))
        .unwrap();
    rt.handle_shell_action(&GuiShellAction::NewPart);
    save_as(&mut rt, "/work/first.opd");
    save_as(&mut rt, "/work/second.opd");
    let [first, second] = ["/work/first.opd", "/work/second.opd"].map(kept_path);
    assert_eq!(recent_paths(&rt), [second.as_str(), &first]);
    let pin = GuiRecentAction::SetPinned {
        path: first.clone(),
        pinned: true,
    };
    rt.handle_shell_action(&GuiShellAction::Recent(pin));
    drop(rt);
    let mut rt = runtime()
        .with_prompt_prefs_path(Some(options.clone()))
        .unwrap();
    rt.handle_shell_action(&GuiShellAction::Recent(GuiRecentAction::ClearUnpinned));
    assert_eq!(recent_paths(&rt), [first.as_str()]);
    let remove = GuiRecentAction::Remove(first);
    rt.handle_shell_action(&GuiShellAction::Recent(remove));
    assert!(recent_paths(&rt).is_empty());
    let kept = std::fs::read_to_string(options).unwrap();
    assert!(kept.contains("gridVisible"), "{kept}");
}

#[test]
fn a_damaged_recent_list_is_an_error_that_names_the_file() {
    let _guard = lock_gui_runtime();
    let folder = tempfile::tempdir().unwrap();
    let options = folder.path().join("options.yaml");
    std::fs::write(&options, "recent_documents: 7\n").unwrap();
    let cause = runtime().with_prompt_prefs_path(Some(options)).err();
    let cause = cause.expect("a number is not a list");
    assert!(
        cause.contains("options.yaml") && cause.contains("recent_documents"),
        "{cause}"
    );
}

#[test]
fn a_folder_and_a_web_page_open_with_the_desktop() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let opener = FakeOpener::default();
    rt.frame.opener = Box::new(opener.clone());
    rt.handle_shell_action(&GuiShellAction::NewPart);
    let id = rt.workspace.active_document_id().unwrap().raw();
    rt.handle_shell_action(&GuiShellAction::OpenDocumentFolder(id));
    assert!(
        rt.status_message().contains("saved in a folder"),
        "{}",
        rt.status_message()
    );
    save_as(&mut rt, "/work/first.opd");
    rt.handle_shell_action(&GuiShellAction::OpenDocumentFolder(id));
    let page = "https://example.com";
    rt.handle_shell_action(&GuiShellAction::OpenTeamWebInBrowser(page));
    assert_eq!(
        *opener.0.lock().unwrap(),
        [kept_path("/work").as_str(), page]
    );
}

#[test]
fn the_open_dialog_gets_an_answer_for_a_file_without_a_picture() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let path = "/missing/part.opd";
    rt.handle_shell_action(&GuiShellAction::InspectFile(path.into()));
    let shown = rt.build_frame_commands().inspected_file.unwrap();
    assert_eq!(Path::new(&shown.path), Path::new(path));
    assert!(shown.picture.is_none() && shown.properties.is_empty());
}

fn runtime_with_drawing() -> (Runtime, u64) {
    let mut rt = runtime();
    let template = oblikovati_gui::GuiDocumentTemplate {
        kind: GuiTemplateKind::Drawing,
        ..Default::default()
    };
    rt.handle_shell_action(&GuiShellAction::CreateDocument(template));
    let id = rt.workspace.active_document_id().unwrap().raw();
    (rt, id)
}

fn sheets(rt: &mut Runtime, drawing: u64) -> (Vec<String>, usize) {
    rt.refresh_document_projection();
    let commands = rt.build_frame_commands();
    let shown = &commands.drawing_documents[&drawing];
    let names = shown.sheets().iter().map(|sheet| sheet.name.clone());
    (names.collect(), shown.active_sheet())
}

#[test]
fn the_browser_shows_the_real_sheets_and_changes_the_active_one() {
    let _guard = lock_gui_runtime();
    let (mut rt, drawing) = runtime_with_drawing();
    let (first, _) = sheets(&mut rt, drawing);
    assert_eq!(first.len(), 1);
    call_wire(
        &mut rt,
        METHOD_DRAWING_ADD_SHEET,
        json!({"name": "Details", "size": "a2"}),
    );
    let run = |rt: &mut Runtime, action| {
        rt.handle_shell_action(&GuiShellAction::DrawingSheet(action));
        sheets(rt, drawing)
    };
    let sheet = |sheet_index| GuiDrawingSheetAction::Activate {
        drawing,
        sheet_index,
    };
    assert_eq!(run(&mut rt, sheet(0)).1, 0);
    let (names, active) = run(&mut rt, GuiDrawingSheetAction::NextSheet { drawing });
    assert_eq!((names[1].as_str(), active), ("Details", 1));
    run(&mut rt, GuiDrawingSheetAction::NextSheet { drawing });
    assert!(rt.status_message().contains("one of 2 sheets"));
    let previous = GuiDrawingSheetAction::PreviousSheet { drawing };
    assert_eq!(run(&mut rt, previous).1, 0);
    let delete = GuiDrawingSheetAction::DeleteSheet {
        drawing,
        sheet_index: 1,
    };
    assert_eq!(run(&mut rt, delete).0, first);
    run(&mut rt, GuiDrawingSheetAction::PasteSheet { drawing });
    assert!(rt.status_message().contains("expected a copied sheet"));
    let sheet_index = 0;
    let copy = GuiDrawingSheetAction::CopySheet {
        drawing,
        sheet_index,
    };
    run(&mut rt, copy);
    let (pasted, active) = run(&mut rt, GuiDrawingSheetAction::PasteSheet { drawing });
    assert_eq!((pasted.len(), active), (2, 0));
    assert!(pasted[1].starts_with("Copy of"), "{pasted:?}");
    rt.start_command("Edit.Undo").unwrap();
    assert_eq!(sheets(&mut rt, drawing).0, first);
}

fn active_size(rt: &mut Runtime) -> serde_json::Value {
    let listed = call_wire(rt, METHOD_DRAWING_LIST_SHEETS, json!({}));
    let sheets = listed["sheets"].as_array().unwrap().iter();
    let sheet = sheets.clone().find(|sheet| sheet["active"] == true);
    let sheet = sheet.expect("an active sheet");
    json!([sheet["size"], sheet["orientation"]])
}

/// Ctrl+Page Down and Ctrl+Page Up change the sheet, and New Sheet has the paper of the active
/// sheet or that of a sheet format (#4434).
#[test]
fn the_keyboard_changes_the_sheet_and_new_sheet_copies_the_paper() {
    let _guard = lock_gui_runtime();
    let (mut rt, drawing) = runtime_with_drawing();
    let size = json!({"name": "Shop", "size": "a4", "orientation": "portrait"});
    call_wire(&mut rt, METHOD_DRAWING_DEFINE_SHEET_FORMAT, size);
    let format = Some("Shop".to_owned());
    let add = GuiDrawingSheetAction::NewSheet { drawing, format };
    rt.handle_shell_action(&GuiShellAction::DrawingSheet(add));
    assert_eq!(active_size(&mut rt), json!(["a4", "portrait"]));
    rt.start_command("Drawing.NewSheet").unwrap();
    assert_eq!(active_size(&mut rt), json!(["a4", "portrait"]));
    rt.start_command("Edit.Undo").unwrap();
    assert_eq!(sheets(&mut rt, drawing).0.len(), 2);
    rt.start_command("Edit.Redo").unwrap();
    assert_eq!(sheets(&mut rt, drawing).1, 2);

    let mut press = |key| {
        let modifiers = ViewportModifiers {
            control: true,
            ..Default::default()
        };
        rt.route_physical_key(key, modifiers, true);
        sheets(&mut rt, drawing).1
    };
    use ViewportPhysicalKey as Key;
    assert_eq!([press(Key::PageUp), press(Key::PageDown)], [1, 2]);
}

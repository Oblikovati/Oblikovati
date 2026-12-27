// SPDX-License-Identifier: GPL-2.0-only
//! The keymap of the API is the keymap that the keyboard and the Command Window obey (#4422).

use oblikovati_api::{client::Client, wire::*};
use oblikovati_command_core::ShortcutChord;
use oblikovati_foundation::{DocumentKind, SystemGuidSource};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};

type Files = MemoryDocumentFiles;

fn with_client<T>(
    ws: &mut Workspace<Files>,
    run: impl FnOnce(&Client<&WorkspaceHost<'_, Files>>) -> T,
) -> T {
    let mut guids = SystemGuidSource;
    let host = WorkspaceHost::new(ws, &mut guids, "0.1.0");
    run(&Client::new(&host))
}

fn add_part(ws: &mut Workspace<Files>) {
    ws.create_document(DocumentKind::Part, "Part1", "0.1.0", &mut SystemGuidSource)
        .expect("a new part");
}

fn set_chord(ws: &mut Workspace<Files>, action: &str, chord: &str) -> Result<(), String> {
    let args = SetChordArgs {
        action_id: action.into(),
        chord: chord.into(),
    };
    with_client(ws, |client| client.keymap().set_chord(&args).map(|_| ()))
        .map_err(|cause| cause.to_string())
}

#[test]
fn a_chord_of_the_api_changes_the_key_that_the_window_obeys() {
    let mut ws = Workspace::new(Files::default());
    set_chord(&mut ws, "edit.undo", "Ctrl+U").unwrap();
    let undo = ws.router().effective_chord("Edit.Undo");
    assert_eq!(undo, ShortcutChord::parse("Ctrl+U").ok());
    with_client(&mut ws, |client| client.keymap().reset_all().map(|_| ())).unwrap();
    let undo = ws.router().effective_chord("Edit.Undo");
    assert_eq!(undo, ShortcutChord::parse("Ctrl+Z").ok());
}

#[test]
fn a_refused_chord_changes_neither_the_list_nor_the_key() {
    let mut ws = Workspace::new(Files::default());
    let refused = set_chord(&mut ws, "edit.undo", "Ctrl+S").unwrap_err();
    assert!(refused.contains("file.save"), "{refused}");
    let undo = ws.router().effective_chord("Edit.Undo");
    assert_eq!(undo, ShortcutChord::parse("Ctrl+Z").ok());
    assert_eq!(ws.keymap().export(), KeymapExport::default());
}

/// The registration stopped at the first operation that the router had already, without a message.
#[test]
fn each_sketch_tool_has_an_entry_and_its_default_chord() {
    let ws = Workspace::new(Files::default());
    let rows = ws.keymap().catalog();
    let chord = |id: &str| {
        let row = rows.iter().find(|row| row.action_id == id);
        row.unwrap_or_else(|| panic!("no action {id}"))
            .chord
            .clone()
    };
    assert_eq!(chord("Sketch.Line"), "Shift+L");
    assert_eq!(chord("Sketch.Circle"), "Shift+C");
    assert_eq!(chord("Sketch.Arc"), "Shift+A");
    assert_eq!(chord("Sketch.Rectangle"), "");
    assert_eq!(chord("Sketch3D.Line"), "");
}

#[test]
fn an_alias_of_the_user_starts_the_command() {
    let mut ws = Workspace::new(Files::default());
    let args = SetAliasArgs {
        action_id: "Create.Extrude".into(),
        alias: "PULL".into(),
    };
    with_client(&mut ws, |client| {
        client.keymap().set_alias(&args).map(|_| ())
    })
    .unwrap();
    add_part(&mut ws);
    assert_eq!(ws.submit_command_line("pull").error, "");
    assert_eq!(
        ws.repl().active_tool().unwrap().command_id(),
        "Create.Extrude"
    );
    // A word that a tool gets is not a command.
    assert_eq!(ws.expand_alias("pull").unwrap(), "pull");
}

#[test]
fn a_default_alias_is_refused_by_name_while_the_default_aliases_are_off() {
    let mut ws = Workspace::new(Files::default());
    add_part(&mut ws);
    ws.change_keymap(|keymap| {
        keymap.enable_default_aliases(false);
        Ok(())
    })
    .unwrap();
    let refused = ws.submit_command_line("EXT").error;
    assert!(refused.contains("expected \"EXTRUDE\""), "{refused}");
    assert_eq!(ws.submit_command_line("EXTRUDE").error, "");
}

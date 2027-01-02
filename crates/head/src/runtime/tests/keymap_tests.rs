// SPDX-License-Identifier: GPL-2.0-only
//! The keys and the Command Window obey the keymap of the API and of both Customize windows (#4422).

use super::*;
use oblikovati_api::wire::*;
use oblikovati_command_core::{KeymapPreferences, ShortcutChord};
use oblikovati_gui::{GuiCommandState, GuiShellAction};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn part_with_a_parameter() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let part = json!({"type": "part", "name": "Keys"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    let parameter = json!({"name": "width", "expression": "10 mm"});
    call_wire(&mut rt, METHOD_PARAMETERS_ADD, parameter);
    rt
}

fn has_parameter(rt: &mut Runtime) -> bool {
    let list = call_wire(rt, METHOD_PARAMETERS_LIST, json!({}));
    list.to_string().contains("width")
}

fn press(rt: &mut Runtime, key: ViewportPhysicalKey, modifiers: ViewportModifiers) {
    rt.route_physical_key(key, modifiers, true);
}

fn ctrl() -> ViewportModifiers {
    ViewportModifiers {
        control: true,
        ..Default::default()
    }
}

fn shift() -> ViewportModifiers {
    ViewportModifiers {
        shift: true,
        ..Default::default()
    }
}

#[test]
fn a_chord_of_the_api_runs_the_command_and_the_old_key_does_nothing() {
    let _guard = lock_gui_runtime();
    let mut rt = part_with_a_parameter();
    let chord = json!({"actionId": "edit.undo", "chord": "Ctrl+U"});
    call_wire(&mut rt, METHOD_KEYMAP_SET_CHORD, chord);
    press(&mut rt, ViewportPhysicalKey::Z, ctrl());
    assert!(has_parameter(&mut rt));
    press(&mut rt, ViewportPhysicalKey::U, ctrl());
    assert!(!has_parameter(&mut rt));
}

#[test]
fn the_customize_window_gets_the_keymap_and_changes_the_keys() {
    let _guard = lock_gui_runtime();
    let mut rt = part_with_a_parameter();
    let mut commands = GuiCommandState::default();
    rt.apply_preferences(&mut commands);
    let shown = commands.keymap.expect("the window shows the keymap");
    let mut draft = shown.as_ref().clone();
    draft.set_chord("edit.undo", "Ctrl+U").unwrap();
    draft.enable_default_aliases(false);
    rt.handle_shell_action(&GuiShellAction::SetKeymap(draft.preferences()));
    assert_eq!(rt.workspace().keymap().preferences(), draft.preferences());
    press(&mut rt, ViewportPhysicalKey::U, ctrl());
    assert!(!has_parameter(&mut rt));
    let mut wrong = KeymapPreferences::default();
    wrong.delta.chords = Some([("edit.undo".into(), "U".into())].into());
    rt.handle_shell_action(&GuiShellAction::SetKeymap(wrong));
    assert!(rt.status_message().contains('U'), "{}", rt.status_message());
    assert_eq!(rt.workspace().keymap().preferences(), draft.preferences());
}

#[test]
fn a_chord_of_the_other_customize_window_is_in_the_list_of_the_api() {
    let _guard = lock_gui_runtime();
    let mut rt = part_with_a_parameter();
    rt.handle_gui_event(&DeclarativeGuiEvent::RebindOperation {
        operation_id: "Edit.Undo".into(),
        chord: ShortcutChord::parse("Ctrl+U").ok(),
    });
    let list = call_wire(&mut rt, METHOD_KEYMAP_LIST, json!({}));
    assert_eq!(list["bindings"][0]["actionId"], "edit.undo");
    assert_eq!(list["bindings"][0]["chord"], "Ctrl+U");
}

#[test]
fn a_sketch_key_starts_its_tool_only_in_a_sketch() {
    let _guard = lock_gui_runtime();
    let mut rt = part_with_a_parameter();
    press(&mut rt, ViewportPhysicalKey::C, shift());
    assert!(rt.workspace().repl().active_tool().is_none());
    rt.start_sketch_on_plane("XY").unwrap();
    press(&mut rt, ViewportPhysicalKey::C, shift());
    let tool = rt
        .workspace()
        .repl()
        .active_tool()
        .map(|tool| tool.command_id());
    assert_eq!(tool, Some("Sketch.Circle"));
}

#[test]
fn an_alias_starts_a_command_that_has_only_a_key() {
    let _guard = lock_gui_runtime();
    let mut rt = part_with_a_parameter();
    rt.start_sketch_on_plane("XY").unwrap();
    let shown = |rt: &Runtime| rt.workspace().sketch_marks_shown()[0];
    let before = shown(&rt);
    let alias = json!({"actionId": "Sketch.ShowAllConstraints", "alias": "MARKS"});
    call_wire(&mut rt, METHOD_KEYMAP_SET_ALIAS, alias);
    assert_eq!(rt.submit_repl_line("marks").error, "");
    assert_ne!(shown(&rt), before);
}

#[test]
fn the_new_document_key_opens_the_template_chooser() {
    let _guard = lock_gui_runtime();
    let mut rt = part_with_a_parameter();
    let count = |rt: &Runtime| rt.workspace().documents().len();
    let before = count(&rt);
    press(&mut rt, ViewportPhysicalKey::N, ctrl());
    assert_eq!(
        count(&rt),
        before,
        "Ctrl+N should open the template chooser instead of creating a part immediately"
    );
    assert_eq!(rt.status_message(), "New document");
}

/// "1 5" became "15", and "1.5" too, when the hand was faster than the Command Window (#4405).
#[test]
fn a_fast_line_keeps_its_spaces_and_signs() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_a_parameter();
    use ViewportPhysicalKey as Key;
    let plain = ViewportModifiers::default();
    assert!(!rt.route_physical_key(Key::Space, plain, true));
    assert_eq!(
        rt.shell().command_window().input(),
        "",
        "a space starts no line"
    );
    for key in [
        Key::Alpha1,
        Key::Space,
        Key::Minus,
        Key::Alpha5,
        Key::Period,
        Key::Alpha2,
    ] {
        rt.route_physical_key(key, plain, true);
    }
    assert_eq!(rt.shell().command_window().input(), "1 -5.2");
}

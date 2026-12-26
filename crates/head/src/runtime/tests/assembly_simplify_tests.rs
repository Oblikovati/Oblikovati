// SPDX-License-Identifier: GPL-2.0-only
//! The user makes a simplified part from an assembly with the window and with clicks (#4433).

use super::{
    assembly_panel_picks_tests::{FIRST, Runtime},
    author_extruded_part, call_wire,
    component_copies_tests::{over_two_files, save},
    kept_path,
    part_panel_picks_tests::{frame, pixel_at},
};
use oblikovati_api::wire::*;
use oblikovati_gui::{
    GuiEnvelopeScope, GuiShellAction, GuiSimplifyAction, GuiSimplifyDraft, GuiSimplifyPreset,
    GuiSimplifyWindow,
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::path::Path;

/// Each box is 2 by 1 by 0.5 cm.
const BOX: f64 = 1.0;

fn started() -> Runtime {
    let mut rt = over_two_files();
    rt.start_command("Assembly.Simplify").unwrap();
    frame(&mut rt);
    rt
}

fn shown(rt: &mut Runtime) -> GuiSimplifyWindow {
    let window = rt.build_frame_commands().simplify_window;
    window.unwrap_or_else(|| panic!("no window: {}", rt.status_message()))
}

fn ask(rt: &mut Runtime, action: GuiSimplifyAction) {
    rt.handle_shell_action(&GuiShellAction::SimplifyAssembly(action));
    frame(rt);
}

fn change(rt: &mut Runtime, edit: impl FnOnce(&mut GuiSimplifyDraft)) {
    let mut draft = shown(rt).draft;
    edit(&mut draft);
    ask(rt, GuiSimplifyAction::Change(Box::new(draft)));
}

fn faces_in_view(rt: &mut Runtime) -> usize {
    let snapshot = rt.workspace_mut().active_display_snapshot().unwrap();
    snapshot.unwrap().faces.len()
}

/// The bodies of the active part, and their volume in cubic centimeters.
fn result(rt: &mut Runtime) -> (usize, f64) {
    let id = rt.workspace().active_document_id().unwrap();
    let part = rt.workspace_mut().evaluate_part(id).unwrap();
    let volumes = part.all_body_volumes().unwrap();
    (
        volumes.len(),
        volumes.iter().map(|(_, _, volume)| volume).sum(),
    )
}

fn assert_result(rt: &mut Runtime, bodies: usize, volume: f64) {
    let found = result(rt);
    let status = rt.status_message().to_owned();
    assert_eq!(found.0, bodies, "{status}");
    assert!((found.1 - volume).abs() < 1e-6, "{found:?}: {status}");
}

#[test]
fn an_assembly_without_a_file_gives_a_message() {
    let _lease = crate::test_context::acquire();
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "assembly", "name": "New"}),
    );
    rt.start_command("Assembly.Simplify").unwrap();
    let commands = rt.build_frame_commands();
    assert!(commands.simplify_needs_file && commands.simplify_window.is_none());
    ask(&mut rt, GuiSimplifyAction::CloseMessage);
    assert!(!rt.build_frame_commands().simplify_needs_file);
}

#[test]
fn the_defaults_make_a_part_with_a_body_for_each_component() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    assert_eq!(shown(&mut rt).draft.preset, GuiSimplifyPreset::Moderate);
    assert_eq!(rt.status_message(), "Select parts to exclude");
    ask(&mut rt, GuiSimplifyAction::Accept);
    assert_result(&mut rt, 2, 2.0 * BOX);
    let center = {
        let id = rt.workspace().active_document_id().unwrap();
        rt.workspace_mut()
            .evaluate_part(id)
            .unwrap()
            .bounds_center()
            .unwrap()
    };
    assert!((center[0] - 2.25).abs() < 1e-6, "{center:?}");
    let features: Value = call_wire(&mut rt, METHOD_MODEL_TREE, json!({}));
    assert!(
        features.to_string().contains("Pair.oad: Box:1"),
        "{features}"
    );
}

#[test]
fn the_first_save_writes_the_file_of_the_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    ask(&mut rt, GuiSimplifyAction::Accept);
    let file = kept_path("/work/Pair_Simplified.opd");
    let file = Path::new(&file);
    assert!(!rt.workspace_mut().has_file(file).unwrap());
    rt.handle_shell_action(&GuiShellAction::Save);
    assert!(
        rt.workspace_mut().has_file(file).unwrap(),
        "{}",
        rt.status_message()
    );
    let id = rt.workspace().active_document_id().unwrap();
    assert_eq!(rt.workspace().document(id).unwrap().path(), Some(file));
}

#[test]
fn a_size_excludes_parts_and_takes_them_out_of_the_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    let all = faces_in_view(&mut rt);
    change(&mut rt, |draft| draft.by_size = true);
    let window = shown(&mut rt);
    assert_eq!(
        (window.excluded, window.total, window.can_accept),
        (2, 2, false)
    );
    assert_eq!(faces_in_view(&mut rt), 0);
    change(&mut rt, |draft| draft.max_diagonal = "10 mm".into());
    assert_eq!((shown(&mut rt).excluded, faces_in_view(&mut rt)), (0, all));
    change(&mut rt, |draft| draft.max_diagonal = "wide".into());
    let refusal = shown(&mut rt).refusal;
    assert!(refusal.starts_with("Max. Diagonal"), "{refusal}");
}

#[test]
fn a_click_excludes_a_part_and_a_second_click_takes_it_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    change(&mut rt, |draft| draft.picks_parts = true);
    let pixel = pixel_at(&rt, FIRST);
    assert!(rt.takes_simplify_items());
    rt.pick_simplify_item(pixel);
    assert_eq!(shown(&mut rt).excluded, 1);
    let status = "Select parts to exclude. 1 parts excluded. 1 included.";
    assert_eq!(rt.status_message(), status);
    rt.pick_simplify_item(pixel);
    assert_eq!(shown(&mut rt).excluded, 0);
    rt.pick_simplify_item(pixel);
    ask(&mut rt, GuiSimplifyAction::Accept);
    assert_result(&mut rt, 1, BOX);
}

#[test]
fn one_envelope_goes_around_the_assembly() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    change(&mut rt, |draft| draft.envelope = GuiEnvelopeScope::All);
    let window = shown(&mut rt);
    let sizes: Vec<_> = window
        .envelope_sizes
        .iter()
        .map(|(_, size)| size.as_str())
        .collect();
    assert_eq!(
        sizes,
        ["45.000 mm", "10.000 mm", "5.000 mm", "2250.000 mm^3"]
    );
    let lines = rt.build_frame_commands().gizmo_lines;
    assert!(lines.iter().any(|(_, _, label)| label == "45.000 mm"));
    ask(&mut rt, GuiSimplifyAction::Accept);
    assert_result(&mut rt, 1, 4.5 * 1.0 * 0.5);
}

#[test]
fn an_envelope_goes_around_each_component() {
    let _lease = crate::test_context::acquire();
    for scope in [GuiEnvelopeScope::Top, GuiEnvelopeScope::Parts] {
        let mut rt = started();
        change(&mut rt, |draft| draft.envelope = scope);
        assert!(shown(&mut rt).envelope_sizes.is_empty());
        ask(&mut rt, GuiSimplifyAction::Accept);
        assert_result(&mut rt, 2, 2.0 * BOX);
    }
}

#[test]
fn cancel_shows_the_parts_and_keeps_the_open_sections() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    let all = faces_in_view(&mut rt);
    change(&mut rt, |draft| {
        draft.sections = [true; 6];
        draft.apply(GuiSimplifyPreset::Least);
    });
    assert_eq!(faces_in_view(&mut rt), 0);
    ask(&mut rt, GuiSimplifyAction::Close);
    assert_eq!(faces_in_view(&mut rt), all);
    rt.start_command("Assembly.Simplify").unwrap();
    let draft = shown(&mut rt).draft;
    assert_eq!(
        (draft.preset, draft.sections),
        (GuiSimplifyPreset::Moderate, [true; 6])
    );
    rt.escape_active_interaction();
    assert!(rt.build_frame_commands().simplify_window.is_none());
}

#[test]
fn a_file_that_exists_is_not_replaced_and_leaves_no_new_part() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    ask(&mut rt, GuiSimplifyAction::Close);
    author_extruded_part(&mut rt, "Other", "5 mm");
    save(&mut rt, "/work/Pair_Simplified.opd");
    let assembly = rt.workspace().documents().values();
    let assembly = assembly
        .filter(|it| it.as_assembly().is_some())
        .map(|it| it.id())
        .next();
    rt.workspace_mut()
        .set_active_document(assembly.unwrap())
        .unwrap();
    let open = rt.workspace().documents().len();
    rt.start_command("Assembly.Simplify").unwrap();
    ask(&mut rt, GuiSimplifyAction::Accept);
    assert!(
        rt.status_message().contains("this file exists"),
        "{}",
        rt.status_message()
    );
    assert_eq!(rt.workspace().documents().len(), open);
    assert!(rt.build_frame_commands().simplify_window.is_some());
}

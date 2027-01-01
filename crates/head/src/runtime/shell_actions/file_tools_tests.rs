// SPDX-License-Identifier: GPL-2.0-only
//! Numbered saves, checkpoints and exports on the live runtime (#4405).
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{change, frame, runtime_over_box};
use oblikovati_gui::{
    DeclarativeGuiEvent, OPEN_CHECKPOINT_TITLE, PropertyPanelEvent, notice_command,
};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

const SCENE: &str = "/work/hood_v01.opd";

fn press_ok(rt: &mut Runtime) {
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(rt);
}

fn type_in(rt: &mut Runtime, field: &str, text: &str) {
    change(rt, field, PanelValue::Text(text.into()));
}

fn press(rt: &mut Runtime, button: &str) {
    change(rt, button, PanelValue::Toggle(true));
}

/// A saved part with a box, and a settings folder for its checkpoints.
fn saved_box() -> Runtime {
    let mut rt = runtime_over_box();
    rt.frame.prompt_prefs_path = Some("/profile/options.yaml".into());
    let id = rt.workspace.active_document_id().unwrap();
    let saved = rt
        .workspace
        .save_document_as(id, SCENE.as_ref(), &rt.version, &mut rt.guids);
    saved.expect("the part is saved");
    rt
}

fn pick_box(rt: &mut Runtime) {
    let body = rt.listed_bodies().unwrap().remove(0);
    rt.show_selected_item(format!("body:{}", body.key));
}

fn written(rt: &mut Runtime, path: &str) -> Vec<u8> {
    let bytes = rt.workspace.files_mut().get(path);
    bytes.unwrap_or_else(|| panic!("{path}: {}", rt.status_message()))
}

fn labels(rt: &Runtime) -> Vec<String> {
    let panel = rt.shell.property_panel().active_spec().expect("a panel");
    let controls = panel.sections[0].controls.iter();
    controls.map(|control| control.id().to_owned()).collect()
}

#[test]
fn increment_and_save_writes_the_next_version() {
    let _lease = crate::test_context::acquire();
    let mut rt = saved_box();
    rt.start_command(SAVE_NEXT).unwrap();
    written(&mut rt, "/work/hood_v02.opd");
    assert!(
        rt.status_message().contains("hood_v02"),
        "{}",
        rt.status_message()
    );
}

#[test]
fn an_unsaved_document_goes_to_save_as() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command(SAVE_NEXT).unwrap();
    assert!(
        rt.status_message().contains("Save As"),
        "{}",
        rt.status_message()
    );
}

#[test]
fn a_checkpoint_brings_the_part_back_after_a_question() {
    let _lease = crate::test_context::acquire();
    let mut rt = saved_box();
    rt.start_command(checkpoints::COMMAND).unwrap();
    type_in(&mut rt, "Name", "Start");
    press(&mut rt, "Save a Checkpoint");
    assert!(labels(&rt).contains(&"Checkpoints".into()));
    let features = rt.feature_order().len();
    rt.start_command("Edit.DeleteModel.Confirm").unwrap();
    assert!(rt.listed_bodies().unwrap().is_empty());
    rt.start_command(checkpoints::COMMAND).unwrap();
    press(&mut rt, "Open Selected");
    assert!(
        rt.listed_bodies().unwrap().is_empty(),
        "the question is open"
    );
    rt.start_command(notice_command(OPEN_CHECKPOINT_TITLE).unwrap())
        .unwrap();
    frame(&mut rt);
    assert_eq!(
        rt.feature_order().len(),
        features,
        "{}",
        rt.status_message()
    );
    assert_eq!(rt.listed_bodies().unwrap().len(), 1);
    assert_eq!(
        rt.workspace.documents().len(),
        1,
        "the checkpoint replaces the document"
    );
}

#[test]
fn a_bad_checkpoint_name_or_limit_keeps_the_panel_open() {
    let _lease = crate::test_context::acquire();
    let mut rt = saved_box();
    // OK writes the last values of the panel next to the options.
    let folder = tempfile::tempdir().expect("a folder");
    rt.frame.prompt_prefs_path = Some(folder.path().join("options.yaml"));
    rt.start_command(checkpoints::COMMAND).unwrap();
    type_in(&mut rt, "Name", "../out");
    press_ok(&mut rt);
    assert!(rt.file_panel_is_open(), "{}", rt.status_message());
    assert!(
        rt.status_message().contains("file name"),
        "{}",
        rt.status_message()
    );
    type_in(&mut rt, "Max File before Overwrite", "0");
    press_ok(&mut rt);
    assert!(rt.file_panel_is_open() && rt.status_message().contains("1 to 1000"));
}

#[test]
fn an_export_needs_a_picked_object() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    for command in [exports::ACTIVE, exports::PROTOTYPE, exports::CONTOURS] {
        let refusal = rt.start_command(command).unwrap_err();
        assert!(
            refusal.contains("select the objects"),
            "{command}: {refusal}"
        );
    }
}

#[test]
fn the_format_decides_the_options_and_the_ending() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    pick_box(&mut rt);
    rt.start_command(exports::ACTIVE).unwrap();
    assert!(labels(&rt).contains(&"Keep Topology".into()));
    type_in(&mut rt, FILE_NAME, "/work/box");
    change(&mut rt, "Format", PanelValue::Choice("STL".into()));
    assert!(labels(&rt).contains(&"Tessellation Tolerance".into()));
    assert!(!labels(&rt).contains(&"Keep Topology".into()));
    press_ok(&mut rt);
    assert_eq!(written(&mut rt, "/work/box.stl").len(), 84 + 12 * 50);
}

#[test]
fn a_closed_box_becomes_a_prototype_and_contours() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    pick_box(&mut rt);
    rt.start_command(exports::PROTOTYPE).unwrap();
    type_in(&mut rt, FILE_NAME, "/work/box.stl");
    press_ok(&mut rt);
    written(&mut rt, "/work/box.stl");
    rt.start_command(exports::CONTOURS).unwrap();
    type_in(&mut rt, FILE_NAME, "/work/box.slc");
    type_in(&mut rt, "Thickness", "20 mm");
    press_ok(&mut rt);
    assert!(rt.file_panel_is_open(), "the thickness is too large");
    type_in(&mut rt, "Thickness", "0.5 mm");
    press_ok(&mut rt);
    assert!(written(&mut rt, "/work/box.slc").starts_with(b"-SLCVER 2.0"));
    assert!(
        rt.status_message().contains("slices"),
        "{}",
        rt.status_message()
    );
}

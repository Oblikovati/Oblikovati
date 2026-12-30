// SPDX-License-Identifier: GPL-2.0-only
//! A drawing layout asks for its component, and the new drawing shows that component (#4429).

use crate::runtime::tests::{
    call_wire, kept_path, sheet_view_tests::block_drawing, sketch_tool_input_tests::Runtime,
};
use oblikovati_api::wire::*;
use oblikovati_foundation::ApplicationPrompt;
use oblikovati_gui::{
    GuiLayoutAnswer, GuiProjectTemplate, GuiSheetNotice, GuiShellAction, GuiTemplateFolder,
    GuiTemplateKind,
};
use serde_json::json;

const LAYOUT: &str = "/layout.odd";

fn layout() -> GuiProjectTemplate {
    GuiProjectTemplate {
        path: LAYOUT.into(),
        title: "Layout".into(),
        folder: GuiTemplateFolder::Root,
        kind: GuiTemplateKind::Drawing,
        length_unit: "mm",
        size: 1,
        material: None,
        sheet_preview: None,
    }
}

/// The file of a drawing of `block.opd` is the layout, and a different part is in front.
fn part_in_front_of_a_layout() -> Runtime {
    let (mut rt, [_, drawing]) = block_drawing();
    let file = json!({"newFullDocumentName": LAYOUT});
    call_wire(&mut rt, METHOD_DOCUMENTS_SAVE_AS, file);
    let closed = json!({"id": drawing, "force": true});
    call_wire(&mut rt, METHOD_DOCUMENTS_CLOSE, closed);
    let part = json!({"type": "part", "name": "Plate"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    let file = json!({"newFullDocumentName": "/plate.opd"});
    call_wire(&mut rt, METHOD_DOCUMENTS_SAVE_AS, file);
    rt
}

fn shown(rt: &Runtime) -> Option<String> {
    rt.build_frame_commands().layout_component
}

fn answer(rt: &mut Runtime, answer: GuiLayoutAnswer) {
    rt.handle_shell_action(&GuiShellAction::LayoutComponent(answer));
}

fn model_of_front(rt: &Runtime) -> Option<String> {
    let drawing = rt.workspace().active_document()?.as_drawing()?;
    Some(drawing.document().model_reference().to_owned())
}

#[test]
fn a_layout_proposes_the_part_in_front_and_cancel_makes_no_drawing() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_in_front_of_a_layout();
    let count = rt.workspace().documents().len();
    rt.handle_shell_action(&GuiShellAction::ChooseLayoutComponent(layout()));
    assert_eq!(shown(&rt), Some(kept_path("/plate.opd")));
    answer(&mut rt, GuiLayoutAnswer::Cancel);
    assert_eq!(shown(&rt), None);
    assert_eq!(rt.workspace().documents().len(), count);
}

#[test]
fn the_drawing_of_a_layout_has_the_accepted_component() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_in_front_of_a_layout();
    rt.handle_shell_action(&GuiShellAction::ChooseLayoutComponent(layout()));
    answer(&mut rt, GuiLayoutAnswer::Accept);
    let model = model_of_front(&rt);
    assert_eq!(
        model,
        Some(kept_path("/plate.opd")),
        "{}",
        rt.status_message()
    );
}

#[test]
fn browse_replaces_the_component_only_with_a_selected_file() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_in_front_of_a_layout();
    rt.handle_shell_action(&GuiShellAction::ChooseLayoutComponent(layout()));
    answer(&mut rt, GuiLayoutAnswer::Browse);
    assert!(rt.build_frame_commands().chooses_model_file);
    rt.handle_shell_action(&GuiShellAction::CancelModelFile);
    assert_eq!(shown(&rt), Some(kept_path("/plate.opd")));
    answer(&mut rt, GuiLayoutAnswer::Browse);
    let block = kept_path("/block.opd");
    let chosen = OpenDocumentArgs {
        full_document_name: block.clone(),
        ..Default::default()
    };
    rt.handle_shell_action(&GuiShellAction::OpenDocument(chosen));
    assert_eq!(shown(&rt).as_ref(), Some(&block));
    assert!(!rt.build_frame_commands().chooses_model_file);
    answer(&mut rt, GuiLayoutAnswer::Accept);
    assert_eq!(model_of_front(&rt), Some(block), "{}", rt.status_message());
    let views = call_wire(&mut rt, METHOD_DRAWING_VIEWS_LIST, json!({}));
    assert_eq!(views["views"].as_array().map(Vec::len), Some(1));
}

#[test]
fn a_component_that_cannot_open_keeps_the_question() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_in_front_of_a_layout();
    rt.handle_shell_action(&GuiShellAction::ChooseLayoutComponent(layout()));
    assert!(rt.give_layout_file("/missing.opd"));
    answer(&mut rt, GuiLayoutAnswer::Accept);
    assert_eq!(shown(&rt).as_deref(), Some("/missing.opd"));
    assert_eq!(model_of_front(&rt), None);
}

/// The part in front has a parameter that changed after its last result.
fn wait_for_update(rt: &mut Runtime) {
    let width = json!({"name": "width", "expression": "10 mm"});
    call_wire(rt, METHOD_PARAMETERS_ADD, width);
    rt.step_frame([1024, 640], [1.0, 1.0], 1.0 / 60.0).unwrap();
    rt.workspace.set_immediate_update(false);
    let wider = json!({"name": "width", "expression": "20 mm"});
    call_wire(rt, METHOD_PARAMETERS_SET, wider);
}

#[test]
fn a_component_that_waits_for_an_update_is_told_with_the_new_drawing() {
    let _lease = crate::test_context::acquire();
    for (is_quiet, notices) in [(false, 1), (true, 0)] {
        let mut rt = part_in_front_of_a_layout();
        wait_for_update(&mut rt);
        if is_quiet {
            rt.handle_shell_action(&GuiShellAction::SetPromptFrequency {
                prompt: ApplicationPrompt::OutdatedComponent,
                frequency: oblikovati_foundation::PromptFrequency::SuppressForSession,
            });
        }
        rt.handle_shell_action(&GuiShellAction::ChooseLayoutComponent(layout()));
        answer(&mut rt, GuiLayoutAnswer::Accept);
        assert_eq!(model_of_front(&rt), Some(kept_path("/plate.opd")));
        let notice = rt.build_frame_commands().sheet_notice;
        assert_eq!(notice.iter().count(), notices, "{}", rt.status_message());
        let names = |notice: &GuiSheetNotice| notice.text.starts_with("plate needs an update");
        assert!(notice.iter().all(names), "{notice:?}");
    }
}

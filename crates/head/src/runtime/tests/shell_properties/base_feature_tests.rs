// SPDX-License-Identifier: GPL-2.0-only
//! What the window does with a feature that has no construction history (#4405).

use super::*;
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_gui::{GuiBrowserChoice, GuiFeatureEdit, GuiModelBrowser, GuiShellAction};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn browser(rt: &mut Runtime) -> GuiModelBrowser {
    rt.sync_display_from_workspace().unwrap();
    rt.refresh_document_projection();
    rt.build_frame_commands().browser.unwrap()
}

fn part_with_sphere(with_history: bool) -> (Runtime, u64) {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "Block", "20 mm");
    let args = json!({ "shape": "sphere", "radius": "5 mm", "history": with_history });
    let sphere = json!({ "kind": "surfacePrimitive", "args": args });
    call_wire(&mut rt, METHOD_FEATURES_ADD, sphere);
    let document = rt.workspace().active_document_id().unwrap().raw();
    (rt, document)
}

#[test]
fn only_a_primitive_with_history_has_an_edit() {
    let _guard = lock_gui_runtime();
    for with_history in [false, true] {
        let (mut rt, _) = part_with_sphere(with_history);
        let sphere = browser(&mut rt).features.last().unwrap().id;
        let commands = rt.build_frame_commands();
        let edit = GuiShellAction::OpenFeatureEdit(sphere);
        assert_eq!(edit.enabled(&commands), with_history);
    }
}

#[test]
fn a_base_feature_takes_a_name_and_a_suppression_and_can_be_deleted() {
    let _guard = lock_gui_runtime();
    let (mut rt, document) = part_with_sphere(false);
    let sphere = browser(&mut rt).features.last().unwrap().clone();
    let edit = GuiFeatureEdit {
        feature: sphere.id,
        name: "Ball".into(),
        always_suppressed: true,
        condition: None,
        adaptive: false,
        appearance: None,
    };
    rt.handle_shell_action(&GuiShellAction::EditFeature { document, edit });
    let row = browser(&mut rt).features.last().unwrap().clone();
    assert_eq!((row.name.as_str(), row.suppressed), ("Ball", true));
    let choice = GuiBrowserChoice::DeleteItems {
        sketches: Vec::new(),
        features: vec![sphere.id],
    };
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    let left = browser(&mut rt).features;
    assert!(left.iter().all(|row| row.id != sphere.id), "{left:?}");
}

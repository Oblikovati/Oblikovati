// SPDX-License-Identifier: GPL-2.0-only
//! Measure, Symmetric Modeling, and Import start from the window (#4395).

use super::{
    call_wire,
    model_selection_tests::{Runtime, choose_feature, click_model, runtime_over_box},
};
use oblikovati_api::wire::{
    METHOD_BODY_LIST, METHOD_DOCUMENTS_EXPORT, METHOD_SYMMETRY_GET, METHOD_WORK_PLANES_CREATE,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_workspace::DocumentFiles;
use serde_json::json;
use std::path::Path;

const TOP_FACE: [i32; 2] = [640, 400];

fn body_count(rt: &mut Runtime) -> usize {
    let bodies = call_wire(rt, METHOD_BODY_LIST, json!({}))["bodies"].clone();
    bodies.as_array().map_or(0, Vec::len)
}

/// The top face of the box is 20 mm by 10 mm.
#[test]
fn measure_gives_the_area_of_the_selected_face_and_refuses_an_empty_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let refused = rt.start_command("Inspect.Measure").unwrap_err();
    assert!(refused.contains("one or two selected faces"), "{refused}");
    click_model(&mut rt, TOP_FACE, false);
    rt.start_command("Inspect.Measure").unwrap();
    assert_eq!(rt.status_message, "Area: 200 mm²");
}

#[test]
fn symmetry_takes_the_selected_plane_and_makes_the_mirror_body() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let refused = rt.start_command("Surface.SymmetryPlane").unwrap_err();
    assert!(refused.contains("expected a selected plane"), "{refused}");
    assert!(rt.start_command("Surface.RealizeMirror").is_err());
    let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/yz"], "offset": "-10 mm"});
    let plane = call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, plane);
    let reference = plane["ref"].as_str().unwrap();
    let identity = reference.strip_prefix("plane/").unwrap().parse().unwrap();
    choose_feature(&mut rt, identity);
    rt.start_command("Surface.Symmetry").unwrap();
    let state = call_wire(&mut rt, METHOD_SYMMETRY_GET, json!({}));
    assert_eq!(state["enabled"], true);
    assert_eq!(state["workPlaneRef"], format!("plane/{identity}"));
    rt.start_command("Surface.RealizeMirror").unwrap();
    assert_eq!(body_count(&mut rt), 2);
    rt.start_command("Surface.SuspendSymmetry").unwrap();
    let state = call_wire(&mut rt, METHOD_SYMMETRY_GET, json!({}));
    assert_eq!(state["enabled"], json!(false));
}

fn import(rt: &mut Runtime, path: &str) {
    rt.start_command("Part.Import").unwrap();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "import_file".into(),
        value: PanelValue::Text(path.into()),
    });
    rt.shell
        .property_panel_mut()
        .edit_field("import_file", PanelValue::Text(path.into()));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
}

/// The runtime of a test keeps its files in memory, and the import reads the disk.
fn copy_to_disk(files: &mut impl DocumentFiles, path: &Path) {
    std::fs::write(path, files.read(path).unwrap()).unwrap();
}

#[test]
fn the_import_panel_adds_the_bodies_of_a_file() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    import(&mut rt, "model.iges");
    assert!(
        rt.status_message.contains("model.iges"),
        "{}",
        rt.status_message
    );
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("box.step");
    let args = json!({"path": file, "format": "step"});
    call_wire(&mut rt, METHOD_DOCUMENTS_EXPORT, args);
    copy_to_disk(rt.workspace.files_mut(), &file);
    import(&mut rt, file.to_str().unwrap());
    assert!(
        rt.status_message.starts_with("Imported 1 body"),
        "{}",
        rt.status_message
    );
    assert_eq!(body_count(&mut rt), 2);
}

#[test]
fn a_command_that_cannot_work_tells_the_reason() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let refused = rt.start_command("Surface.CenterPivot").unwrap_err();
    assert!(refused.contains("Surface.CenterPivot"), "{refused}");
    assert!(refused.contains("no pivot"), "{refused}");
}

/// After Apply the items are used up, and the panel is ready for the next ones (#4432).
#[test]
fn apply_makes_the_feature_and_clears_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    click_model(&mut rt, TOP_FACE, false);
    rt.start_command("Modify.ThickenOffset").unwrap();
    let faces = |rt: &Runtime| {
        let tool = rt.workspace.repl().active_tool().expect("an open tool");
        tool.commit_values().get("faces").cloned()
    };
    assert!(matches!(faces(&rt), Some(PanelValue::Selection(items)) if items.len() == 1));
    rt.handle_property_panel_event(&PropertyPanelEvent::Apply);
    assert!(
        matches!(faces(&rt), Some(PanelValue::Selection(items)) if items.is_empty()),
        "{}",
        rt.status_message
    );
    let panel = rt.shell.property_panel().active_spec().unwrap();
    assert_eq!(panel.actions.cancel_label, "Done");
    assert!(!panel.is_valid(), "OK must wait for the next face");
}

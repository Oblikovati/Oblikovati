// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for contextual Freeform ribbon mode, display toggles, and command panels (#4432).

use super::super::tests::{call_wire, lock_gui_runtime};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    types::{WORK_PLANE_OFFSET, WORK_REF_XY_PLANE},
    wire::{
        CreateWorkPlaneArgs, CreateWorkPlaneResult, FreeformGetCageResult, METHOD_DOCUMENTS_CREATE,
        METHOD_FEATURES_ADD, METHOD_FREEFORM_GET_CAGE, METHOD_MODEL_SELECT, METHOD_VIEW_SET_CAMERA,
        METHOD_WORK_PLANES_CREATE,
    },
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiAuthoringContext, GuiShellAction, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

fn panel_valid(rt: &DesktopRuntime<MemoryDocumentFiles>) -> bool {
    rt.shell()
        .property_panel()
        .active_spec()
        .unwrap()
        .is_valid()
}

fn add_freeform_box(rt: &mut DesktopRuntime<MemoryDocumentFiles>) -> u64 {
    let args = json!({
        "kind": "freeformBox",
        "args": { "sizeX": "4 cm", "sizeY": "3 cm", "sizeZ": "2 cm" }
    });
    let reply = call_wire(rt, METHOD_FEATURES_ADD, args);
    reply["id"].as_u64().unwrap()
}

fn get_cage(rt: &mut DesktopRuntime<MemoryDocumentFiles>, id: u64) -> FreeformGetCageResult {
    let reply = call_wire(rt, METHOD_FREEFORM_GET_CAGE, json!({"id": id}));
    serde_json::from_value(reply).unwrap()
}

#[test]
fn freeform_ribbon_mode_toggles_and_unimplemented_refusal() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.start_command("Freeform.EditForm").unwrap();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Freeform
    );
    rt.start_command("Freeform.ToggleSmooth").unwrap();
    assert!(!rt.build_frame_commands().freeform_smooth_display());
    rt.start_command("Freeform.ToggleTranslucent").unwrap();
    assert!(rt.build_frame_commands().freeform_display.translucent);
    rt.start_command("Freeform.SelectThrough").unwrap();
    assert!(!rt.build_frame_commands().freeform_display.select_through);
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(rt.shell().property_panel().is_open());
    assert!(rt.status_message().contains("Freeform.EditForm"));
    assert!(rt.status_message().contains("not yet implemented"));
    rt.start_command("Freeform.Finish").unwrap();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Part
    );
}

#[test]
fn an_edit_of_a_form_opens_the_freeform_environment_again() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let form = add_freeform_box(&mut rt);
    let authoring = |rt: &DesktopRuntime<_>| rt.build_frame_commands().authoring;
    assert_eq!(authoring(&rt), GuiAuthoringContext::Part);
    rt.open_feature_edit(oblikovati_foundation::FeatureId::new(form).unwrap())
        .unwrap();
    assert_eq!(authoring(&rt), GuiAuthoringContext::Freeform);
    assert!(rt.shell().property_panel().is_open());
}

#[test]
fn freeform_flatten_and_thicken_dynamic_selectors_and_validation() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.start_command("Freeform.Flatten").unwrap();
    assert!(!panel_valid(&rt));
    let verts = json!({"refs": [
        "freeform/0/vertex/0",
        "freeform/0/vertex/1",
        "freeform/0/vertex/2",
        "freeform/0/vertex/3"
    ]});
    call_wire(&mut rt, METHOD_MODEL_SELECT, verts);
    assert!(panel_valid(&rt));
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "direction".into(),
        value: PanelValue::Choice("Parallel Plane".into()),
    });
    assert!(!panel_valid(&rt));
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["origin/plane/xy"]}),
    );
    assert!(panel_valid(&rt));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(rt.status_message().contains("Freeform.Flatten: "));
    assert!(rt.shell().property_panel().is_open(), "there is no body 0");

    rt.start_command("Freeform.Thicken").unwrap();
    assert!(!panel_valid(&rt));
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["freeform/0"]}),
    );
    assert!(panel_valid(&rt));
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "direction".into(),
        value: PanelValue::Choice("Axis".into()),
    });
    assert!(!panel_valid(&rt));
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["origin/axis/x"]}),
    );
    assert!(panel_valid(&rt));
}

#[test]
fn freeform_subdivide_crease_add_distance_and_convert_dispatch_real_workspace_ops() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let ff_id = add_freeform_box(&mut rt);
    let doc_id = rt.workspace().active_document_id().unwrap();
    assert_eq!(get_cage(&mut rt, ff_id).level, 0);

    // Subdivide adds a feature that replaces the form, and undo takes it away.
    let forms = |rt: &DesktopRuntime<MemoryDocumentFiles>| {
        let document = rt.workspace().active_document().unwrap();
        document.as_part().unwrap().document().shown_forms()
    };
    let faces = get_cage(&mut rt, ff_id).faces.unwrap().len();
    rt.start_command("Freeform.Subdivide").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": [format!("freeform/{ff_id}/face/0")]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
    let made = forms(&rt)[0];
    assert_ne!(made, ff_id);
    assert_eq!(get_cage(&mut rt, made).faces.unwrap().len(), faces + 3);
    rt.workspace_mut().undo(doc_id).unwrap();
    assert_eq!(forms(&rt), [ff_id]);

    // Crease & Uncrease dispatch real freeform.creaseEdges transactions.
    rt.start_command("Freeform.Crease").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": [format!("freeform/{ff_id}/edge/0")]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
    let creased = get_cage(&mut rt, ff_id).creased_edges.unwrap_or_default();
    assert_eq!(creased.len(), 1);
    assert!((creased[0].sharpness - 1.0).abs() < 1e-9);

    // AddDistance computes real distance from cage vertex to XY plane (not hardcoded 50.000 mm).
    let cage = get_cage(&mut rt, ff_id);
    let verts = cage.vertices.unwrap();
    let (v_idx, v_pt) = verts
        .iter()
        .enumerate()
        .find(|(_, p)| p[2].abs() > 0.1)
        .expect("vertex off XY plane");
    let expected_mm = format!("{:.3} mm", v_pt[2].abs() * 10.0);
    rt.start_command("Freeform.AddDistance").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": [format!("freeform/{ff_id}/vertex/{v_idx}")]}),
    );
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["origin/plane/xy"]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(
        rt.status_message().contains(&expected_mm),
        "expected real distance {expected_mm}, got: {}",
        rt.status_message()
    );
    assert!(!rt.status_message().contains("50.000 mm"));

    // ConvertToNurbs dispatches real freeform.convertToNurbs transaction.
    let before_count = rt
        .workspace()
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .features()
        .features()
        .len();
    rt.start_command("Freeform.ConvertToNurbs").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": [format!("freeform/{ff_id}")]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
    let after_count = rt
        .workspace()
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .features()
        .features()
        .len();
    assert_eq!(after_count, before_count + 1);
}

/// A sheet of 4 x 4 cm with 2 x 2 cage faces under a camera that looks down.
fn runtime_over_sheet() -> (DesktopRuntime<MemoryDocumentFiles>, u64) {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let sheet = json!({
        "kind": "freeformPlane",
        "args": { "sizeX": "4 cm", "sizeY": "4 cm", "level": 2 }
    });
    let id = call_wire(&mut rt, METHOD_FEATURES_ADD, sheet)["id"].as_u64();
    let camera = json!({"eye": [0, 0, 20], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.4});
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, camera);
    frame(&mut rt);
    (rt, id.unwrap())
}

fn frame(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    rt.step_frame([1280, 800], [1.0; 2], 0.016).expect("frame");
}

fn click_at(rt: &mut DesktopRuntime<MemoryDocumentFiles>, at: [f64; 3], toggle: bool) {
    let action = GuiShellAction::ClickModel {
        document: rt.workspace().active_document_id().unwrap().raw(),
        pixel: rt.view_pixel(at).expect("a place in the view"),
        toggle,
        extrude_profile: None,
    };
    rt.handle_shell_action(&action);
}

/// The selection of Crease Edges stayed at 0 after a click, thus OK stayed disabled (#4405).
#[test]
fn a_click_in_the_view_fills_the_selection_of_a_freeform_panel() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_over_sheet();
    rt.start_command("Freeform.Crease").unwrap();
    click_at(&mut rt, [1.0, 0.1, 0.0], false);
    assert!(panel_valid(&rt), "one edge is sufficient");
    assert!(rt.selected_model_items().is_empty());
    click_at(&mut rt, [1.0, 0.1, 0.0], true);
    assert!(!panel_valid(&rt), "a second click takes the edge out");
    click_at(&mut rt, [1.0, 0.1, 0.0], false);
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
    let cage = get_cage(&mut rt, id);
    let creased = &cage.creased_edges.expect("a crease")[0];
    let vertices = cage.vertices.unwrap();
    let ends = [creased.a, creased.b].map(|end| vertices[end as usize]);
    assert!(
        ends.iter()
            .all(|end| end[1].abs() < 1e-9 && end[0] >= -1e-9)
    );
}

#[test]
fn a_click_without_a_freeform_panel_or_beside_the_body_selects_as_before() {
    let _guard = lock_gui_runtime();
    let (mut rt, _) = runtime_over_sheet();
    click_at(&mut rt, [1.0, 0.5, 0.0], false);
    assert_eq!(rt.selected_model_items().len(), 1);
    rt.start_command("Freeform.Crease").unwrap();
    click_at(&mut rt, [2.8, 2.8, 0.0], false);
    assert!(!panel_valid(&rt));
    assert!(
        rt.selected_model_items().is_empty(),
        "an empty place clears the selection"
    );
}

#[test]
fn picked_items_end_with_their_freeform_panel_and_their_document() {
    let _guard = lock_gui_runtime();
    let (mut rt, _) = runtime_over_sheet();
    rt.start_command("Freeform.Crease").unwrap();
    click_at(&mut rt, [1.0, 0.1, 0.0], false);
    rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
    rt.start_command("Freeform.Uncrease").unwrap();
    assert!(!panel_valid(&rt), "the cancelled panel keeps its edge");
    click_at(&mut rt, [1.0, 0.1, 0.0], false);
    rt.start_command("Freeform.Crease").unwrap();
    assert!(!panel_valid(&rt), "the replaced panel keeps its edge");
    click_at(&mut rt, [1.0, 0.1, 0.0], false);
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    frame(&mut rt);
    let panel = rt.shell().property_panel();
    assert!(
        !panel.is_open() || !panel_valid(&rt),
        "an edge of another document"
    );
}

#[test]
fn flatten_moves_the_picked_vertices_onto_one_plane_in_one_undo_step() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_over_sheet();
    let row = [[-2.0, 0.0], [0.0, 0.0], [2.0, 0.0], [0.0, 2.0]].map(|[x, y]| [x, y, 0.0]);
    let vertices = get_cage(&mut rt, id).vertices.unwrap();
    let middle = vertices.iter().position(|at| *at == row[1]).unwrap();
    let up = json!({"id": id, "vertices": [middle], "translation": [0, 0, 0.5]});
    call_wire(&mut rt, "freeform.moveVertices", up);
    frame(&mut rt);
    rt.start_command("Freeform.Flatten").unwrap();
    for at in row {
        click_at(&mut rt, at, false);
    }
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(
        !rt.shell().property_panel().is_open(),
        "{}",
        rt.status_message()
    );
    let heights = |rt: &mut _| -> Vec<f64> {
        let cage = get_cage(rt, id).vertices.unwrap();
        let of = |at: &[f64; 3]| cage[vertices.iter().position(|v| v == at).unwrap()][2];
        row.iter().map(of).collect()
    };
    let [left, middle, right, _] = heights(&mut rt)[..] else {
        panic!("expected four vertices")
    };
    assert!(
        (left + right - 2.0 * middle).abs() < 0.05,
        "{left} {middle} {right}"
    );
    let document = rt.workspace().active_document_id().unwrap();
    rt.workspace_mut().undo(document).unwrap();
    assert_eq!(heights(&mut rt), [0.0, 0.5, 0.0, 0.0]);
}

#[test]
fn thicken_makes_a_body_that_takes_the_place_of_the_sheet() {
    let _guard = lock_gui_runtime();
    let (mut rt, sheet) = runtime_over_sheet();
    rt.start_command("Freeform.Thicken").unwrap();
    click_at(&mut rt, [1.0, 1.0, 0.0], false);
    let mut choose = |field: &str, value| {
        rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
            field_id: field.into(),
            value,
        });
    };
    choose("thickness", PanelValue::Text("3 mm".into()));
    choose("direction", PanelValue::Choice("Axis".into()));
    choose("flip", PanelValue::Toggle(true));
    let axis = json!({"refs": ["origin/axis/z"]});
    call_wire(&mut rt, METHOD_MODEL_SELECT, axis);
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    let message = rt.status_message().to_owned();
    assert!(!rt.shell().property_panel().is_open(), "{message}");
    let heights = get_cage(&mut rt, sheet + 1).vertices.unwrap();
    let heights = heights.iter().map(|at| at[2]);
    assert!((heights.fold(0.0, f64::min) + 0.3).abs() < 1e-9);
}

#[test]
fn freeform_match_edge_checks_real_geometry_without_hardcoded_position_branch() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    // Even with Tangent continuity (not Position), missing freeform feature is refused.
    let edges = json!({"refs": ["freeform/99/edge/0", "body/0/edge/0"]});
    call_wire(&mut rt, METHOD_MODEL_SELECT, edges);
    rt.start_command("Freeform.MatchEdge").unwrap();
    assert!(panel_valid(&rt));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(rt.shell().property_panel().is_open());
    assert!(
        !rt.status_message().contains("Applied"),
        "must not claim Applied: {}",
        rt.status_message()
    );
}

#[test]
fn freeform_add_distance_resolves_custom_work_plane_face_centroid_and_refuses_tessellation_fallback()
 {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let ff_id = add_freeform_box(&mut rt);

    // Create a custom offset work plane 50 mm (5 cm) above XY.
    let wp_reply = call_wire(
        &mut rt,
        METHOD_WORK_PLANES_CREATE,
        serde_json::to_value(CreateWorkPlaneArgs {
            kind: WORK_PLANE_OFFSET.0.into(),
            refs: Some(vec![WORK_REF_XY_PLANE.to_owned()]),
            offset: "50 mm".into(),
            ..Default::default()
        })
        .unwrap(),
    );
    let created: CreateWorkPlaneResult = serde_json::from_value(wp_reply).unwrap();
    let plane_ref = created.ref_;

    // Pick a freeform face and compute its exact vertex centroid distance to the offset plane.
    let cage = get_cage(&mut rt, ff_id);
    let verts = cage.vertices.as_deref().unwrap();
    let faces = cage.faces.as_deref().unwrap();
    let (face_idx, face_centroid) = faces
        .iter()
        .enumerate()
        .find_map(|(i, f)| {
            let idxs = f.vertices.as_deref()?;
            let n = idxs.len() as f64;
            let mut sum = [0.0; 3];
            for &vi in idxs {
                let p = verts[vi as usize];
                sum[0] += p[0];
                sum[1] += p[1];
                sum[2] += p[2];
            }
            let c = [sum[0] / n, sum[1] / n, sum[2] / n];
            // Choose a face whose centroid differs from verts[0] in Z so we prove face centroid is used.
            ((c[2] - verts[0][2]).abs() > 1e-3).then_some((i, c))
        })
        .expect("freeform box must have a face whose centroid Z differs from vertex 0");
    let expected_face_mm = format!("{:.3} mm", (face_centroid[2] - 5.0).abs() * 10.0);

    rt.start_command("Freeform.AddDistance").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": [format!("freeform/{ff_id}/face/{face_idx}")]}),
    );
    call_wire(&mut rt, METHOD_MODEL_SELECT, json!({"refs": [&plane_ref]}));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(
        rt.status_message().contains(&expected_face_mm),
        "expected custom work plane face-centroid distance {expected_face_mm}, got: {}",
        rt.status_message()
    );

    // Evaluated non-freeform point (`origin/point/center`) resolves without display tessellation.
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["origin/point/center"]}),
    );
    call_wire(&mut rt, METHOD_MODEL_SELECT, json!({"refs": [&plane_ref]}));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(
        rt.status_message().contains("50.000 mm"),
        "expected 50.000 mm from origin center to offset plane, got: {}",
        rt.status_message()
    );

    // Unresolvable non-freeform reference must return an explicit error (no tessellation fallback).
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["body/999/face/0"]}),
    );
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["origin/plane/xy"]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(
        rt.status_message()
            .contains("cannot resolve evaluated geometry point"),
        "expected explicit refusal without tessellation fallback, got: {}",
        rt.status_message()
    );
}

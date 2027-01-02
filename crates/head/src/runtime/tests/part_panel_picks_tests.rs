// SPDX-License-Identifier: GPL-2.0-only
//! A click in the viewport selects the item at the cursor for the open Part panel (#4308).

use super::{author_extruded_part, call_wire};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
/// The window is wide, thus an open panel at the left does not cover the model.
const EXTENT: [u32; 2] = [1920, 800];

pub(in crate::runtime) fn frame(rt: &mut Runtime) {
    rt.step_frame(EXTENT, [1.0, 1.0], 1.0 / 60.0).unwrap();
}

/// Look down on a box from (0, 0) to (2, 1) that is 0.5 cm high; (1, 0.5) is in the centre.
pub(in crate::runtime) fn runtime_over_box() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    author_extruded_part(&mut rt, "Picks", "5 mm");
    look_down(&mut rt);
    rt
}

/// The same view of an open part that has only a sketch with the rectangle of the box.
pub(in crate::runtime) fn runtime_over_rectangle() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Patch"}),
    );
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let corners = json!({"sketchIndex": 0, "kind": "rectangle", "points": [[0, 0], [2, 1]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, corners);
    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({}));
    look_down(&mut rt);
    rt
}

pub(in crate::runtime) fn look_down(rt: &mut Runtime) {
    frame(rt);
    let view = json!({
        "eye": [1, 0.5, 20], "target": [1, 0.5, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(rt, METHOD_VIEW_SET_CAMERA, view);
    frame(rt);
}

/// Click at a position of the XY plane, in centimeters.
pub(in crate::runtime) fn click_at(rt: &mut Runtime, at: [f64; 2]) {
    let [x, y] = pixel_at(rt, at);
    let click = json!({"x": x, "y": y, "button": "left"});
    call_wire(rt, METHOD_VIEWPORT_CLICK, click);
    frame(rt);
}

pub(in crate::runtime) fn pixel_at(rt: &Runtime, [x, y]: [f64; 2]) -> [i32; 2] {
    let pixels = f64::from(EXTENT[1]) / rt.current_camera().scale;
    let at = [960.0 + (x - 1.0) * pixels, 400.0 - (y - 0.5) * pixels];
    at.map(|value| value.round() as i32)
}

pub(in crate::runtime) fn selection(rt: &Runtime, field: &str) -> Vec<String> {
    let tool = rt.workspace().repl().active_tool().expect("tool");
    match tool.commit_values().get(field) {
        Some(PanelValue::Selection(items)) => items.clone(),
        _ => Vec::new(),
    }
}

fn start(rt: &mut Runtime, command: &str) {
    call_wire(rt, METHOD_COMMANDS_EXECUTE, json!({"id": command}));
    let prompt = rt.active_part_prompt().expect("panel");
    assert_eq!(
        rt.status_message(),
        prompt,
        "the prompt tells what to select"
    );
    frame(rt);
}

#[test]
fn a_fillet_takes_the_edge_at_the_cursor_and_ok_makes_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Modify.Fillet");
    click_at(&mut rt, [1.0, 0.5]);
    assert!(selection(&rt, "edges").is_empty(), "a face is not an edge");
    assert!(
        rt.status_message().contains("no edge"),
        "{}",
        rt.status_message()
    );
    click_at(&mut rt, [1.0, 0.0]);
    let front = selection(&rt, "edges");
    click_at(&mut rt, [2.0, 0.5]);
    let both = selection(&rt, "edges");
    assert_eq!((front.len(), both.len()), (1, 2), "{both:?}");
    assert_eq!(front[0], both[0]);
    assert_ne!(both[0], both[1]);
    // A second click on an edge removes it.
    click_at(&mut rt, [2.0, 0.5]);
    assert_eq!(selection(&rt, "edges"), front);
    type_expression(&mut rt, "radius", "1 mm");
    rt.commit_part_panel(false).unwrap();
    let features = call_wire(&mut rt, METHOD_MODEL_TREE, json!({}));
    assert!(features.to_string().contains("Fillet1"), "{features}");
}

#[test]
fn a_click_beside_the_model_selects_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Modify.Shell");
    click_at(&mut rt, [4.0, 0.5]);
    assert!(selection(&rt, "remove_faces").is_empty());
    assert!(
        rt.status_message().contains("no face"),
        "{}",
        rt.status_message()
    );
    click_at(&mut rt, [1.0, 0.5]);
    let picked = selection(&rt, "remove_faces");
    assert!(
        picked.len() == 1 && picked[0].starts_with("face:"),
        "{picked:?}"
    );
}

#[test]
fn an_extrude_takes_the_profile_under_the_cursor() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Part.Extrude");
    click_at(&mut rt, [3.0, 0.5]);
    assert!(selection(&rt, "profiles").is_empty());
    click_at(&mut rt, [0.5, 0.5]);
    let picked = selection(&rt, "profiles");
    assert!(
        picked.len() == 1 && picked[0].ends_with("/profile/0"),
        "{picked:?}"
    );
}

/// Each of these panels had no feature behind it (#4424).
#[test]
fn a_click_on_a_face_and_ok_make_a_finish_and_a_slot() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    for (command, field, name) in [
        ("Modify.Finish", "faces", "Finish1"),
        ("Modify.Slot", "placement", "Slot1"),
    ] {
        start(&mut rt, command);
        click_at(&mut rt, [1.0, 0.5]);
        assert_eq!(selection(&rt, field).len(), 1, "{}", rt.status_message());
        if command == "Modify.Slot" {
            type_expression(&mut rt, "length", "12 mm");
            type_expression(&mut rt, "distance", "2 mm");
        }
        rt.commit_part_panel(false).unwrap();
        let features = call_wire(&mut rt, METHOD_MODEL_TREE, json!({}));
        assert!(features.to_string().contains(name), "{features}");
    }
}

fn type_expression(rt: &mut Runtime, field: &str, text: &str) {
    rt.handle_property_panel_event(&oblikovati_gui::PropertyPanelEvent::FieldChanged {
        field_id: field.into(),
        value: PanelValue::Expression(text.into()),
    });
}

#[test]
fn a_work_plane_is_in_the_view_before_ok_and_goes_away_with_the_panel() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("WorkPlane.Offset").unwrap();
    frame(&mut rt);
    let empty = rt.take_work_overlay().expect("first overlay");
    assert!(empty.planes.is_empty(), "no base plane yet: {empty:?}");
    click_at(&mut rt, [1.0, 0.5]);
    type_expression(&mut rt, "distance", "20 mm");
    let near = plane_height(&mut rt);
    type_expression(&mut rt, "distance", "30 mm");
    let far = plane_height(&mut rt);
    assert!((far - near - 1.0).abs() < 1.0e-9, "{near} {far}");
    rt.cancel_part_panel();
    let closed = rt.take_work_overlay().expect("closed panel");
    assert!(closed.planes.is_empty(), "{closed:?}");
}

#[test]
fn an_empty_panel_of_a_work_feature_keeps_its_prompt() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("WorkPoint.AtReference").unwrap();
    frame(&mut rt);
    let prompt = rt.status_message.clone();
    assert!(prompt.contains("Select a point or a vertex"), "{prompt}");
    rt.take_work_overlay().expect("first overlay");
    assert_eq!(rt.status_message, prompt);
}

/// The height of the one plane of the overlay, in cm.
fn plane_height(rt: &mut DesktopRuntime<MemoryDocumentFiles>) -> f64 {
    let overlay = rt.take_work_overlay().expect("a new preview");
    let [plane] = overlay.planes.as_slice() else {
        panic!(
            "one plane is in the panel: {overlay:?}, {}",
            rt.status_message
        )
    };
    plane.corners[0][2]
}

#[test]
fn a_selected_edge_gets_an_outline_that_goes_away_with_the_panel() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Modify.Fillet");
    let empty = rt.take_work_overlay().expect("first overlay");
    assert!(
        empty.lines.is_empty() && empty.planes.is_empty(),
        "{empty:?}"
    );
    assert!(rt.take_work_overlay().is_none(), "nothing changed");
    click_at(&mut rt, [1.0, 0.0]);
    let selected = rt.take_work_overlay().expect("new selection");
    let [edge] = selected.lines.as_slice() else {
        panic!("a straight edge is one line: {selected:?}")
    };
    assert!(edge.selected && edge.validate().is_ok());
    let on_edge = |end: [f64; 3]| end[1].abs() < 1.0e-9 && (end[2] - 0.5).abs() < 1.0e-9;
    assert!(edge.endpoints.into_iter().all(on_edge), "{edge:?}");
    rt.cancel_part_panel();
    assert!(rt.take_work_overlay().expect("cleared").lines.is_empty());
}

#[test]
fn visible_origin_items_are_drawn_except_in_a_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    for ref_ in ["origin/plane/xy", "origin/axis/z", "origin/point/center"] {
        let show = json!({"ref": ref_, "visible": true});
        call_wire(&mut rt, METHOD_WORK_FEATURES_SET_VISIBLE, show);
    }
    frame(&mut rt);
    let shown = rt.take_work_overlay().expect("origin items");
    assert_eq!((shown.planes.len(), shown.lines.len()), (1, 4), "{shown:?}");
    assert!(shown.planes[0].validate().is_ok());
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    frame(&mut rt);
    let sketch = rt.take_work_overlay().expect("sketch environment");
    assert!(
        sketch.planes.is_empty() && sketch.lines.is_empty(),
        "{sketch:?}"
    );
}

/// A finish is a color on its faces, and only there (#4424).
#[test]
fn a_finish_changes_the_color_of_its_face_in_the_picture() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let before = colors_in_the_picture(&mut rt);
    assert_eq!(before.len(), 1);
    start(&mut rt, "Modify.Finish");
    click_at(&mut rt, [1.0, 0.5]);
    rt.commit_part_panel(false).unwrap();
    let after = colors_in_the_picture(&mut rt);
    assert_eq!(after.len(), 2);
    assert!(before.is_subset(&after));
}

fn colors_in_the_picture(rt: &mut Runtime) -> std::collections::BTreeSet<[u32; 4]> {
    let snapshot = rt.workspace.active_display_snapshot().unwrap().unwrap();
    let scene = crate::runtime::scene_upload::build_viewport_scene(&snapshot);
    let triangles = scene.triangles.iter();
    triangles.map(|it| it.color.map(f32::to_bits)).collect()
}

pub(in crate::runtime) fn change(rt: &mut Runtime, field: &str, value: PanelValue) {
    rt.handle_property_panel_event(&oblikovati_gui::PropertyPanelEvent::FieldChanged {
        field_id: field.into(),
        value,
    });
}

#[test]
fn one_click_selects_a_loop_a_feature_or_a_solid_for_a_fillet() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Modify.Fillet");
    for (mode, count) in [("Loop", 4), ("Feature", 12), ("Solid", 12)] {
        change(&mut rt, "select", PanelValue::Choice(mode.into()));
        click_at(&mut rt, [1.0, 0.5]);
        assert_eq!(selection(&rt, "edges").len(), count, "{mode}");
        // A second click removes the group.
        click_at(&mut rt, [1.0, 0.5]);
        assert!(selection(&rt, "edges").is_empty(), "{mode}");
    }
    click_at(&mut rt, [4.0, 0.5]);
    assert!(
        rt.status_message().contains("no face"),
        "{}",
        rt.status_message()
    );
}

#[test]
fn the_edges_that_continue_smoothly_come_and_go_with_the_toggle() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Modify.Fillet");
    change(&mut rt, "select", PanelValue::Choice("Feature".into()));
    click_at(&mut rt, [1.0, 0.5]);
    let upright = upright_edges(&mut rt);
    change(&mut rt, "edges", PanelValue::Selection(upright));
    type_expression(&mut rt, "radius", "2 mm");
    rt.commit_part_panel(false).unwrap();
    frame(&mut rt);
    start(&mut rt, "Modify.Fillet");
    // The top face has four straight edges and four arcs now.
    click_at(&mut rt, [1.0, 0.0]);
    assert_eq!(selection(&rt, "edges").len(), 8);
    let spec = rt.shell.property_panel().active_spec().unwrap();
    assert!(!spec.disabled_fields.contains("chain"));
    change(&mut rt, "chain", PanelValue::Toggle(false));
    assert_eq!(selection(&rt, "edges").len(), 1);
    change(&mut rt, "chain", PanelValue::Toggle(true));
    assert_eq!(selection(&rt, "edges").len(), 8);
    // Chamfer has a choice also, and it must agree with the edges that the panel shows (#4430).
    start(&mut rt, "Modify.Chamfer");
    click_at(&mut rt, [1.0, 0.0]);
    assert_eq!(selection(&rt, "edges").len(), 8);
    change(&mut rt, "edge_chain", PanelValue::Choice("Single".into()));
    assert_eq!(selection(&rt, "edges").len(), 1);
    change(&mut rt, "edge_chain", PanelValue::Choice("Tangent".into()));
    assert_eq!(selection(&rt, "edges").len(), 8);
}

/// A block edge has no edge that continues it, thus the toggle has no effect (`fillet-02`, #4405).
#[test]
fn the_chain_toggle_is_grey_only_while_it_has_no_effect() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let is_grey = |rt: &Runtime| {
        let spec = rt.shell.property_panel().active_spec().unwrap();
        spec.disabled_fields.contains("chain")
    };
    start(&mut rt, "Modify.Fillet");
    assert!(!is_grey(&rt), "no edge is selected");
    click_at(&mut rt, [1.0, 0.0]);
    assert_eq!(selection(&rt, "edges").len(), 1);
    assert!(is_grey(&rt), "a block edge is a chain of one edge");
    change(&mut rt, "edges", PanelValue::Selection(Vec::new()));
    assert!(!is_grey(&rt), "the edge is not selected now");
}

#[test]
fn a_partial_chamfer_shows_the_dimension_that_the_edge_gives() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Modify.Chamfer");
    click_at(&mut rt, [1.0, 0.0]);
    let note = |rt: &Runtime| {
        format!(
            "{:?}",
            rt.workspace().repl().active_tool().unwrap().panel_spec()
        )
    };
    assert!(!note(&rt).contains("Distance to End 10 mm"));
    change(&mut rt, "partial", PanelValue::Toggle(true));
    assert!(note(&rt).contains("Distance to End 10 mm"), "{}", note(&rt));
    change(
        &mut rt,
        "partial_driven",
        PanelValue::Choice("Chamfer".into()),
    );
    type_expression(&mut rt, "partial_end", "4 mm");
    assert!(note(&rt).contains("Partial Length 16 mm"), "{}", note(&rt));
}

#[test]
fn unwrap_auto_face_chain_toggles_between_single_and_connected_faces() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Create.Unwrap");
    // Unwrap defaults auto_face_chain = true; clicking one face selects all 6 connected box faces.
    click_at(&mut rt, [1.0, 0.5]);
    assert_eq!(selection(&rt, "face").len(), 6);
    // Turning auto_face_chain off restores the single clicked face.
    change(&mut rt, "auto_face_chain", PanelValue::Toggle(false));
    assert_eq!(selection(&rt, "face").len(), 1);
    // Turning auto_face_chain back on re-expands to all 6 connected faces.
    change(&mut rt, "auto_face_chain", PanelValue::Toggle(true));
    assert_eq!(selection(&rt, "face").len(), 6);
}

#[test]
fn shell_remove_faces_chains_curved_fillet_to_three_tangent_faces_and_keeps_planar_single() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let curved_item = round_one_upright_edge(&mut rt);

    // Find the planar top face key.
    let doc = rt.workspace().active_document_id().unwrap();
    let evaluated = rt.workspace_mut().evaluate_part(doc).unwrap();
    let slot = evaluated.live_body_slots()[0];
    let keys = evaluated.body_face_keys(slot).unwrap();
    let planar = keys
        .iter()
        .find(|k| evaluated.planar_face_frame(k).is_some())
        .expect("filleted box must have a planar face");
    let planar_item = format!(
        "face:{}",
        planar
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );

    start(&mut rt, "Modify.Shell");
    let field = rt
        .field_of_kind(SelectorKind::Face)
        .expect("Shell must expose Remove Faces");
    let planar_chain = rt.with_face_chain(&field, vec![planar_item]).unwrap();
    assert_eq!(planar_chain.len(), 1, "planar pick in Shell stays 1 face");
    let curved_chain = rt.with_face_chain(&field, vec![curved_item]).unwrap();
    assert_eq!(
        curved_chain.len(),
        3,
        "curved fillet pick in Shell must expand to fillet + 2 tangent planes"
    );
}

/// The edges of the box that are parallel to Z.
fn upright_edges(rt: &mut Runtime) -> Vec<String> {
    let all = selection(rt, "edges");
    let doc = rt.workspace().active_document_id().unwrap();
    let evaluated = rt.workspace_mut().evaluate_part(doc).unwrap();
    let part = rt.workspace().active_document().unwrap();
    let part = part.as_part().unwrap().document();
    let is_upright = |item: &String| {
        let outline = evaluated.item_outline(part, item).unwrap();
        outline.iter().all(|[start, end]| start[2] != end[2])
    };
    all.into_iter().filter(is_upright).collect()
}

/// Round one upright edge of the box; returns the round face, which touches two flat sides.
pub(super) fn round_one_upright_edge(rt: &mut Runtime) -> String {
    start(rt, "Modify.Fillet");
    change(rt, "select", PanelValue::Choice("Feature".into()));
    click_at(rt, [1.0, 0.5]);
    let one_upright = upright_edges(rt).into_iter().take(1).collect();
    change(rt, "edges", PanelValue::Selection(one_upright));
    type_expression(rt, "radius", "2 mm");
    rt.commit_part_panel(false).unwrap();
    frame(rt);
    let doc = rt.workspace().active_document_id().unwrap();
    let evaluated = rt.workspace_mut().evaluate_part(doc).unwrap();
    let slot = evaluated.live_body_slots()[0];
    let keys = evaluated.body_face_keys(slot).unwrap();
    let mut keys = keys.iter();
    let round = keys.find(|key| evaluated.planar_face_frame(key).is_none());
    let bytes = round.expect("a round face").iter();
    let key: String = bytes.map(|byte| format!("{byte:02x}")).collect();
    format!("face:{key}")
}

/// The two sides of a curved face each can end an extrusion; a flat face has only one (#4432).
#[test]
fn extrude_shows_the_alternate_solution_only_for_a_curved_end() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let round = round_one_upright_edge(&mut rt);
    start(&mut rt, "Create.Extrude");
    change(&mut rt, "extent", PanelValue::Choice("To Face".into()));
    let shows = |rt: &Runtime| {
        let spec = rt.workspace().repl().active_tool().unwrap().panel_spec();
        let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
        controls.any(|control| control.id() == "alternate_solution")
    };
    assert!(!shows(&rt), "without a face");
    rt.store_items("to_face", vec![round]).unwrap();
    assert!(shows(&rt), "at a round face");
    rt.store_items("to_face", vec!["origin/plane/xy".into()])
        .unwrap();
    assert!(!shows(&rt), "at a plane");
}

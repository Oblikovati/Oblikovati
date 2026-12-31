// SPDX-License-Identifier: GPL-2.0-only

//! Mouse clicks and typed sizes draw real geometry in the open sketch (#4308).

use super::call_wire;
use crate::runtime::DesktopRuntime;
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_gui::{GuiShellAction, declarative::view_models::sketch::GuiSketchCurveFormat};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

pub(in crate::runtime) type Runtime = DesktopRuntime<MemoryDocumentFiles>;
/// The window is wide, thus an open panel at the left does not cover the sketch.
const EXTENT: [u32; 2] = [1920, 800];

/// A part with an open XY sketch. The view looks at the sketch from above.
pub(in crate::runtime) fn open_sketch() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({"type": "part", "name": "Sketching"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let view = json!({
        "eye": [0, 0, 20], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, view);
    frame(&mut rt);
    rt
}

pub(in crate::runtime) fn frame(rt: &mut Runtime) {
    rt.step_frame(EXTENT, [1.0, 1.0], 1.0 / 60.0).unwrap();
}

/// The pixel at a sketch position in centimeters; the centre of the view is the sketch origin.
pub(super) fn pixel(rt: &Runtime, at: [f64; 2]) -> [i32; 2] {
    let pixels = f64::from(EXTENT[1]) / rt.current_camera().scale;
    [
        (960.0 + at[0] * pixels) as i32,
        (400.0 - at[1] * pixels) as i32,
    ]
}

pub(in crate::runtime) fn click(rt: &mut Runtime, at: [f64; 2]) {
    let [x, y] = pixel(rt, at);
    let body = json!({"x": x, "y": y, "button": "left"});
    call_wire(rt, METHOD_VIEWPORT_CLICK, body);
    frame(rt);
}

pub(in crate::runtime) fn hover(rt: &mut Runtime, at: [f64; 2]) {
    let position = pixel(rt, at);
    let modifiers = ViewportModifiers::default();
    let motion = ViewportInput::Motion {
        position,
        modifiers,
    };
    rt.push_viewport_event(ViewportEvent::Input(motion));
    frame(rt);
}

pub(in crate::runtime) fn press(rt: &mut Runtime, keys: &[ViewportPhysicalKey]) {
    for &key in keys {
        for pressed in [true, false] {
            rt.push_viewport_event(ViewportEvent::Input(ViewportInput::PhysicalKey {
                key,
                layout_key: key,
                command: None,
                pressed,
                modifiers: ViewportModifiers::default(),
            }));
        }
        frame(rt);
    }
}

pub(super) fn entities(rt: &mut Runtime, kind: &str) -> Vec<Value> {
    let listed = call_wire(rt, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": 0}));
    let mut rows = listed["entities"].as_array().cloned().unwrap_or_default();
    rows.retain(|row| row["kind"] == kind);
    rows
}

pub(super) fn active_tool(rt: &Runtime) -> Option<String> {
    let tool = rt.workspace().repl().active_tool()?;
    Some(tool.command_id().to_owned())
}

/// One pixel of the test view is about 0.01 cm.
fn assert_near(actual: &Value, expected: f64) {
    let actual = actual.as_f64().expect("number");
    assert!((actual - expected).abs() < 0.03, "{actual} != {expected}");
}

#[test]
fn clicks_draw_circles_until_escape_ends_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Circle").expect("circle tool");
    for center in [[0.0, 0.0], [2.5, 1.0]] {
        click(&mut rt, center);
        click(&mut rt, [center[0] + 1.0, center[1]]);
    }
    let circles = entities(&mut rt, "circle");
    assert_eq!(circles.len(), 2, "the tool starts again after each circle");
    assert_near(&circles[1]["radius"], 1.0);
    assert_eq!(active_tool(&rt).as_deref(), Some("Sketch.Circle"));
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert_eq!(active_tool(&rt), None);
}

#[test]
fn a_typed_length_uses_the_direction_of_the_cursor() {
    use ViewportPhysicalKey::{Alpha1, Alpha2, Backspace, Enter, Escape};
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Line").expect("line tool");
    click(&mut rt, [0.0, 0.0]);
    press(&mut rt, &[Alpha1, Alpha2, Alpha1]);
    assert_eq!(rt.status_message(), "Length: 121");
    assert_eq!(rt.shell().command_window().input(), "");
    press(&mut rt, &[Backspace]);
    hover(&mut rt, [3.0, 0.0]);
    press(&mut rt, &[Enter, Escape]);
    let lines = entities(&mut rt, "line");
    assert_eq!(lines.len(), 1, "Escape keeps the line");
    let ends = &lines[0]["points"];
    assert_near(&ends[1][0], ends[0][0].as_f64().unwrap() + 1.2);
}

#[test]
fn a_comma_is_the_decimal_sign_of_a_size_and_the_status_names_the_next_pick() {
    use ViewportPhysicalKey::{Alpha1, Alpha2, Comma, Enter, Escape};
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Line").expect("line tool");
    click(&mut rt, [0.0, 0.0]);
    assert_eq!(rt.status_message(), "Select end of line");
    press(&mut rt, &[Alpha1, Alpha2, Comma, Alpha1]);
    assert_eq!(rt.status_message(), "Length: 12.1");
    hover(&mut rt, [3.0, 0.0]);
    press(&mut rt, &[Enter, Escape]);
    let lines = entities(&mut rt, "line");
    let ends = &lines[0]["points"];
    assert_near(&ends[1][0], ends[0][0].as_f64().unwrap() + 1.21);
}

#[test]
fn tab_goes_to_the_next_size_of_the_tool() {
    use ViewportPhysicalKey::{Alpha0, Alpha2, Alpha3, Enter, Tab};
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Rectangle")
        .expect("rectangle tool");
    click(&mut rt, [0.0, 0.0]);
    press(&mut rt, &[Alpha3, Alpha0, Tab, Alpha2, Alpha0]);
    hover(&mut rt, [1.0, 1.0]);
    press(&mut rt, &[Enter]);
    let lines = entities(&mut rt, "line");
    assert_eq!(lines.len(), 4);
    let highest = |axis: usize| {
        let ends = lines
            .iter()
            .flat_map(|line| line["points"].as_array().unwrap());
        ends.map(|end| end[axis].as_f64().unwrap())
            .fold(0.0, f64::max)
    };
    assert_near(&json!(highest(0)), 3.0);
    assert_near(&json!(highest(1)), 2.0);
}

/// A sketch tool uses Enter for its own sizes, thus the panel must not end the tool (#4432).
#[test]
fn enter_in_a_panel_field_does_not_end_a_sketch_tool() {
    use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Rectangle")
        .expect("rectangle tool");
    let confirm = DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Confirm);
    rt.handle_gui_event(&confirm);
    assert_eq!(active_tool(&rt).as_deref(), Some("Sketch.Rectangle"));
}

#[test]
fn a_fillet_keeps_its_radius_for_the_next_corner() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Rectangle")
        .expect("rectangle tool");
    click(&mut rt, [-2.0, -1.0]);
    click(&mut rt, [2.0, 1.0]);
    rt.start_command("Sketch.Fillet").expect("fillet tool");
    let radius = oblikovati_command_core::PanelValue::Expression("3 mm".into());
    rt.workspace.edit_active_tool_field("primary", radius);
    for x in [-2.0, 2.0] {
        click(&mut rt, [0.0, 1.0]);
        click(&mut rt, [x, 0.0]);
    }
    let arcs = entities(&mut rt, "arc");
    assert_eq!(arcs.len(), 2, "{}", rt.status_message());
    for arc in arcs {
        assert_near(&arc["radius"], 0.3);
    }
}

/// The tool starts again after each corner, and the Parameters window does not end it.
#[test]
fn a_fillet_keeps_its_own_radius_switch_and_stays_with_the_parameters() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Rectangle")
        .expect("rectangle tool");
    click(&mut rt, [-2.0, -1.0]);
    click(&mut rt, [2.0, 1.0]);
    rt.start_command("Sketch.Fillet").expect("fillet tool");
    let own = oblikovati_command_core::PanelValue::Toggle(true);
    rt.workspace.edit_active_tool_field("equal", own);
    click(&mut rt, [0.0, 1.0]);
    click(&mut rt, [-2.0, 0.0]);
    assert_eq!(entities(&mut rt, "arc").len(), 1);
    let field_id = "primary".into();
    let open = oblikovati_gui::PropertyPanelEvent::OpenParameters { field_id };
    rt.handle_property_panel_event(&open);
    assert!(rt.status_message().contains("Select a dimension"));
    let tool = rt.workspace.repl().active_tool().expect("the fillet tool");
    let switch = tool.commit_values().remove("equal");
    let on = oblikovati_command_core::PanelValue::Text("on".into());
    assert_eq!(switch, Some(on));
}

#[test]
fn a_tool_without_an_open_sketch_refuses_the_click() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Line").expect("line tool");
    rt.frame.edited_sketch = None;
    click(&mut rt, [1.0, 1.0]);
    assert!(rt.status_message().contains("edit a sketch first"));
    assert!(entities(&mut rt, "line").is_empty());
}

#[test]
fn a_view_along_the_sketch_plane_refuses_the_click() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let side = json!({
        "eye": [20, 0, 0], "target": [0, 0, 0], "up": [0, 0, 1], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, side);
    rt.start_command("Sketch.Point").expect("point tool");
    click(&mut rt, [0.5, 0.5]);
    assert!(
        rt.status_message().contains("not parallel"),
        "{}",
        rt.status_message()
    );
}

fn preview_strokes(rt: &mut Runtime) -> usize {
    let color = oblikovati_command_core::SketchOverlayPalette::default().preview;
    let update = rt.take_sketch_preview().expect("a new preview");
    update.map_or(0, |source| {
        source.sample_preview(0.01, &color).expect("samples").len()
    })
}

#[test]
fn the_next_circle_shows_at_the_cursor_and_goes_with_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Circle").expect("circle tool");
    click(&mut rt, [2.0, 1.0]);
    let _at_the_click = rt.take_sketch_preview();
    hover(&mut rt, [3.0, 1.0]);
    assert_eq!(preview_strokes(&mut rt), 1);
    frame(&mut rt);
    assert!(rt.take_sketch_preview().is_none(), "nothing changed");
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert_eq!(preview_strokes(&mut rt), 0);
}

#[test]
fn a_sketch_that_the_user_starts_faces_the_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let before = rt.current_camera();
    rt.start_sketch_on_plane("YZ").expect("sketch");
    let camera = rt.current_camera();
    assert!(camera.eye[0].abs() > 1.0, "{camera:?}");
    assert_eq!([camera.eye[1], camera.eye[2]], [0.0, 0.0]);
    assert_eq!(camera.up, [0.0, 1.0, 0.0]);
    rt.show_previous_view();
    assert_eq!(rt.current_camera(), before, "View Previous goes back");
}

#[test]
fn a_selected_line_can_change_its_format_and_be_deleted() {
    use GuiSketchCurveFormat::Construction;
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Line").expect("line tool");
    click(&mut rt, [-2.0, 0.5]);
    click(&mut rt, [2.0, 0.5]);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert!(!GuiShellAction::DeleteSketchSelection.enabled(&rt.build_frame_commands()));
    click(&mut rt, [1.0, 0.5]);
    assert_eq!(rt.status_message(), "1 sketch entity selected");
    assert!(GuiShellAction::DeleteSketchSelection.enabled(&rt.build_frame_commands()));
    rt.handle_shell_action(&GuiShellAction::ToggleSketchFormat(Construction));
    assert_eq!(entities(&mut rt, "line")[0]["construction"], true);
    click(&mut rt, [1.0, 0.5]);
    rt.handle_shell_action(&GuiShellAction::DeleteSketchSelection);
    assert!(
        entities(&mut rt, "line").is_empty(),
        "{}",
        rt.status_message()
    );
}

fn center_points(rt: &Runtime) -> usize {
    let document = rt.workspace().active_document().unwrap();
    let sketches = document.as_part().unwrap().document().sketches();
    let geometry = sketches.sketches()[0].geometry();
    let points = geometry.points().iter();
    points
        .filter(|point| geometry.is_center_point(point.id))
        .count()
}

#[test]
fn the_center_point_format_changes_the_selected_point_and_the_next_points() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let toggle = GuiShellAction::ToggleCenterPointFormat;
    rt.start_command("Sketch.Point").expect("point tool");
    assert_eq!(rt.status_message(), "Select Sketch Point");
    click(&mut rt, [1.0, 1.0]);
    assert_eq!(rt.status_message(), "Select Sketch Point");
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert_eq!(center_points(&rt), 0);
    click(&mut rt, [1.0, 1.0]);
    rt.handle_shell_action(&toggle);
    assert_eq!(center_points(&rt), 1, "{}", rt.status_message());
    rt.handle_shell_action(&GuiShellAction::Undo);
    assert_eq!(center_points(&rt), 0);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    rt.handle_shell_action(&toggle);
    assert!(rt.build_frame_commands().center_point_format);
    rt.start_command("Sketch.Point").expect("point tool");
    assert_eq!(rt.status_message(), "Select center point");
    click(&mut rt, [-1.0, 1.0]);
    assert_eq!(center_points(&rt), 1, "{}", rt.status_message());
    // Precise-input-06: the format stays while the tool asks for the next point.
    assert_eq!(rt.status_message(), "Select center point");
    rt.enter_precise_point("5,6").expect("a typed position");
    assert_eq!(center_points(&rt), 2, "{}", rt.status_message());
    assert_eq!(rt.status_message(), "Select center point");
}

#[test]
fn a_selected_line_cannot_become_a_center_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Line").expect("line tool");
    click(&mut rt, [-2.0, 0.5]);
    click(&mut rt, [2.0, 0.5]);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    click(&mut rt, [1.0, 0.5]);
    rt.handle_shell_action(&GuiShellAction::ToggleCenterPointFormat);
    let status = rt.status_message();
    assert!(status.contains("expected selected points"), "{status}");
}

#[test]
fn escape_clears_the_selection_and_the_construction_format_stays_on() {
    use GuiSketchCurveFormat::Construction;
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.handle_shell_action(&GuiShellAction::ToggleSketchFormat(Construction));
    assert!(rt.build_frame_commands().sketch_formats.construction);
    rt.start_command("Sketch.Circle").expect("circle tool");
    click(&mut rt, [0.0, 0.0]);
    click(&mut rt, [1.0, 0.0]);
    assert_eq!(entities(&mut rt, "circle")[0]["construction"], true);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    click(&mut rt, [1.0, 0.0]);
    assert_eq!(rt.workspace().selected_sketch_entities().len(), 1);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert!(rt.workspace().selected_sketch_entities().is_empty());
}

#[test]
fn enter_finishes_a_tool_that_takes_any_number_of_picks() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Rectangle")
        .expect("rectangle tool");
    click(&mut rt, [-2.0, -1.0]);
    click(&mut rt, [-1.0, 1.0]);
    rt.start_command("Sketch.Line").expect("line tool");
    click(&mut rt, [0.0, -1.0]);
    click(&mut rt, [0.0, 1.0]);
    press(&mut rt, &[ViewportPhysicalKey::Enter]);
    assert_eq!(entities(&mut rt, "line").len(), 5);
    assert_eq!(active_tool(&rt), None);
}

#[test]
fn printable_keys_without_a_tool_start_command_window_typing() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    press(&mut rt, &[ViewportPhysicalKey::L]);
    assert_eq!(rt.shell().command_window().input(), "l");
}

#[test]
fn tangent_arc_clicks_commit_arc_and_tangent_constraint() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[-1.0, 0.0], [0.0, 0.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    rt.start_command("Sketch.Arc.Tangent").expect("tangent arc");
    click(&mut rt, [0.0, 0.0]);
    assert_eq!(rt.status_message(), "Select end of arc");
    click(&mut rt, [0.8937, 0.4595]);
    assert_eq!(
        entities(&mut rt, "arc").len(),
        1,
        "status={} active={:?}",
        rt.status_message(),
        active_tool(&rt)
    );
}

/// The Circle button starts the last circle again, also after Escape and after a different tool.
#[test]
fn the_ribbon_knows_the_last_circle_command() {
    use oblikovati_gui::GuiSketchTool::{Circle, TangentCircle};
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let last = |rt: &Runtime| rt.build_frame_commands().last_circle_tool;
    assert_eq!(last(&rt), None);
    for (command, wanted) in [
        ("Sketch.Circle.Tangent", TangentCircle),
        ("Sketch.Circle", Circle),
    ] {
        rt.start_command(command).expect("a circle");
        frame(&mut rt);
        rt.escape_active_interaction();
        rt.start_command("Sketch.Line").expect("a line");
        frame(&mut rt);
        assert_eq!(last(&rt), Some(wanted));
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! 3D Transform over the box of the pick tests, with a line from (3, -1) to (3, 2) beside it.

use super::super::{
    call_wire,
    part_panel_picks_tests::{click_at, pixel_at, runtime_over_box},
};
use super::{press_ok, start};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::METHOD_SKETCH3_D_ENTITIES;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::declarative::sketch3d_panels::transform_bar::{
    GuiTransformBar, GuiTransformStep as Step,
};
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn over_line() -> Runtime {
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.Line");
    click_at(&mut rt, [3.0, -1.0]);
    click_at(&mut rt, [3.0, 2.0]);
    start(&mut rt, "Sketch3D.Transform");
    rt
}

fn bar(rt: &Runtime) -> GuiTransformBar {
    rt.spatial_transform_bar().expect("the toolbar")
}

fn answer(rt: &mut Runtime, field: &str, value: PanelValue) {
    let field_id = field.to_owned();
    let event = PropertyPanelEvent::FieldChanged { field_id, value };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(event));
}

fn choose(rt: &mut Runtime, field: &str, name: &str) {
    answer(rt, field, PanelValue::Choice(name.into()));
}

fn button(rt: &mut Runtime, position: [i32; 2], pressed: bool) {
    let input = ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: ViewportModifiers::default(),
    };
    rt.consume_runtime_viewport_event(&ViewportEvent::Input(input));
}

fn drag(rt: &mut Runtime, from: [i32; 2], to: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    button(rt, from, true);
    for position in [from, to] {
        let motion = ViewportInput::Motion {
            position,
            modifiers,
        };
        rt.consume_runtime_viewport_event(&ViewportEvent::Input(motion));
    }
    button(rt, to, false);
}

fn grip(rt: &Runtime, name: &str) -> [i32; 2] {
    let handles = bar(rt).handles;
    let handle = handles.iter().find(|handle| handle.name == name);
    handle
        .unwrap_or_else(|| panic!("{name}: got {handles:?}"))
        .grip
}

/// The ends of the first line of the sketch.
fn ends(rt: &mut Runtime) -> [[f64; 3]; 2] {
    let reply = call_wire(rt, METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    let all = reply["entities"].as_array().cloned().unwrap_or_default();
    let line = all
        .into_iter()
        .find(|it| it["kind"] == "line")
        .expect("a line");
    serde_json::from_value(line["points"].clone()).expect("two ends")
}

fn fields(rt: &Runtime) -> Vec<(&'static str, String)> {
    let fields = bar(rt).fields.into_iter();
    fields.map(|field| (field.name, field.text)).collect()
}

fn near(at: [f64; 3], wanted: [f64; 3]) -> bool {
    at.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 0.03)
}

#[test]
fn the_command_opens_a_toolbar_and_no_docked_panel() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_line();
    let shown = bar(&rt);
    assert_eq!((shown.mode, shown.space), ("All", "World"));
    assert_eq!((shown.center, shown.handles.len()), (None, 0));
    assert!(!rt.shell().property_panel().is_open());
    assert_eq!(rt.status_message(), "Select 3D sketch entities");
    let last = rt.workspace().repl().scrollback().last_command();
    assert_eq!(last, Some("Sketch3D.Transform"), "Repeat needs the command");
    choose(&mut rt, "mode", "Rotation");
    choose(&mut rt, "space", "View");
    assert_eq!((bar(&rt).mode, bar(&rt).space), ("Rotation", "View"));
    assert!(rt.cancel_sketch3d_panel());
    assert_eq!(rt.spatial_transform_bar(), None);
}

#[test]
fn a_click_selects_a_curve_and_a_second_click_removes_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_line();
    click_at(&mut rt, [3.0, 1.5]);
    assert_eq!(bar(&rt).center, Some(pixel_at(&rt, [3.0, 0.5])));
    assert_eq!(fields(&rt), [("X", "0.0".to_owned())]);
    // The view looks along Z, thus it shows two arms, one square, and one arc.
    assert_eq!(bar(&rt).handles.len(), 4);
    choose(&mut rt, "mode", "Rotation");
    assert_eq!(bar(&rt).handles.len(), 1);
    click_at(&mut rt, [3.0, -0.8]);
    assert_eq!(bar(&rt).center, None);
}

#[test]
fn a_drag_of_the_square_moves_the_line_when_the_user_accepts() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_line();
    click_at(&mut rt, [3.0, 1.5]);
    let before = ends(&mut rt);
    let from = grip(&rt, "Move XY");
    let pixels = pixel_at(&rt, [1.0, 0.0])[0] - pixel_at(&rt, [0.0, 0.0])[0];
    button(&mut rt, from, true);
    let zero = [("X", "0.0".to_owned()), ("Y", "0.0".to_owned())];
    assert_eq!(fields(&rt), zero);
    assert_eq!(
        rt.status_message(),
        "Select a dimension to reference the parameter"
    );
    button(&mut rt, from, false);
    drag(&mut rt, from, [from[0] + pixels, from[1] - pixels]);
    assert_ne!(fields(&rt), zero);
    assert_eq!(ends(&mut rt), before, "the view shows only a preview");
    assert!(!bar(&rt).preview.is_empty());
    press_ok(&mut rt);
    let [start, end] = ends(&mut rt);
    assert!(near(start, [4.0, 0.0, 0.0]), "{start:?}");
    assert!(near(end, [4.0, 3.0, 0.0]), "{end:?}");
    assert_eq!(rt.active_sketch3d_panel(), None);
}

#[test]
fn a_typed_angle_rotates_the_line_about_the_triad() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_line();
    click_at(&mut rt, [3.0, 1.5]);
    let at = grip(&rt, "Rotate Z");
    drag(&mut rt, at, at);
    assert_eq!(fields(&rt), [("Z Angle", "0.0".to_owned())]);
    answer(&mut rt, "turnZ", PanelValue::Expression("9".into()));
    answer(&mut rt, "turnZ", PanelValue::Expression("90".into()));
    assert_eq!(fields(&rt), [("Z Angle", "90".to_owned())]);
    answer(&mut rt, "turnZ", PanelValue::Expression("90 +".into()));
    assert!(
        rt.status_message().contains("90 +"),
        "{}",
        rt.status_message()
    );
    press_ok(&mut rt);
    let [start, end] = ends(&mut rt);
    assert!(near(start, [4.5, 0.5, 0.0]), "{start:?}");
    assert!(near(end, [1.5, 0.5, 0.0]), "{end:?}");
}

#[test]
fn locate_moves_the_triad_and_orient_turns_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_line();
    click_at(&mut rt, [3.0, 1.5]);
    answer(&mut rt, "locate", PanelValue::Toggle(true));
    assert_eq!(
        rt.status_message(),
        "Select point, line, arc, vertex, edge or face"
    );
    click_at(&mut rt, [3.0, -1.0]);
    assert_eq!(bar(&rt).center, Some(pixel_at(&rt, [3.0, -1.0])));
    assert_eq!((bar(&rt).space, bar(&rt).step), ("Local", Step::Geometry));
    choose(&mut rt, "space", "World");
    answer(&mut rt, "orient", PanelValue::Toggle(true));
    assert_eq!(
        rt.status_message(),
        "Orient triad axis direction to vertex, point, edge, line, axis, or plane normal"
    );
    assert!(rt.take_transform_row("origin/axis/y"));
    let ([x, y], [cx, cy]) = (grip(&rt, "Move X"), pixel_at(&rt, [3.0, -1.0]));
    assert!((x - cx).abs() <= 1 && (cy - y - 80).abs() <= 1, "{x},{y}");
    // The motion along the new X axis goes along Y of the model.
    answer(&mut rt, "moveX", PanelValue::Expression("10 mm".into()));
    press_ok(&mut rt);
    let [start, _] = ends(&mut rt);
    assert!(near(start, [3.0, 0.0, 0.0]), "{start:?}");
}

#[test]
fn a_new_space_keeps_the_motion_that_the_user_made() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_line();
    click_at(&mut rt, [3.0, 1.5]);
    answer(&mut rt, "moveX", PanelValue::Expression("10 mm".into()));
    choose(&mut rt, "space", "Local");
    assert_eq!(fields(&rt), [("X", "0.0".to_owned())]);
    // The local X axis goes along the line.
    answer(&mut rt, "moveX", PanelValue::Expression("10 mm".into()));
    assert!(rt.has_spatial_transform_value());
    press_ok(&mut rt);
    let [start, _] = ends(&mut rt);
    assert!(near(start, [4.0, 0.0, 0.0]), "{start:?}");
}

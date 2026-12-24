// SPDX-License-Identifier: GPL-2.0-only
//! The window shows the sheet of the drawing in front, and a pixel is a point of the sheet (#4399).

use super::{call_wire, sketch_tool_input_tests::Runtime};
use oblikovati_api::wire::*;
use oblikovati_gui::GuiAccessibleWidget;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

const EXTENT: [u32; 2] = [1920, 1000];

pub(in crate::runtime) fn show(rt: &mut Runtime) {
    rt.step_frame(EXTENT, [1.0, 1.0], 1.0 / 60.0).unwrap();
}

/// A drawing with a front view of a block 40 x 30 x 20 mm; the view is 40 x 20 mm at (100, 150).
/// Returns the documents of the part and of the drawing.
pub(in crate::runtime) fn block_drawing() -> (Runtime, [u64; 2]) {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = create(&mut rt, "part");
    let sketch = call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let sketch = &sketch["sketchIndex"];
    let size = json!({"sketchIndex": sketch, "width": "40 mm", "height": "30 mm"});
    call_wire(&mut rt, METHOD_SKETCH_RECTANGLE, size);
    let extrude = json!({"sketchIndex": sketch, "distance": "20 mm"});
    let extrude = json!({"kind": "extrude", "args": extrude});
    call_wire(&mut rt, METHOD_FEATURES_ADD, extrude);
    let name = json!({"newFullDocumentName": "block.opd"});
    call_wire(&mut rt, METHOD_DOCUMENTS_SAVE_AS, name);
    let drawing = create(&mut rt, "drawing");
    let model = json!({"fullDocumentName": "block.opd"});
    call_wire(&mut rt, METHOD_DRAWING_SET_MODEL_REFERENCE, model);
    let view = json!({
        "name": "Front", "orientation": "front", "scale": 1.0,
        "centerXmm": 100.0, "centerYmm": 150.0
    });
    call_wire(&mut rt, METHOD_DRAWING_VIEWS_ADD_BASE, view);
    show(&mut rt);
    show(&mut rt);
    (rt, [part, drawing])
}

fn create(rt: &mut Runtime, kind: &str) -> u64 {
    let created = call_wire(
        rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": kind, "name": kind}),
    );
    created["id"].as_u64().unwrap()
}

/// Press the left button at a point of the sheet, as a user does.
pub(in crate::runtime) fn click_sheet(rt: &mut Runtime, at: [f64; 2]) {
    press_sheet(rt, at, "left");
}

/// Open the menu at a point of the sheet, as a user does.
pub(in crate::runtime) fn right_click_sheet(rt: &mut Runtime, at: [f64; 2]) {
    press_sheet(rt, at, "right");
}

fn press_sheet(rt: &mut Runtime, at: [f64; 2], button: &str) {
    // A key of another helper can have changed the size of the window.
    show(rt);
    let [x, y] = pixel_of(rt, at);
    let body = json!({"x": x, "y": y, "button": button});
    call_wire(rt, METHOD_VIEWPORT_CLICK, body);
    // The window sees the pointer, the press, and the release in different frames.
    for _ in 0..3 {
        show(rt);
    }
}

/// The pixel of a point of the A3 sheet, from the place where the window shows the paper.
fn pixel_of(rt: &Runtime, [x, y]: [f64; 2]) -> [i32; 2] {
    let canvas = named(rt, "Drawing Sheet Canvas").expect("the sheet is in the window");
    let [left, top, right, bottom] = canvas.bounds.map(f64::from);
    let pixel = [
        left + (right - left) * x / 420.0,
        bottom - (bottom - top) * y / 297.0,
    ];
    pixel.map(|value| value.round() as i32)
}

pub(in crate::runtime) fn named<'a>(
    rt: &'a Runtime,
    name: &str,
) -> Option<&'a GuiAccessibleWidget> {
    let mut widgets = rt.frame.accessible_widgets.iter();
    widgets.find(|widget| widget.label == name)
}

#[test]
fn the_window_shows_the_sheet_and_its_text() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [part, _]) = block_drawing();
    let canvas = named(&rt, "Drawing Sheet Canvas").expect("the sheet is accessible");
    let [left, top, right, bottom] = canvas.bounds;
    let ratio = (right - left) / (bottom - top);
    assert!((ratio - 420.0 / 297.0).abs() < 0.01, "{:?}", canvas.bounds);
    assert!(bottom - top > 0.5 * EXTENT[1] as f32, "{:?}", canvas.bounds);
    assert!(
        named(&rt, "Size A3").is_some(),
        "the title block is on the sheet"
    );
    call_wire(&mut rt, METHOD_DOCUMENTS_ACTIVATE, json!({"id": part}));
    show(&mut rt);
    show(&mut rt);
    assert!(
        named(&rt, "Drawing Sheet Canvas").is_none(),
        "a part has no sheet"
    );
}

#[test]
fn a_click_selects_the_view_that_is_under_the_pixel() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    click_sheet(&mut rt, [300.0, 250.0]);
    assert_eq!(rt.drawing_canvas.selected_view(), None);
    click_sheet(&mut rt, [110.0, 155.0]);
    assert_eq!(rt.drawing_canvas.selected_view(), Some("Front"));
}

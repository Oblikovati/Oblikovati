// SPDX-License-Identifier: GPL-2.0-only
//! A drawing shows its sheet in the main window, and in a window of its own (#4421).

use super::*;
use crate::runtime::native_loop::drawing_windows::DrawingWindows;
use oblikovati_api::wire::{
    CloseDocumentArgs, METHOD_DRAWING_SET_MODEL_REFERENCE, METHOD_DRAWING_VIEWS_ADD_BASE,
};
use oblikovati_gui::{DrawingPanelKind, GuiSheetPick, GuiShellAction};
use oblikovati_viewport::{Viewport, ViewportButton, ViewportOptions, ViewportRuntime};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const FRAME: f32 = 1. / 60.;

/// A part, and in front of it a drawing with one view of the part.
fn part_and_drawing() -> (Runtime, [u64; 2]) {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    author_extruded_part(&mut rt, "Block", "10 mm");
    let part = rt.active_document_number().unwrap();
    let new = json!({"type": "drawing", "name": "Sheets"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, new);
    let model = json!({"fullDocumentName": "Block"});
    call_wire(&mut rt, METHOD_DRAWING_SET_MODEL_REFERENCE, model);
    let view = json!({"name": "Front", "scale": 1.0, "centerXmm": 150.0, "centerYmm": 100.0});
    call_wire(&mut rt, METHOD_DRAWING_VIEWS_ADD_BASE, view);
    let drawing = rt.active_document_number().unwrap();
    frames(&mut rt, 3);
    (rt, [part, drawing])
}

/// More devices than a computer usually has.
const DEVICES: usize = 8;

/// A renderer that can show a window on this display. The usual device comes first. On Xvfb the
/// driver of a graphics card has no queue for a window, and then the software device does it.
fn main_window() -> (ViewportRuntime, Viewport) {
    let devices = std::iter::once(None).chain((0..DEVICES).map(Some));
    let mut reasons = Vec::new();
    for physical_device in devices {
        match window_on(physical_device) {
            Ok(shown) => return shown,
            Err(reason) => reasons.push(format!("{physical_device:?}: {reason}")),
        }
    }
    panic!("expected a Vulkan device that can show a window on this display: {reasons:#?}");
}

fn window_on(physical_device: Option<usize>) -> Result<(ViewportRuntime, Viewport), String> {
    let renderer = ViewportRuntime::new(ViewportOptions {
        physical_device,
        ..super::model_pictures_tests::viewport_options()
    })?;
    let mut main = renderer.open_window("Main", [640, 480])?;
    main.redraw()?;
    Ok((renderer, main))
}

fn frames(rt: &mut Runtime, count: usize) {
    for _ in 0..count {
        rt.step_frame([1440, 900], [1.; 2], FRAME).unwrap();
    }
}

fn pointer(rt: &mut Runtime, position: [i32; 2], pressed: Option<bool>) {
    let modifiers = ViewportModifiers::default();
    let input = match pressed {
        None => ViewportInput::Motion {
            position,
            modifiers,
        },
        Some(pressed) => ViewportInput::Button {
            button: ViewportButton::Left,
            pressed,
            position,
            modifiers,
        },
    };
    rt.push_viewport_event(ViewportEvent::Input(input));
    frames(rt, 1);
}

fn drag_tab_into_the_workspace(rt: &mut Runtime, name: &str) {
    let tab = rt.frame.accessible_widgets.iter();
    let tab = tab.filter(|widget| widget.role == oblikovati_gui::GuiAccessibleRole::Tab);
    let mut tab = tab.filter(|widget| widget.label.starts_with(name));
    let [left, top, _, bottom] = tab.next().expect("the tab of the drawing").bounds;
    let start = [left as i32 + 20, ((top + bottom) * 0.5) as i32];
    pointer(rt, start, None);
    pointer(rt, start, Some(true));
    pointer(rt, [700, 600], None);
    pointer(rt, [700, 450], None);
    pointer(rt, [700, 450], Some(false));
    frames(rt, 2);
}

#[test]
fn a_double_click_on_a_view_of_the_sheet_edits_it() {
    let _guard = lock_gui_runtime();
    let (mut rt, [part, drawing]) = part_and_drawing();
    let sheet = rt.frame.shown_sheets[&drawing].sheet.clone().unwrap();
    // The border has four lines, thus more lines are the view of the part.
    assert!(sheet.strokes.len() > 4, "{sheet:?}");
    let mut pick = GuiSheetPick {
        drawing,
        sheet_mm: [150.0, 100.0],
        mm_per_pixel: 0.5,
        double_click: true,
        from_mm: None,
        text: None,
    };
    rt.run_action(&GuiShellAction::PickSheet(pick)).unwrap();
    assert_eq!(rt.active_drawing_panel(), Some(DrawingPanelKind::BaseView));
    assert_eq!(rt.status_message(), "Editing drawing view Front");
    pick.drawing = part;
    let refused = rt.run_action(&GuiShellAction::PickSheet(pick)).unwrap_err();
    assert!(
        refused.contains("expected the active document"),
        "{refused}"
    );
}

#[test]
fn a_sheet_is_laid_out_again_only_after_a_change() {
    let _guard = lock_gui_runtime();
    let (mut rt, [_, drawing]) = part_and_drawing();
    let first = rt.frame.shown_sheets[&drawing].sheet.clone().unwrap();
    frames(&mut rt, 2);
    let same = rt.active_sheet().unwrap();
    assert!(std::sync::Arc::ptr_eq(&first, &same));
    let view = json!({"name": "Second", "scale": 1.0, "centerXmm": 250.0, "centerYmm": 100.0});
    call_wire(&mut rt, METHOD_DRAWING_VIEWS_ADD_BASE, view);
    frames(&mut rt, 1);
    let changed = rt.active_sheet().unwrap();
    assert!(changed.strokes.len() > first.strokes.len());
}

#[test]
fn a_drawing_tab_moves_into_its_own_window_and_back() {
    let _guard = lock_gui_runtime();
    let (renderer, _main) = main_window();
    let (mut rt, [part, drawing]) = part_and_drawing();
    let mut windows = DrawingWindows::default();
    windows.step(&mut rt, &renderer, FRAME);
    assert!(windows.open_windows().is_empty());

    drag_tab_into_the_workspace(&mut rt, "Sheets");
    assert_eq!(rt.shell().detached_drawings(), [drawing]);
    assert_eq!(rt.active_document_number(), Some(part));
    for _ in 0..3 {
        windows.step(&mut rt, &renderer, FRAME);
    }
    assert_eq!(windows.open_windows(), [drawing], "{}", rt.status_message());
    // A screen reader finds one active window: that of the active document (#4421).
    assert!(windows.hold(Some(drawing)));
    assert!(!windows.hold(Some(part)) && !windows.hold(None));
    let picture = windows.view(drawing).unwrap().capture().unwrap();
    let paper = |pixel: &&[u8]| pixel[..3].iter().all(|channel| *channel > 235);
    let paper = picture.rgba.chunks(4).filter(paper).count();
    let pixels = (picture.extent[0] * picture.extent[1]) as usize;
    assert!(paper > pixels / 3, "{paper} of {pixels} pixels are paper");

    windows.view(drawing).unwrap().close();
    windows.step(&mut rt, &renderer, FRAME);
    assert!(windows.open_windows().is_empty());
    assert!(rt.shell().detached_drawings().is_empty());
}

#[test]
fn a_closed_document_takes_its_window_with_it() {
    let _guard = lock_gui_runtime();
    let (renderer, _main) = main_window();
    let (mut rt, [_, drawing]) = part_and_drawing();
    let mut windows = DrawingWindows::default();
    drag_tab_into_the_workspace(&mut rt, "Sheets");
    windows.step(&mut rt, &renderer, FRAME);
    let close = CloseDocumentArgs {
        id: drawing,
        force: true,
    };
    rt.run_action(&GuiShellAction::CloseDocument(close))
        .unwrap();
    frames(&mut rt, 2);
    windows.step(&mut rt, &renderer, FRAME);
    assert!(windows.open_windows().is_empty());
}

/// The desktop draws the title bar, thus the window tells only its name and its own controls.
#[test]
fn a_drawing_window_tells_a_screen_reader_its_name_and_its_controls() {
    use crate::runtime::native_loop::drawing_accessibility::window_semantics;
    use oblikovati_gui::GuiDetachedDrawing;
    let (rt, [_, drawing]) = part_and_drawing();
    let state = rt.build_frame_commands();
    let window = oblikovati_gui::GuiDrawingWindowFrame {
        extent: [960, 720],
        backing_scale: 1.,
        delta_seconds: FRAME,
    };
    let mut shown = GuiDetachedDrawing::new(drawing).unwrap();
    // A tab bar has no width before its second frame.
    shown.frame(window, &state, &[]).unwrap();
    let frame = shown.frame(window, &state, &[]).unwrap();
    let told = window_semantics("Sheets", &frame.accessible_widgets).tree();
    let names: Vec<_> = told
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label())
        .collect();
    assert_eq!(names[0], "Sheets");
    assert!(
        names[1..].contains(&"Sheets"),
        "expected its tab: {names:?}"
    );
    assert!(!names.contains(&"Minimize"), "{names:?}");
}

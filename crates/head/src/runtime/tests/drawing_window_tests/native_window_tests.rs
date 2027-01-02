// SPDX-License-Identifier: GPL-2.0-only
//! The window of a drawing on a real display.

use super::*;
use crate::runtime::native_loop::drawing_windows::DrawingWindows;
use crate::runtime::tests::{lock_gui_runtime, model_pictures_tests};
use oblikovati_api::wire::CloseDocumentArgs;
use oblikovati_viewport::{Viewport, ViewportOptions, ViewportRuntime};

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
        ..model_pictures_tests::viewport_options()
    })?;
    let mut main = renderer.open_window("Main", [640, 480])?;
    main.redraw()?;
    Ok((renderer, main))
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

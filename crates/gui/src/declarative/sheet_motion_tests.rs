// SPDX-License-Identifier: GPL-2.0-only
//! The left button moves the sheet while a command for it runs, and Previous View goes back.

use super::{GuiSheetDrag, SheetView};
use crate::application::document_creation::workspaces::WorkspaceArea;

const AREA: WorkspaceArea = WorkspaceArea {
    left: 100.,
    top: 50.,
    right: 948.,
    bottom: 698.,
};
const A3: [f64; 2] = [420., 297.];

#[test]
fn previous_view_undoes_one_movement_of_the_wheel() {
    let mut view = SheetView::default();
    let full = view.placement(AREA, A3);
    for _ in 0..3 {
        view.wheel((AREA, A3), [300., 200.], 1.);
    }
    let first = view.placement(AREA, A3);
    view.wheel((AREA, A3), [500., 400.], 1.);
    assert!(view.return_on_request(1));
    assert_eq!(view.placement(AREA, A3), first);
    assert!(view.return_on_request(1), "the same request does nothing");
    assert_eq!(view.placement(AREA, A3), first);
    assert!(view.return_on_request(2));
    assert_eq!(view.placement(AREA, A3), full);
    assert!(!view.return_on_request(3), "there is no earlier view");
}

#[test]
fn previous_view_undoes_a_fit() {
    let mut view = SheetView::default();
    view.wheel((AREA, A3), [300., 200.], 4.);
    let near = view.placement(AREA, A3);
    view.fit_on_request(1);
    assert!(view.return_on_request(1));
    assert_eq!(view.placement(AREA, A3), near);
}

#[test]
fn pan_moves_the_sheet_and_zoom_makes_it_larger() {
    let mut view = SheetView::default();
    let before = view.placement(AREA, A3);
    view.drag_by((AREA, A3), GuiSheetDrag::Pan, [30., -10.]);
    let [x, y] = view.placement(AREA, A3).to_window([0.; 2]);
    let [x0, y0] = before.to_window([0.; 2]);
    // tol:metric — window positions below 1000 px in single precision.
    assert!((x - x0 - 30.).abs() < 1e-2 && (y - y0 + 10.).abs() < 1e-2);
    view.drag_by((AREA, A3), GuiSheetDrag::Zoom, [0., -40.]);
    assert!(view.placement(AREA, A3).pixels_per_mm > before.pixels_per_mm);
}

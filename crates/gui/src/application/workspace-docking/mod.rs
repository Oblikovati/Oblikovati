// SPDX-License-Identifier: GPL-2.0-only
//! The shared workspace dockspace and its pass-through document area.
use crate::application::document_creation::workspaces::WorkspaceArea;
use imgui::{Condition, Ui, WindowFlags};
pub(crate) mod persistence;

/// Draw the nested panel docks and return the document viewport.
/// Example: `draw(ui, outer, layout, display, band, false)` once per frame.
pub(crate) fn draw(
    ui: &Ui,
    outer: WorkspaceArea,
    layout: &mut crate::application::workspace_layout::WorkspaceLayout,
    display: [f32; 2],
    band: f32,
    seed_asset_dock: bool,
) -> WorkspaceArea {
    use crate::{application::workspace_layout::WorkspaceLayout, dockable_window::Window};
    let size = area_size(outer);
    let _padding = crate::widget_abi::window_padding(ui, [0., 0.]);
    crate::widget_abi::window_geometry(ui, [outer.left, outer.top], size, Condition::Always);
    let mut open = true;
    <WorkspaceLayout as Window>::window(ui, "##workspace-outer-host", &mut open)
        .flags(host_flags())
        .build(|| draw_inner_workspace(ui, (outer, size), layout, (display, band), seed_asset_dock))
        .unwrap_or(outer)
}

fn area_size(area: WorkspaceArea) -> [f32; 2] {
    [
        (area.right - area.left).max(1.),
        (area.bottom - area.top).max(1.),
    ]
}

fn draw_inner_workspace(
    ui: &Ui,
    (outer, size): (WorkspaceArea, [f32; 2]),
    layout: &mut crate::application::workspace_layout::WorkspaceLayout,
    (display, band): ([f32; 2], f32),
    seed_asset_dock: bool,
) -> WorkspaceArea {
    let (bounds, span) = crate::widget_abi::outer_dockspace(
        ui,
        size,
        seed_asset_dock,
        &mut layout.dock.outer_dock_anchor,
    )
    .and_then(|(bounds, span)| contained_center(outer, bounds).map(|area| (area, span)))
    .unwrap_or((outer, None));
    layout.set_outer_center(bounds, outer);
    layout.dock.outer_bottom_span = span;
    draw_inner_child(ui, outer, layout.document_area(display, band))
}

fn draw_inner_child(ui: &Ui, outer: WorkspaceArea, ws: WorkspaceArea) -> WorkspaceArea {
    let size = [(ws.right - ws.left).max(1.), (ws.bottom - ws.top).max(1.)];
    crate::widget_abi::cursor_position(ui, [ws.left - outer.left, ws.top - outer.top]);
    let flags =
        WindowFlags::NO_BACKGROUND | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_SCROLL_WITH_MOUSE;
    let region = crate::widget_abi::child_region(ui, "##workspace-docking-host", size, 0., flags);
    if !region.visible {
        return ws;
    }
    crate::widget_abi::workspace_dockspace(ui, size)
        .and_then(|bounds| contained_center(ws, bounds))
        .unwrap_or(ws)
}

fn contained_center(ws: WorkspaceArea, [l, t, r, b]: [f32; 4]) -> Option<WorkspaceArea> {
    if ![l, t, r, b].iter().all(|v| v.is_finite()) {
        return None;
    }
    if l < ws.left - 1. || t < ws.top - 1. || r > ws.right + 1. || b > ws.bottom + 1. {
        return None;
    }
    let (left, top, right, bottom) = (
        l.max(ws.left),
        t.max(ws.top),
        r.min(ws.right),
        b.min(ws.bottom),
    );
    (left < right && top < bottom).then_some(WorkspaceArea {
        left,
        top,
        right,
        bottom,
    })
}

fn host_flags() -> WindowFlags {
    WindowFlags::NO_DECORATION
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_DOCKING
        | WindowFlags::NO_BACKGROUND
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn center_must_be_finite_nonempty_and_inside_the_workspace() {
        let area = WorkspaceArea {
            left: 100.,
            top: 50.,
            right: 900.,
            bottom: 700.,
        };
        assert_eq!(
            contained_center(area, [300., 50., 900., 700.])
                .unwrap()
                .left,
            300.
        );
        assert!(contained_center(area, [98.75, 50., 900., 700.]).is_none());
        let rounded = contained_center(area, [300., 49.75, 900.5, 700.]).unwrap();
        assert_eq!((rounded.top, rounded.right), (50., 900.));
        assert!(contained_center(area, [300., 50., 300., 700.]).is_none());
        assert!(contained_center(area, [f32::NAN, 50., 900., 700.]).is_none());
    }
}

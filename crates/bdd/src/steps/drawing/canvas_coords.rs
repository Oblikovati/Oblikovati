// SPDX-License-Identifier: GPL-2.0-only
//! Drawing sheet screen-rectangle resolution and polled canvas-click helpers (#4301).

use super::{
    helpers::{
        click_dialog_button_live, click_widget_live, find_bounds, list_sheets,
        wait_for_dialog_button_enabled,
    },
    state_polling::poll_state_until,
};
use crate::{a11y::A11yNode, world::BddWorld};
use std::time::{Duration, Instant};

const SHEET_MARGIN_PX: f32 = 12.0;
const DEFAULT_RIBBON_H: f32 = 120.0;
const DEFAULT_STATUS_TAB_H: f32 = 48.0;
const POLL_INTERVAL: Duration = Duration::from_millis(50);

fn active_sheet_dims_mm(world: &BddWorld) -> [f64; 2] {
    let sheets = list_sheets(world);
    let active = sheets.iter().find(|s| s.active).or_else(|| sheets.first());
    active.map_or([420.0, 297.0], |s| {
        [s.width_mm.max(1.0), s.height_mm.max(1.0)]
    })
}

fn workspace_bounds(world: &BddWorld) -> [f32; 4] {
    let nodes = world.query_widgets().unwrap_or_default();
    let [wx, wy, ww, wh] = find_bounds(&nodes, |n| n.role == "frame").unwrap_or_else(|| {
        world
            .shell
            .os_window
            .as_ref()
            .expect("live OS window bounds")
            .bounds
    });
    let top = find_bounds(&nodes, |n| n.name == "Ribbon")
        .map_or(f32::from(wy) + DEFAULT_RIBBON_H, |b| f32::from(b[1] + b[3]));
    let left = model_browser_right(&nodes, wx, ww);
    let bottom = find_bounds(&nodes, |n| n.role == "status bar")
        .map_or(f32::from(wy + wh) - DEFAULT_STATUS_TAB_H, |b| {
            f32::from(b[1]) - 24.0
        });
    [left, top, f32::from(wx + ww), bottom]
}

/// Right edge of the Model browser panel, or its default docked width when not exposed.
fn model_browser_right(nodes: &[crate::a11y::A11yNode], wx: i16, ww: i16) -> f32 {
    let model_w = (f32::from(ww) * 0.25)
        .clamp(260.0, 480.0)
        .min(f32::from(ww) * 0.45);
    find_bounds(nodes, |n| n.name == "Model" && n.role.contains("panel"))
        .map_or(f32::from(wx) + model_w, |b| f32::from(b[0] + b[2]))
}

/// Compute `(min_px, max_px, dims_mm)` from the rendered `"Drawing Sheet Canvas"` AccessKit node
/// (falling back to `workspaces::sheet_rectangle` layout bounds only before first sheet draw).
fn sheet_screen_rect(world: &BddWorld) -> ([f32; 2], [f32; 2], [f64; 2]) {
    let dims = active_sheet_dims_mm(world);
    if let Ok(nodes) = world.query_widgets()
        && let Some([sx, sy, sw, sh]) = find_bounds(&nodes, |n| n.name == "Drawing Sheet Canvas")
        && sw > 0
        && sh > 0
    {
        let min_px = [f32::from(sx), f32::from(sy)];
        let max_px = [
            f32::from(sx.saturating_add(sw)),
            f32::from(sy.saturating_add(sh)),
        ];
        return (min_px, max_px, dims);
    }
    fallback_sheet_rect(world, dims)
}

/// Sheet rectangle letterboxed into the workspace, used only before the canvas node exists.
fn fallback_sheet_rect(world: &BddWorld, dims: [f64; 2]) -> ([f32; 2], [f32; 2], [f64; 2]) {
    let [left, top, right, bottom] = workspace_bounds(world);
    let ratio = dims[0] / dims[1];
    let avail_w = (right - left - 2.0 * SHEET_MARGIN_PX).max(1.0);
    let avail_h = (bottom - top - 2.0 * SHEET_MARGIN_PX).max(1.0);
    let width = f64::from(avail_w).min(f64::from(avail_h) * ratio) as f32;
    let height = (f64::from(width) / ratio) as f32;
    let min_x = left + (right - left - width) * 0.5;
    let min_y = top + (bottom - top - height) * 0.5;
    ([min_x, min_y], [min_x + width, min_y + height], dims)
}

/// Convert sheet coordinates `[x_mm, y_mm]` to live OS screen coordinates `[x_px, y_px]`.
pub(crate) fn sheet_mm_to_screen(world: &BddWorld, mm: [f64; 2]) -> [i16; 2] {
    let (min_px, max_px, dims) = sheet_screen_rect(world);
    let x = min_px[0] + (mm[0] / dims[0]) as f32 * (max_px[0] - min_px[0]);
    let y = max_px[1] - (mm[1] / dims[1]) as f32 * (max_px[1] - min_px[1]);
    [x.round() as i16, y.round() as i16]
}

/// How long one canvas click may take to surface its widget before the click is retried.
/// 600 ms was too short for hosted macOS arm64: a slow-but-registered pick was clicked again,
/// so the dimension tool saw a duplicate pick (#4301).
const CLICK_SETTLE_WINDOW: Duration = Duration::from_millis(1500);

fn poll_any_widget_briefly(world: &BddWorld, expected_widgets: &[&str]) -> bool {
    first_widget_within(world, expected_widgets, CLICK_SETTLE_WINDOW).is_some()
}

/// Retry `action` up to `max_attempts` times until `is_ready` returns true.
pub(crate) fn retry_with_state<T>(
    state: &mut T,
    max_attempts: usize,
    mut action: impl FnMut(&mut T),
    mut is_ready: impl FnMut(&T) -> bool,
) -> bool {
    for _ in 0..max_attempts {
        action(state);
        if is_ready(state) {
            return true;
        }
    }
    false
}

/// Left-click screen point `pos` until any widget in `expected` appears (retries on slow frames).
pub(crate) fn click_until_any_widget(world: &mut BddWorld, pos: [i16; 2], expected: &[&str]) {
    retry_with_state(
        world,
        4,
        |w| w.click_at(pos).expect("left-click drawing canvas"),
        |w| poll_any_widget_briefly(w, expected),
    );
}

/// Left-click screen point `pos` until `expected_widget` appears (retries on slow frames).
pub(crate) fn click_until_widget(world: &mut BddWorld, pos: [i16; 2], expected_widget: &str) {
    click_until_any_widget(world, pos, &[expected_widget]);
}

/// Double-click screen point `pos` until `expected_widget` appears (retries on slow frames).
pub(crate) fn double_click_until_widget(
    world: &mut BddWorld,
    pos: [i16; 2],
    expected_widget: &str,
) {
    retry_with_state(
        world,
        4,
        |w| w.double_click_at(pos).expect("double-click drawing canvas"),
        |w| poll_any_widget_briefly(w, &[expected_widget]),
    );
}

/// Right-click screen point `pos` until `expected_widget` appears (retries on slow frames).
pub(crate) fn right_click_until_widget(world: &mut BddWorld, pos: [i16; 2], expected_widget: &str) {
    retry_with_state(
        world,
        4,
        |w| w.right_click_at(pos).expect("right-click drawing canvas"),
        |w| poll_any_widget_briefly(w, &[expected_widget]),
    );
}

/// Click accessible widget `query` until any widget in `expected` appears, then return the
/// first match; panics with the expected names when none appear after bounded retries.
///
/// Slow hosted runners (macOS arm64, Linux `hash:1/4`) sometimes drop the first ribbon click
/// while the tab switch is still repainting, so a single click is not enough evidence (#4301).
pub(crate) fn click_widget_until_any_widget(
    world: &mut BddWorld,
    query: &str,
    expected: &[&str],
) -> String {
    for _ in 0..4 {
        if world.find_widget(query).is_ok() {
            world
                .click_widget(query)
                .unwrap_or_else(|e| panic!("click accessible widget {query:?}: {e}"));
        }
        if let Some(found) = first_widget_within(world, expected, CLICK_SETTLE_WINDOW) {
            return found.to_owned();
        }
    }
    panic!("clicking {query:?} 4 times never showed any of {expected:?}");
}

fn first_widget_within<'a>(world: &BddWorld, names: &[&'a str], wait: Duration) -> Option<&'a str> {
    let deadline = Instant::now() + wait;
    while Instant::now() < deadline {
        if let Some(found) = names.iter().find(|w| world.find_widget(w).is_ok()) {
            return Some(found);
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    None
}

/// Format up to 25 `role:name` summaries of accessible widgets for diagnostics.
pub(crate) fn format_widget_summary(nodes: &[A11yNode]) -> String {
    nodes
        .iter()
        .take(25)
        .map(|n| format!("{}:{}", n.role, n.name))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Return up to 25 `role:name` summaries of currently visible accessible widgets for diagnostics.
pub(crate) fn visible_widget_summary(world: &BddWorld) -> String {
    match world.query_widgets() {
        Ok(nodes) => format_widget_summary(&nodes),
        Err(err) => format!("<query_widgets error: {err}>"),
    }
}

/// Exact `(role, name)` accessibility target to verify absence after `Escape` (#4301).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EscapeDismissTarget {
    pub(crate) role: String,
    pub(crate) name: String,
}

/// Return whether `nodes` contains an accessible node matching both `role` and `name` exactly.
pub(crate) fn has_node_with_role_and_name(nodes: &[A11yNode], role: &str, name: &str) -> bool {
    let want_role = role.trim();
    let want_name = name.trim();
    !want_role.is_empty()
        && !want_name.is_empty()
        && nodes
            .iter()
            .any(|n| n.role == want_role && n.name.trim() == want_name)
}

fn node_absent_by_role_and_name(world: &BddWorld, role: &str, name: &str) -> bool {
    match world.query_widgets() {
        Ok(nodes) => !has_node_with_role_and_name(&nodes, role, name),
        Err(_) => false,
    }
}

fn click_if_dialog_open(world: &mut BddWorld, dialog: &str, button: &str) {
    if world.find_widget(dialog).is_err() {
        return;
    }
    click_dialog_button_live(world, button);
}

/// Click `button` up to 4 times until `dialog` disappears from the accessibility tree (#4301).
pub(crate) fn dismiss_dialog_with_button(world: &mut BddWorld, dialog: &str, button: &str) -> bool {
    let is_absent = |w: &BddWorld| w.find_widget(dialog).is_err();
    if poll_state_until(world, POLL_INTERVAL, is_absent, |ok| *ok) {
        return true;
    }
    retry_with_state(
        world,
        4,
        |w| click_if_dialog_open(w, dialog, button),
        |w| poll_state_until(w, CLICK_SETTLE_WINDOW, is_absent, |ok| *ok),
    )
}

/// Retry `Escape` up to 4 times until `(role, name)` disappears; returns whether it closed (#4301).
pub(crate) fn try_dismiss_node_with_escape(world: &mut BddWorld, role: &str, name: &str) -> bool {
    let is_absent = |w: &BddWorld| node_absent_by_role_and_name(w, role, name);
    if poll_state_until(world, POLL_INTERVAL, is_absent, |ok| *ok) {
        return true;
    }
    retry_with_state(
        world,
        4,
        |w| w.tap_key("Escape").expect("press Escape via OS input"),
        |w| poll_state_until(w, CLICK_SETTLE_WINDOW, is_absent, |ok| *ok),
    )
}

/// Poll until `(role, name)` disappears, retrying `Escape` when macOS drops a keystroke (#4301).
pub(crate) fn dismiss_widget_with_escape(world: &mut BddWorld, role: &str, name: &str) {
    let dismissed = try_dismiss_node_with_escape(world, role, name);
    assert!(
        dismissed,
        "expected accessible widget {role}:{name:?} to disappear after Escape; visible widgets: {}",
        visible_widget_summary(world)
    );
}

/// Focus `"File name"`, type `path`, wait for `"Open"` to enable, and confirm until `dialog` closes (#4301).
pub(crate) fn select_file_in_open_dialog(world: &mut BddWorld, dialog: &str, path: &str) {
    click_widget_live(world, "File name");
    world
        .type_text(path)
        .expect("type file path in Open dialog");
    wait_for_dialog_button_enabled(world, "Open", true);
    let closed = dismiss_dialog_with_button(world, dialog, "Open");
    assert!(
        closed,
        "confirming \"Open\" in {dialog:?} for {path:?} never closed it; visible widgets: {}",
        visible_widget_summary(world)
    );
}

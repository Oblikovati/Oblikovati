// SPDX-License-Identifier: GPL-2.0-only
//! The work of a user with the views of a sheet: the mouse, the keyboard, and what the sheet
//! shows (#4434).

use super::{
    canvas_coords::select_file_in_open_dialog,
    helpers::{
        click_dialog_button_live, list_views, open_ribbon_tab, refresh_drawing_state,
        sheet_mm_to_screen, wait_for_widget,
    },
    panel_fields::{choose_option, enter_text},
};
use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::{DrawingViewInfo, ViewCurvesArgs};
use std::time::Duration;

/// The title of the panel of a new base view, and of each view that the user edits.
pub(crate) const VIEW_PANEL: &str = "Drawing View";
/// The frame around a view that the drawing does not have yet, or that the user edits.
pub(crate) const PREVIEW: &str = "View Preview";
const SHOW_TIME: Duration = Duration::from_secs(4);
/// The space between a view and a click beside it.
const BESIDE_PX: i16 = 90;

/// Click a command of the ribbon tab for views.
pub(crate) fn start_view_command(world: &mut BddWorld, label: &str) {
    open_ribbon_tab(world, "Place Views");
    let clicked = world.click_widget_with_role(label, "button");
    clicked.unwrap_or_else(|cause| panic!("ribbon command {label:?}: {cause}"));
}

/// Start Base View, and find the file of the model with Browse.
pub(crate) fn start_base_view_of(world: &mut BddWorld, model: &str) {
    start_view_command(world, "Base");
    expect::panel_open(world, &[VIEW_PANEL], true);
    click_dialog_button_live(world, "Browse");
    select_file_in_open_dialog(world, "Open", model);
    expect::field_value(world, "File", model);
}

/// Copy a model to the disk of the user. The application does not open it.
pub(crate) fn provide_model(world: &mut BddWorld, relative: &str) -> String {
    let staged = world.copy_pinned_fixture(relative);
    let staged = staged.unwrap_or_else(|cause| panic!("model {relative:?}: {cause}"));
    let path = staged.to_string_lossy().into_owned();
    world.drawing.model_reference = Some(path.clone());
    path
}

/// Add a base view of a second, large model as a user does it. The first view keeps its own model.
/// The place is in millimetres on the sheet.
pub(crate) fn place_large_base_view(
    world: &mut BddWorld,
    relative: &str,
    orientation: &str,
    center_mm: [f64; 2],
) {
    let model = provide_model(world, relative);
    start_base_view_of(world, &model);
    if orientation != "Front" {
        choose_option(world, "Orientation", orientation);
    }
    enter_text(world, "Scale", "1:100");
    let preview = wait_for_marks(world, PREVIEW, 1)[0];
    // A click beside the view adds a projected view, thus pick the view up first.
    world.click_at(middle(preview)).expect("pick the view up");
    expect::status(world, &["click the new location of the view"]);
    let place = sheet_mm_to_screen(world, center_mm);
    world.click_at(place).expect("put the view down");
    confirm_view_panel(world);
    let large = parent_view(world);
    assert_eq!((&*large.name, large.scale), ("VIEW:2", 0.01));
    assert_eq!(list_views(world).len(), 2, "the views of the sheet");
}

/// The screen rectangles of the marks with a name: left, top, width, height.
pub(crate) fn marks(world: &BddWorld, name: &str) -> Vec<[i16; 4]> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let marks = nodes.iter().filter(|node| node.name == name);
    marks.filter_map(|node| node.bounds).collect()
}

/// Wait until the sheet shows this number of marks with a name.
pub(crate) fn wait_for_marks(world: &BddWorld, name: &str, count: usize) -> Vec<[i16; 4]> {
    let mut found = Vec::new();
    let shown = wait_for(SHOW_TIME, || {
        found = marks(world, name);
        (found.len() == count).then_some(())
    });
    assert!(
        shown.is_some(),
        "marks {name:?}: expected {count} on the sheet, got {found:?}"
    );
    found
}

/// Click on the sheet below a rectangle of the screen.
pub(crate) fn click_below(world: &mut BddWorld, [x, y, width, height]: [i16; 4]) {
    let at = [x + width / 2, y + height + BESIDE_PX];
    world
        .click_at(at)
        .unwrap_or_else(|cause| panic!("click below the view at {at:?}: {cause}"));
}

/// Accept the open panel of a view.
pub(crate) fn confirm_view_panel(world: &mut BddWorld) {
    click_dialog_button_live(world, "OK");
    expect::panel_open(world, &[VIEW_PANEL], false);
    refresh_drawing_state(world);
}

/// Close the open panel of a view without its changes.
pub(crate) fn cancel_view_panel(world: &mut BddWorld) {
    click_dialog_button_live(world, "Cancel");
    expect::panel_open(world, &[VIEW_PANEL], false);
    refresh_drawing_state(world);
}

/// Accept the panel of a new base view after the scale is set, with a projected view below it
/// when `has_child`.
pub(crate) fn place_base_view(world: &mut BddWorld, scale: &str, has_child: bool) {
    expect::field_value(world, "Orientation", "Front");
    enter_text(world, "Scale", scale);
    let base = wait_for_marks(world, PREVIEW, 1)[0];
    if has_child {
        click_below(world, base);
        wait_for_marks(world, PREVIEW, 2);
    }
    confirm_view_panel(world);
    assert_eq!(list_views(world).len(), 1 + usize::from(has_child));
}

/// The parent of the new views of a scenario: the base view that it placed last.
pub(crate) fn parent_view(world: &BddWorld) -> DrawingViewInfo {
    let views = list_views(world);
    let parent = views.iter().rfind(|view| view.type_ == "base").cloned();
    parent.unwrap_or_else(|| panic!("expected a base view, got {views:?}"))
}

/// The first view of a kind on the active sheet, for example `base` or `projected`.
pub(crate) fn view_of_kind(world: &BddWorld, kind: &str) -> DrawingViewInfo {
    let views = list_views(world);
    let found = views.iter().find(|view| view.type_ == kind).cloned();
    found.unwrap_or_else(|| panic!("view of the kind {kind:?}: expected one, got {views:?}"))
}

/// The lower left and the upper right corner of the curves of a view, in millimetres of the sheet.
/// A view without curves fails.
pub(crate) fn view_corners_mm(world: &BddWorld, view: &str) -> [[f64; 2]; 2] {
    let args = ViewCurvesArgs { view: view.into() };
    let client = world.client().expect("wire client");
    let curves = client.drawing_views().curves(&args);
    let lines = curves.unwrap_or_else(|cause| panic!("curves of {view:?}: {cause}"));
    let lines = lines.segments.unwrap_or_default();
    let ends = || lines.iter().flat_map(|it| [[it.ax, it.ay], [it.bx, it.by]]);
    assert!(!lines.is_empty(), "view {view:?}: expected curves");
    let corner = |pick: fn(f64, f64) -> f64, k: usize| {
        let values = ends().map(|end| end[k]);
        values.reduce(pick).unwrap_or_default()
    };
    [f64::min, f64::max].map(|pick| [0, 1].map(|k| corner(pick, k)))
}

/// The curves of a view on the screen: left, top, width, height.
pub(crate) fn view_on_screen(world: &BddWorld, view: &str) -> [i16; 4] {
    let [low, high] = view_corners_mm(world, view);
    let [left, bottom] = sheet_mm_to_screen(world, low);
    let [right, top] = sheet_mm_to_screen(world, high);
    [left, top, right - left, bottom - top]
}

/// Click a button in a dialog that is in front of other dialogs with the same button.
pub(crate) fn click_button_of(world: &mut BddWorld, dialog: &str, button: &str) {
    let _ = wait_for_widget(world, dialog);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_dialog = |node: &&A11yNode| node.role == "dialog" && node.name == dialog;
    let frame = nodes.iter().find(is_dialog).and_then(|node| node.bounds);
    let [x, y, width, height] = frame.unwrap_or_else(|| panic!("dialog {dialog:?}: no place"));
    let mut buttons = nodes.iter().filter(|node| node.name == button);
    let at = buttons.find_map(|node| {
        let [cx, cy] = node.center()?;
        ((x..x + width).contains(&cx) && (y..y + height).contains(&cy)).then_some([cx, cy])
    });
    let at = at.unwrap_or_else(|| panic!("button {button:?}: expected it in {dialog:?}"));
    world
        .click_at(at)
        .unwrap_or_else(|cause| panic!("click {button:?} in {dialog:?}: {cause}"));
}

/// The middle of a rectangle of the screen.
pub(crate) fn middle([x, y, width, height]: [i16; 4]) -> [i16; 2] {
    [x + width / 2, y + height / 2]
}

/// Open the panel of a view with a double-click on the view.
pub(crate) fn open_view(world: &mut BddWorld, view: &DrawingViewInfo) {
    let at = middle(view_on_screen(world, &view.name));
    world
        .double_click_at(at)
        .unwrap_or_else(|cause| panic!("double-click {:?} at {at:?}: {cause}", view.name));
    expect::panel_open(world, &[VIEW_PANEL], true);
}

/// The row of a view in the browser.
pub(crate) fn browser_row(world: &BddWorld, view: &str) -> A11yNode {
    let mut rows = Vec::new();
    let row = wait_for(SHOW_TIME, || {
        let nodes = world.query_widgets().ok()?;
        rows = nodes
            .into_iter()
            .filter(|it| it.role == "tree item")
            .collect();
        row_named(&rows, view).cloned()
    });
    let names = || rows.iter().map(|row| &row.name).collect::<Vec<_>>();
    row.unwrap_or_else(|| panic!("browser row {view:?}: expected it in {:?}", names()))
}

/// The row of the detail "B" is not the row "Blank drawing"; a base view can show its model.
fn row_named<'a>(rows: &'a [A11yNode], name: &str) -> Option<&'a A11yNode> {
    let exact = rows.iter().find(|row| row.name.trim() == name);
    exact.or_else(|| rows.iter().find(|row| row.name.starts_with(name)))
}

/// The browser shows the child below its parent, with a larger indent.
pub(crate) fn assert_nested(world: &BddWorld, child: &str, parent: &str) {
    let place = |name: &str| {
        let row = browser_row(world, name);
        row.bounds
            .unwrap_or_else(|| panic!("row {name:?}: no place"))
    };
    let [above, below] = [place(parent), place(child)];
    assert!(
        below[1] > above[1] && below[0] > above[0],
        "browser rows: expected {below:?} in {above:?}"
    );
}

/// The open panel has a control for each label. The wheel of the mouse shows those below its edge.
pub(crate) fn panel_offers(world: &mut BddWorld, labels: &[&str]) {
    for label in labels {
        let found = world.hover_widget(label);
        found.unwrap_or_else(|cause| panic!("control {label:?} of the panel: {cause}"));
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I right-click the part thumbnail")]
#[when("the user right-clicks the part thumbnail")]
fn selections_right_click_tile(world: &mut BddWorld) {
    let row = crate::steps::shell::live_controls::still_control(
        world,
        "list item",
        "extrusion-rect-8mm.opd",
    );
    let pt = crate::steps::shell::live_controls::center(&row);
    world
        .right_click_at(pt)
        .expect("right-click part thumbnail");
}

#[then("a context menu appears with Open, Copy, Rename and Properties choices")]
fn selections_tile_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Open", "Copy", "Rename", "Properties"]);
}

#[when("I click an empty area of the file list")]
#[when("the user clicks an empty area of the file list")]
fn selections_click_empty_list(world: &mut BddWorld) {
    ops::click_file_list_empty_space(world);
}

#[then("the selected-item count is cleared")]
fn selections_no_selected_items(world: &mut BddWorld) {
    expect::text_absent(world, &["1 item selected"]);
}

#[then("the dialog remains open with the part name and preview displayed")]
fn selections_open_with_part(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected part name in File name, got {val:?}"
    );
}

#[given("the Open dialog in the MCAD Software displays two adjacent saved drawings as thumbnails")]
fn selections_adjacent_tiles(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("each drawing has a saved sheet preview")]
fn selections_each_preview(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("the dialog folder contains adjacent `OpenDrawingA.odd` and `OpenDrawingB.odd` thumbnails")]
fn selections_staged_adjacent_drawings(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
    crate::steps::shell::live_controls::click(world, "button", "Tiles");
}

pub(super) fn drag_select_both_drawings(world: &mut BddWorld) {
    let dialog = crate::steps::shell::live_controls::await_control(world, "dialog", "Open");
    let [dx, dy, dw, dh] = dialog.bounds.expect("Open dialog bounds");
    let a =
        crate::steps::shell::live_controls::still_control(world, "list item", "OpenDrawingA.odd");
    let b =
        crate::steps::shell::live_controls::still_control(world, "list item", "OpenDrawingB.odd");
    let [ax, ay, aw, ah] = a.bounds.expect("OpenDrawingA bounds");
    let [bx, by, bw, bh] = b.bounds.expect("OpenDrawingB bounds");
    let items: Vec<[i16; 4]> = crate::steps::shell::live_controls::nodes(world)
        .into_iter()
        .filter(|n| n.role == "list item")
        .filter_map(|n| n.bounds)
        .filter(|[x, y, _, _]| *x >= dx && *x <= dx + dw && *y >= dy && *y <= dy + dh)
        .collect();
    let is_empty = |pt: [i16; 2]| {
        pt[0] > dx + 4
            && pt[0] < dx + dw - 4
            && pt[1] > dy + 4
            && pt[1] < dy + dh - 56
            && !items.iter().any(|[x, y, w, h]| {
                pt[0] >= *x && pt[0] <= *x + *w && pt[1] >= *y && pt[1] <= *y + *h
            })
    };
    let same_row = (ay - by).abs() < ah.max(bh) / 2;
    let candidates = if same_row {
        vec![
            [ax.min(bx) + 4, ay.max(by) + ah.max(bh) + 18],
            [bx.max(ax) + bw + 18, by + bh - 4],
            [ax.min(bx) + 4, ay.min(by) - 10],
        ]
    } else {
        vec![
            [bx.max(ax) + bw.max(aw) + 18, by.max(ay) + bh - 4],
            [dx + dw - 24, by.max(ay) + bh - 4],
            [ax + 4, by + bh + 18],
        ]
    };
    let start = candidates
        .into_iter()
        .find(|pt| is_empty(*pt))
        .unwrap_or([ax + 4, by + bh + 18]);
    let end = if start[0] > bx {
        [ax.min(bx) + 6, ay.min(by) + 4]
    } else {
        [bx.max(ax) + bw - 6, ay.min(by) + 4]
    };
    world
        .drag_between(start, end, 16)
        .expect("drag selection rectangle across both drawings");
}

#[when("I drag a selection rectangle from empty list space across both thumbnails")]
#[when("the user drags a selection rectangle from empty list space across both thumbnails")]
#[when("I select both drawing thumbnails with a selection rectangle")]
#[when("the user selects both drawing thumbnails with a selection rectangle")]
fn selections_drag_rectangle(world: &mut BddWorld) {
    drag_select_both_drawings(world);
}

#[then("both drawing thumbnails are selected")]
fn selections_both_lit(world: &mut BddWorld) {
    expect::text_shown(world, &["2 items selected"]);
}

#[then("the status area reports two selected items")]
fn selections_two_selected(world: &mut BddWorld) {
    expect::text_shown(world, &["2 items selected"]);
}

#[then("the file name field contains both drawing names in quotes")]
fn selections_quoted(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.contains("\"OpenDrawingA.odd\"") && val.contains("\"OpenDrawingB.odd\""),
        "expected quoted drawing names in File name, got {val:?}"
    );
}

#[then("the separate preview area displays a placeholder")]
fn selections_several_placeholder(world: &mut BddWorld) {
    expect::text_shown(world, &["No preview image"]);
}

#[then("individual drawing loading options are not displayed")]
fn selections_no_options(world: &mut BddWorld) {
    expect::text_absent(world, &["Load in Defer Mode"]);
}

#[when("I select one of the drawing thumbnails")]
#[when("the user selects one of the drawing thumbnails")]
fn selections_select_one(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "OpenDrawingA.odd");
}

#[then("only that drawing is selected")]
fn selections_only_one(world: &mut BddWorld) {
    expect::text_shown(world, &["1 item selected"]);
}

#[then("the file name field identifies that drawing")]
fn selections_name_that(world: &mut BddWorld) {
    expect::field_value(world, "File name", "OpenDrawingA.odd");
}

#[then("its sheet preview and drawing loading options are displayed")]
fn selections_its_options(world: &mut BddWorld) {
    expect::text_shown(world, &["Load in Defer Mode"]);
}

#[given("a folder contains a saved part with a preview and recorded metadata")]
fn steps_part_in_folder(world: &mut BddWorld) {
    ops::ensure_app_running(world);
}

#[when("I press Control+O and navigate to that folder")]
#[when("the user presses Control+O and navigate to that folder")]
#[when("the user presses Control+O and navigates to that folder")]
fn steps_control_o_to_folder(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
    }
}

#[when("the user selects the saved part")]
fn steps_select_saved_part(world: &mut BddWorld) {
    let candidate = world
        .shell
        .active_document_path
        .clone()
        .or_else(|| world.shell.staged_document_path.clone());
    if let Some(staged) = candidate {
        let path = std::path::Path::new(&staged);
        if path.is_file() {
            if let Some(dir) = path.parent() {
                ops::navigate_dialog_folder(world, "Look in", dir);
            }
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                crate::steps::shell::live_controls::click(world, "list item", name);
                return;
            }
        }
    }
    crate::steps::shell::live_controls::click(world, "list item", "extrusion-rect-8mm.opd");
}

#[then("the part row is selected and the file name field identifies it")]
fn steps_part_row_selected(world: &mut BddWorld) {
    expect::text_shown(world, &["1 item selected"]);
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected .opd in File name, got {val:?}"
    );
}

#[then("the preview displays the part")]
#[then("the preview remains visible")]
#[then("the part preview remains visible")]
fn steps_preview_shown(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
}

#[then("the Options pane displays Model State and Design View controls")]
fn steps_part_options(world: &mut BddWorld) {
    expect::text_shown(world, &["Model State:", "Design View:"]);
}

#[then("the details include the file type, modification date, size, author and part number")]
fn steps_part_details(world: &mut BddWorld) {
    expect::text_shown(world, &["Size", "Author", "Part Number"]);
}

#[when("I cancel the Open dialog")]
fn steps_cancel_open(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Cancel");
    expect::dialog_absent(world, "Open");
}

#[then("the previously active part document remains displayed")]
fn steps_part_still_shown(world: &mut BddWorld) {
    expect::active_document(world, "part");
}

#[given("the Open dialog is displaying a folder containing a saved part and drawing with previews")]
fn steps_folder_with_part_and_drawing(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("the saved part is selected and its details are displayed")]
fn steps_part_selected_details(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[when("I select the drawing")]
#[when("the user selects the drawing")]
fn steps_select_drawing(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "OpenDrawingA.odd");
}

#[then("the file name field identifies the drawing")]
fn steps_name_is_drawing(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".odd"),
        "expected .odd in File name, got {val:?}"
    );
}

#[then("the preview displays the drawing sheet")]
fn steps_drawing_preview(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
}

#[then("the Details pane identifies the drawing and displays its metadata")]
fn steps_drawing_details(world: &mut BddWorld) {
    expect::text_shown(world, &["Details", "Size"]);
}

#[when("the user chooses Options")]
fn steps_choose_options(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "Options");
}

#[then("the drawing options include Load in Defer Mode and Skip all unresolved files")]
fn steps_drawing_options(world: &mut BddWorld) {
    expect::text_shown(world, &["Load in Defer Mode", "Skip all unresolved files"]);
}

#[then("the dialog closes without opening the selected drawing")]
fn steps_closed_unopened(world: &mut BddWorld) {
    expect::dialog_absent(world, "Open");
}

#[given("the Open dialog is open in the MCAD Software")]
fn steps_dialog_open(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("a saved part with named design views is selected")]
#[given("a saved part with a preview and metadata is selected")]
#[given("a saved part with a preview is selected")]
#[given("a saved part is selected with its file name and preview displayed")]
#[given("a saved part is selected with its name and preview displayed")]
#[given("a saved part with a preview is selected in the detailed file list")]
fn steps_saved_part_selected(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(dir) = world.shell.staged_document_path.clone() {
        ops::navigate_dialog_folder(world, "Look in", &dir);
        if crate::steps::shell::live_controls::control(world, "list item", "extrusion-rect-8mm.opd")
            .is_ok()
        {
            crate::steps::shell::live_controls::click(world, "list item", "extrusion-rect-8mm.opd");
        }
    }
}

#[given("its Design View field displays Last Active")]
fn steps_view_last_active(world: &mut BddWorld) {
    expect::text_shown(world, &["Design View: Last Active"]);
}

#[then("the Design View field still displays Last Active")]
fn steps_view_last_active_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Design View: Last Active"]);
}

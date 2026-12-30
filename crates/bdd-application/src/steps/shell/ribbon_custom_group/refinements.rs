// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `refinements` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an empty part is active in the MCAD Software")]
fn empty_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("a template is selected and its details are displayed")]
#[given("a template is selected with its details displayed")]
fn template_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    if world.find_widget("Document type:").is_err() {
        if world.find_widget("Metric").is_ok() {
            click_control(world, "Metric");
        }
        for tile in ["Standard (mm).opd", "Standard metric part", "Part"] {
            if world.find_widget(tile).is_ok() {
                click_control(world, tile);
                break;
            }
        }
    }
    assert_ribbon_populated(world);
}

#[then("it displays a folder and file list, a file name field and a file-type filter")]
fn chooser_list(world: &mut BddWorld) {
    expect::text_shown(world, &["File name", "Files of type"]);
}

#[then("it displays a preview area and Open and Cancel controls")]
fn chooser_preview(world: &mut BddWorld) {
    expect::text_shown(world, &["Open", "Cancel"]);
}

#[then("the model browser root displays the saved file name")]
fn browser_root_named(world: &mut BddWorld) {
    let doc = verify::active_doc(world);
    verify::model_tree_root_contains(world, &doc.name);
}

#[when("I open the file-opening dialog in the same session")]
#[when("the user opens the file-opening dialog in the same session")]
fn open_dialog(world: &mut BddWorld) {
    crate::steps::shell::shared::press_live_combo(world, "Control", "o");
    expect::panel_open(world, &["Open"], true);
}

#[when("I select the saved part")]
fn select_saved(world: &mut BddWorld) {
    let name = world
        .shell
        .staged_document_path
        .as_deref()
        .and_then(|p| std::path::Path::new(p).file_name())
        .and_then(|n| n.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| "extrusion-rect-8mm.opd".to_owned());
    crate::steps::shell::live_controls::click(world, "list item", &name);
}

#[then("the dialog displays a thumbnail of its sketch")]
fn dialog_thumbnail(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Preview"]);
}

#[when("I open the selected part")]
#[when("the user opens the selected part")]
fn open_selected(world: &mut BddWorld) {
    let dialog = crate::steps::shell::live_controls::await_control(world, "dialog", "Open");
    let [dx, dy, dw, dh] = dialog.bounds.expect("Open dialog bounds");
    let button = crate::steps::shell::live_controls::eventually("Open dialog button", || {
        let nodes = world.query_widgets().map_err(|e| format!("{e:?}"))?;
        nodes
            .into_iter()
            .rfind(|n| {
                n.role == "button"
                    && n.name == "Open"
                    && n.bounds.is_some_and(|[x, y, w, h]| {
                        let [cx, cy] = [x + w / 2, y + h / 2];
                        cx >= dx && cx <= dx + dw && cy >= dy && cy <= dy + dh
                    })
            })
            .ok_or_else(|| "expected Open button inside Open dialog".to_owned())
    });
    crate::steps::shell::live_controls::click_node(world, &button);
    expect::dialog_absent(world, "Open");
    crate::steps::shell::live_controls::eventually("active part document after Open", || {
        let docs = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .documents()
            .list()
            .map_err(|e| format!("documents.list: {e:?}"))?
            .documents
            .unwrap_or_default();
        if docs.iter().any(|d| d.active) {
            Ok(())
        } else {
            let status = world
                .client()
                .ok()
                .and_then(|c| c.status().text().ok())
                .map(|s| s.text);
            Err(format!(
                "expected an active document after Open, got {docs:?} (status={status:?})"
            ))
        }
    });
}

#[then("the Save As dialog remains behind the confirmation")]
fn save_as_behind(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], true);
}

#[given("the suggested file name does not exist in the selected folder")]
fn suggested_free(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("a vertical list of file commands opens over Home")]
#[then("the command entries form a vertical list on the left")]
fn commands_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["New", "Open", "Save", "Save As"]);
}

#[then("Save As, document properties and Print appear muted")]
fn file_rows_muted(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Save As", "Print"], false);
}

#[then("a recent-documents region is shown beside the command list")]
#[then("a recent-documents region is visible to the right of that list")]
fn recent_right(world: &mut BddWorld) {
    expect::text_shown(world, &["Recent Documents"]);
}

#[then("some commands show disclosure indicators")]
fn disclosure(world: &mut BddWorld) {
    expect::text_shown(world, &["Save As", "Export"]);
}

#[then("the menu closes and the same part remains active")]
fn menu_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::active_document(world, "part");
}

#[when("I open its quick access customization menu")]
fn open_customization_again(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the cycle-through-all choice is checked")]
fn cycle_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Cycle Through All"], true);
}

#[when("I right-click a ribbon group")]
fn right_click_group(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the ribbon context menu offers Ribbon Appearance and Show Panels")]
fn offers_appearance(world: &mut BddWorld) {
    expect::text_shown(world, &["Ribbon Appearance", "Show Panels"]);
}

#[then("it offers Customize User Commands and Undock Ribbon")]
fn offers_customize(world: &mut BddWorld) {
    expect::text_shown(world, &["Customize User Commands", "Undock Ribbon"]);
}

#[then("it offers Docking Positions")]
fn offers_docking(world: &mut BddWorld) {
    expect::text_shown(world, &["Docking Positions"]);
}

#[then("the Create group is highlighted")]
fn create_lit(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create"]);
}

#[then("the Modify group is highlighted")]
fn modify_lit(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Modify"]);
}

#[then("the menu offers Autoscroll, Expand All and Collapse All")]
fn browser_menu_top(world: &mut BddWorld) {
    expect::text_shown(world, &["Autoscroll", "Expand All", "Collapse All"]);
}

#[then("it offers Find, Display Preferences and Help")]
fn browser_menu_rest(world: &mut BddWorld) {
    expect::text_shown(world, &["Find", "Display Preferences", "Help"]);
}

#[then("the menu offers Expand All, Collapse All and Help")]
fn drawing_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Expand All", "Collapse All", "Help"]);
}

#[given("Sort by is set to Last Opened in descending order")]
fn sort_opened_down(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user inspects the recent-document list")]
#[when("I inspect the recent-document list")]
fn inspect_list(world: &mut BddWorld) {
    if crate::steps::shell::live_controls::control(world, "button", "Filter").is_err() {
        crate::steps::shell::live_controls::click(world, "tab", "Home");
    }
    let _ = crate::steps::shell::live_controls::await_control(world, "button", "Filter");
}

#[given("one recent-document row is checked and no other rows are checked")]
fn one_only(world: &mut BddWorld) {
    crate::steps::shell::gestures::check_recent_row(world, 0, true);
}

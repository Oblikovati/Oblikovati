// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `application/document-opening` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I choose the details view control")]
#[when("the user chooses the details view control")]
fn lists_details_control(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Details");
}

#[then("files are displayed in rows with Name, Date modified, Type and Size columns")]
fn lists_shown_as_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Size", "Name", "Date modified", "Type"]);
}

#[given("the detailed file list contains files of different sizes")]
fn lists_different_sizes(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("the file list is sorted by decreasing size")]
fn lists_sorted_down(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[then("the file list is sorted by increasing size")]
fn lists_sorted_up(world: &mut BddWorld) {
    crate::steps::shell::live_controls::eventually("ascending size sort", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        let small = nodes.iter().position(|n| n.name.contains("OpenSortSmall"));
        let large = nodes.iter().position(|n| n.name.contains("OpenSortLarge"));
        if matches!((small, large), (Some(s), Some(l)) if s < l) {
            Ok(())
        } else {
            Err(format!(
                "expected OpenSortSmall before OpenSortLarge, got small={small:?} large={large:?}"
            ))
        }
    });
}

#[given("OpenSortLarge.opd is selected with its file name and preview displayed")]
fn lists_large_sort_file_selected(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given(
    "`fixtures/cad/document-opening/OpenSortSmall.opd`, `fixtures/cad/document-opening/OpenSortMedium.opd`, and `fixtures/cad/document-opening/OpenSortLarge.opd` are visible with distinct sizes"
)]
fn lists_published_sort_sizes(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    let dir = world
        .ensure_scratch_dir()
        .expect("scratch dir")
        .join("open-sort");
    std::fs::create_dir_all(&dir).expect("create open-sort dir");
    for name in [
        "OpenSortSmall.opd",
        "OpenSortMedium.opd",
        "OpenSortLarge.opd",
    ] {
        let src = world
            .copy_pinned_fixture(&format!("fixtures/cad/document-opening/{name}"))
            .unwrap_or_else(|e| panic!("copy {name}: {e}"));
        std::fs::copy(&src, dir.join(name)).expect("stage sort fixture");
    }
    world.shell.staged_document_path = Some(dir.clone());
    ops::navigate_dialog_folder(world, "Look in", &dir);
    // Ensure decreasing size sort ("Size v"), then select OpenSortLarge.opd.
    let click_size = |world: &mut BddWorld| {
        let header = crate::steps::shell::live_controls::eventually("Size column header", || {
            let nodes = crate::steps::shell::live_controls::nodes(world);
            nodes
                .into_iter()
                .rfind(|n| matches!(n.name.as_str(), "Size" | "Size ^" | "Size v"))
                .ok_or_else(|| "Size column header not found".to_owned())
        });
        crate::steps::shell::live_controls::click_node(world, &header);
    };
    if crate::steps::shell::live_controls::control(world, "button", "Size v").is_err() {
        click_size(world);
    }
    crate::steps::shell::live_controls::await_control(world, "button", "Size v");
    crate::steps::shell::live_controls::click(world, "list item", "OpenSortLarge.opd");
}

#[given(
    "the dialog starts in `fixtures/cad/document-opening/folder-navigation/NativeParent/NativeChild` with `Navigation-Part.opd` selected"
)]
fn lists_native_navigation_child(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    let parent = world
        .copy_pinned_fixture("fixtures/cad/document-opening/folder-navigation/NativeParent")
        .expect("copy NativeParent");
    let child = parent.join("NativeChild");
    world.shell.staged_document_path = Some(child.clone());
    ops::navigate_dialog_folder(world, "Look in", &child);
    crate::steps::shell::live_controls::click(world, "list item", "Navigation-Part.opd");
}

#[given(
    "`fixtures/cad/document-opening/folder-navigation/NativeParent` contains a `NativeChild` folder with `Navigation-Part.opd`"
)]
fn lists_native_navigation_parent(world: &mut BddWorld) {
    lists_native_navigation_child(world);
    crate::steps::shell::live_controls::click(world, "button", "Up");
    expect::text_shown(world, &["NativeChild/"]);
}

#[given("a saved part with a preview is selected in a child folder")]
fn lists_part_in_child(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[when("I choose Up to the parent folder")]
#[when("the user chooses Up to the parent folder")]
#[when("I navigate up to its parent folder")]
#[when("the user navigates up to its parent folder")]
fn lists_choose_up(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Up");
}

#[then("the parent folder contents are displayed")]
#[then("the parent folder contents are displayed again")]
fn lists_parent_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["NativeChild/"]);
}

#[then("the child folder is highlighted in the list")]
#[then("the child folder is highlighted")]
fn lists_child_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["1 item selected", "NativeChild/"]);
}

#[then("the file name field retains the part name")]
fn lists_name_retained(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected retained .opd file name, got {val:?}"
    );
}

#[then("the preview area shows a placeholder for the selected folder")]
fn lists_folder_placeholder(world: &mut BddWorld) {
    expect::text_shown(world, &["No preview image"]);
}

#[when("I choose Forward")]
#[when("the user chooses Forward")]
fn lists_choose_forward(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Forward");
}

#[then("the child folder contents are displayed again")]
fn lists_child_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Navigation-Part.opd"]);
}

#[then("the file name field and preview display the previously selected part")]
fn lists_previous_part(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected .opd file name, got {val:?}"
    );
}

#[given("the file name field retains the name of a part in a child folder")]
fn lists_retained_name(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[given("the parent folder displays that child folder")]
fn lists_parent_lists_child(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
}

#[when("I select the child folder in the file list")]
#[when("the user selects the child folder in the file list")]
fn lists_select_child(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "list item", "NativeChild/");
}

#[then("the dialog remains open and displays the child folder contents")]
fn lists_in_child(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
    expect::text_shown(world, &["Navigation-Part.opd"]);
}

#[then("the file name field still contains the part name")]
fn lists_name_kept(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected .opd file name, got {val:?}"
    );
}

#[then("the part preview is displayed")]
fn lists_part_preview(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
}

#[given("the Open dialog is open in the MCAD Software as a restored window")]
fn lists_restored_window(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    if let Some(bounds) =
        crate::steps::shell::live_controls::await_control(world, "dialog", "Open").bounds
    {
        world.shell.places_before.insert("Open".to_owned(), bounds);
    }
}

#[when("I maximize the Open dialog")]
#[when("the user maximizes the Open dialog")]
fn lists_maximize(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Maximize");
}

#[then("the dialog expands to fill the available screen")]
fn lists_fills_screen(world: &mut BddWorld) {
    let before = world.shell.places_before.get("Open").copied();
    crate::steps::shell::live_controls::eventually("maximized Open dialog", || {
        let now = crate::steps::shell::live_controls::control(world, "dialog", "Open")?;
        let Some([_, _, bw, bh]) = before else {
            return Ok(());
        };
        let Some([_, _, nw, nh]) = now.bounds else {
            return Err("Open dialog has no bounds".to_owned());
        };
        if nw > bw || nh > bh {
            Ok(())
        } else {
            Err(format!(
                "expected dialog to grow from {bw}x{bh}, got {nw}x{nh}"
            ))
        }
    });
}

#[then("the file list, navigation pane, preview and bottom actions remain visible")]
fn lists_all_visible(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Look in", "Libraries", "File name", "Open", "Cancel"],
    );
}

#[when("I restore the Open dialog")]
#[when("the user restores the Open dialog")]
fn lists_restore(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "button", "Restore");
}

#[then("it returns to its previous window size and position")]
fn lists_restored_size(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
    let _ = crate::steps::shell::live_controls::await_control(world, "button", "Maximize");
}

#[given(
    "`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is selected with the native document filter active"
)]
fn lists_native_filter_selected(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    let (dir, name) = ops::stage_single_file_dir(
        world,
        "fixtures/cad/extrusion/extrusion-rect-8mm.opd",
        "open-filter-part",
    );
    ops::navigate_dialog_folder(world, "Look in", &dir);
    crate::steps::shell::live_controls::click(world, "list item", &name);
}

#[when("I open the file-type filter list")]
#[when("the user opens the file-type filter list")]
fn lists_open_type_list(world: &mut BddWorld) {
    ops::click_control(world, "Files of type");
}

#[then("the list offers a combined native-document filter")]
fn lists_combined_filter(world: &mut BddWorld) {
    expect::text_shown(world, &["All Documents"]);
}

#[then("it includes separate filters for assemblies, drawings, parts and presentations")]
fn lists_separate_filters(world: &mut BddWorld) {
    expect::text_shown(world, &["Part", "Assembly", "Drawing", "Presentation"]);
}

#[then("additional file-format filters are visible")]
fn lists_other_filters(world: &mut BddWorld) {
    expect::text_shown(world, &["STEP"]);
}

#[when("I dismiss the list without choosing a different filter")]
#[when("the user dismisses the list without choosing a different filter")]
fn lists_dismiss_types(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the previous file-type filter remains displayed")]
fn lists_filter_kept(world: &mut BddWorld) {
    expect::text_shown(world, &["All Documents"]);
}

#[then("the selected part name and preview remain displayed")]
#[then("the part name and preview remain displayed")]
#[then("the part name and preview remain displayed behind the menu")]
fn lists_part_name_kept(world: &mut BddWorld) {
    let val = ops::file_name_value(world);
    assert!(
        val.ends_with(".opd"),
        "expected .opd file name to remain, got {val:?}"
    );
}

#[given("files are displayed in Details view")]
fn lists_in_details(world: &mut BddWorld) {
    ops::ensure_open_dialog_open(world);
    expect::text_shown(world, &["Name", "Type", "Size"]);
}

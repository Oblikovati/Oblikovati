// SPDX-License-Identifier: GPL-2.0-only
//! Tabs, docking, home/recent, QAT, and frame helpers delegating shared operations to
//! [`crate::steps::shell::shared`].

pub(super) use crate::steps::shell::live_controls;
pub(super) use crate::steps::shell::shared::{
    assert_a11y_active, assert_checkbox_unchecked, assert_no_duplicate_tabs,
    assert_no_modal_prompt, assert_ui_absent, assert_ui_contains_any, assert_zero_open_documents,
    click_control, ensure_app_running, ensure_open_document, list_documents,
    open_fixture_doc as open_fixture, open_recent_profile, press_live_chord, press_live_combo,
    right_click_control, tap_key,
};
use crate::world::BddWorld;
use oblikovati_api::wire::{ActivateViewTabArgs, SetDockableWindowVisibleArgs, ViewTabInfo};

pub(super) fn list_tabs(world: &BddWorld) -> Vec<ViewTabInfo> {
    world
        .client()
        .expect("wire client")
        .windows()
        .tabs()
        .expect("windows.tabs should succeed")
        .tabs
        .unwrap_or_default()
}

pub(super) fn show_home_workspace(world: &mut BddWorld) {
    ensure_app_running(world);
    if live_controls::control(world, "button", "Filter").is_err() {
        live_controls::click(world, "tab", "Home");
        let _ = live_controls::await_control(world, "button", "Filter");
    }
}

pub(super) fn activate_tab_index(world: &mut BddWorld, index: usize) {
    let tabs = list_tabs(world);
    let target = tabs
        .get(index)
        .or_else(|| tabs.first())
        .expect("expected at least one document tab");
    world
        .client()
        .expect("wire client")
        .windows()
        .activate_tab(&ActivateViewTabArgs {
            document: target.document,
        })
        .expect("windows.activateTab should succeed");
}

pub(super) fn activate_tab_matching(world: &mut BddWorld, needle: &str) {
    let tabs = list_tabs(world);
    let lower = needle.to_ascii_lowercase();
    let target = tabs
        .iter()
        .find(|t| t.title.to_ascii_lowercase().contains(&lower))
        .or_else(|| tabs.first())
        .expect("expected at least one document tab");
    world
        .client()
        .expect("wire client")
        .windows()
        .activate_tab(&ActivateViewTabArgs {
            document: target.document,
        })
        .expect("windows.activateTab should succeed");
}

pub(super) fn set_dockable_visible(world: &mut BddWorld, id: &str, visible: bool) {
    use oblikovati_api::{
        types::DOCK_RIGHT,
        wire::{DockableWindowSpec, SetDockableWindowArgs},
    };
    let existing = world
        .client()
        .expect("wire client")
        .dockable_windows()
        .list()
        .ok()
        .and_then(|r| r.windows)
        .unwrap_or_default();
    if !existing.iter().any(|w| w.id == id) {
        let title = match id {
            "appearance_browser" => "Appearance Browser",
            "material_browser" => "Material Browser",
            "log_panel" => "Log Panel",
            _ => id,
        };
        let window = DockableWindowSpec {
            id: id.to_owned(),
            title: title.to_owned(),
            dock: DOCK_RIGHT,
            visible,
            ..Default::default()
        };
        world
            .client()
            .expect("wire client")
            .dockable_windows()
            .set(&SetDockableWindowArgs { window })
            .expect("dockableWindows.set should succeed");
        return;
    }
    world
        .client()
        .expect("wire client")
        .dockable_windows()
        .set_visible(&SetDockableWindowVisibleArgs {
            id: id.to_owned(),
            visible,
        })
        .expect("dockableWindows.setVisible should succeed");
}

pub(super) fn assert_dockable_visible(world: &BddWorld, id: &str, expected: bool) {
    let wins = world
        .client()
        .expect("wire client")
        .dockable_windows()
        .list()
        .expect("dockableWindows.list should succeed")
        .windows
        .unwrap_or_default();
    let visible = wins.iter().any(|w| w.id == id && w.visible);
    assert_eq!(
        visible, expected,
        "dockable window {id:?}: expected visible={expected}, got {wins:?}"
    );
}

pub(super) fn assert_dockable_windows_available(world: &BddWorld, context: &str) {
    let res = world
        .client()
        .expect("wire client")
        .dockable_windows()
        .list()
        .expect("dockableWindows.list should succeed");
    assert!(
        res.windows.is_some(),
        "{context}: expected dockable windows list from host"
    );
}

pub(super) fn assert_active_doc_open(world: &BddWorld, context: &str) {
    let docs = list_documents(world);
    assert!(
        !docs.is_empty(),
        "{context}: expected at least one open document"
    );
}

pub(super) fn recent_row_checkboxes(world: &BddWorld) -> Vec<crate::a11y::A11yNode> {
    let mut boxes = live_controls::nodes(world);
    boxes.retain(|it| {
        it.role.contains("check")
            && it.name.starts_with("Select ")
            && it.name != crate::steps::shell::gestures::ALL_RECENT
    });
    boxes.sort_by_key(|it| it.bounds.map(|b| (b[1], b[0])));
    boxes
}

pub(super) fn assert_recent_extensions(world: &BddWorld, extensions: &[&str]) {
    live_controls::eventually("recent document extensions", || {
        let nodes = live_controls::nodes(world);
        let missing: Vec<&&str> = extensions
            .iter()
            .filter(|ext| !nodes.iter().any(|n| n.name.ends_with(**ext)))
            .collect();
        missing.is_empty().then_some(()).ok_or_else(|| {
            let names: Vec<&str> = nodes
                .iter()
                .filter(|n| n.name.starts_with("Select "))
                .map(|n| n.name.as_str())
                .collect();
            format!("expected extensions {extensions:?}, missing {missing:?}; rows={names:?}")
        })
    });
}

pub(super) fn assert_recent_checked_count(world: &BddWorld, min: usize, ext: Option<&str>) {
    live_controls::eventually("checked recent rows", || {
        let boxes = recent_row_checkboxes(world);
        let matching: Vec<&crate::a11y::A11yNode> = boxes
            .iter()
            .filter(|b| b.checked && ext.is_none_or(|e| b.name.ends_with(e)))
            .collect();
        (matching.len() >= min).then_some(()).ok_or_else(|| {
            let states: Vec<(&str, bool)> =
                boxes.iter().map(|b| (b.name.as_str(), b.checked)).collect();
            format!("expected >= {min} checked rows (ext={ext:?}), got {states:?}")
        })
    });
}

pub(super) fn assert_all_recent_checked(world: &BddWorld, expected: bool) {
    live_controls::eventually("all recent rows checked state", || {
        let boxes = recent_row_checkboxes(world);
        (!boxes.is_empty() && boxes.iter().all(|b| b.checked == expected))
            .then_some(())
            .ok_or_else(|| {
                let states: Vec<(&str, bool)> =
                    boxes.iter().map(|b| (b.name.as_str(), b.checked)).collect();
                format!("expected all rows checked={expected}, got {states:?}")
            })
    });
}

pub(super) fn check_recent_matching(
    world: &mut BddWorld,
    ext: Option<&str>,
    index: usize,
    target: bool,
) {
    let found = live_controls::eventually("matching recent row checkbox", || {
        let mut boxes = recent_row_checkboxes(world);
        if let Some(e) = ext {
            boxes.retain(|b| b.name.ends_with(e));
        }
        boxes.get(index).cloned().ok_or_else(|| {
            format!(
                "expected recent row index {index} (ext={ext:?}), got {}",
                boxes.len()
            )
        })
    });
    if found.checked != target {
        live_controls::click_node(world, &found);
        let name = found.name.clone();
        live_controls::eventually("recent row checkbox toggled", || {
            let box_now = live_controls::control(world, "check box", &name)?;
            (box_now.checked == target).then_some(()).ok_or_else(|| {
                format!(
                    "expected {name:?} checked={target}, got {}",
                    box_now.checked
                )
            })
        });
    }
}

pub(super) fn hover_recent_row(world: &mut BddWorld, ext: Option<&str>) {
    let target = live_controls::eventually("recent row to hover", || {
        let mut boxes = recent_row_checkboxes(world);
        if let Some(e) = ext {
            boxes.retain(|b| b.name.ends_with(e));
        }
        boxes
            .into_iter()
            .next()
            .ok_or_else(|| format!("no recent row found matching ext={ext:?}"))
    });
    let pos = live_controls::center(&target);
    world.hover_at(pos).expect("hover recent row");
    let _ = live_controls::await_control(world, "button", "...");
}

pub(super) fn open_recent_row_menu(world: &mut BddWorld, ext: Option<&str>) {
    hover_recent_row(world, ext);
    live_controls::click(world, "button", "...");
}

pub(super) fn enter_recent_search(world: &mut BddWorld, term: &str) {
    let field = live_controls::await_control(world, "text", "Search recent");
    live_controls::click_node(world, &field);
    press_live_combo(world, "ctrl", "a");
    tap_key(world, "BackSpace");
    world.type_text(term).expect("type recent search term");
    live_controls::eventually("search recent field updated", || {
        let now = live_controls::control(world, "text", "Search recent")?;
        (now.value == term)
            .then_some(())
            .ok_or_else(|| format!("expected Search recent value {term:?}, got {:?}", now.value))
    });
}

pub(super) fn search_recent(world: &mut BddWorld, term: &str) {
    enter_recent_search(world, term);
    live_controls::click(world, "button", "Search");
}

pub(super) fn ensure_home_list_view(world: &mut BddWorld) {
    show_home_workspace(world);
    let in_grid = live_controls::nodes(world)
        .iter()
        .any(|n| n.role == "button" && n.name.starts_with("Sort by "));
    if in_grid {
        live_controls::click(world, "button", "List View");
        let _ = live_controls::await_control(
            world,
            "check box",
            crate::steps::shell::gestures::ALL_RECENT,
        );
    }
}

pub(super) fn ensure_home_grid_view(world: &mut BddWorld) {
    show_home_workspace(world);
    let in_grid = live_controls::nodes(world)
        .iter()
        .any(|n| n.role == "button" && n.name.starts_with("Sort by "));
    if !in_grid {
        live_controls::click(world, "button", "Grid View");
        live_controls::eventually("Grid View Sort by button", || {
            live_controls::nodes(world)
                .into_iter()
                .find(|n| n.role == "button" && n.name.starts_with("Sort by "))
                .ok_or_else(|| "Sort by button not shown in Grid View".to_owned())
        });
    }
}

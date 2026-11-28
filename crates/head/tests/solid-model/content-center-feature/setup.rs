// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Content Center Feature scenarios (#3918).
use super::super::super::*;

pub(super) const PLACE_FEATURE_WINDOW: &str = "Place feature from Content Center";
pub(super) const ADVANCED_SEARCH_WINDOW: &str = "Advanced Search";
pub(super) const CATEGORIES_WINDOW: &str = "Categories";

pub(super) fn activate_native_project(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::super::scenario_root().join(relative);
    let location = world
        .app()
        .owner
        .load_desktop_project(&source)
        .unwrap_or_else(|error| panic!("content center project fixture {source:?}: {error}"));
    world.pump(Vec::new());
    let state = world.state();
    let active = state
        .projects
        .iter()
        .find(|project| project.location == location && project.active);
    assert!(
        active.is_some(),
        "expected native project {location:?} to be active, saw {:?}",
        state.projects
    );
}

pub(super) fn open_native_part(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::super::scenario_root().join(relative);
    let copy = world.scratch_folder().join("empty-part.opd");
    std::fs::copy(&source, &copy)
        .unwrap_or_else(|error| panic!("content center part fixture {source:?}: {error}"));
    world.open_fixture(&copy);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(
        world.state().document_type,
        Some(oblikovati_api::types::DOCUMENT_PART),
        "expected active native part document after opening {relative:?}"
    );
}

pub(super) fn click_feature_on_manage_insert(world: &mut ApplicationWorld) {
    world.click_text("Manage");
    world.pump(Vec::new());
    world.pump(Vec::new());
    if !world.frame.runs.iter().any(|run| run.text == "Feature")
        && let Some(insert) = world.frame.runs.iter().find(|run| run.text == "Insert")
    {
        let center = insert.center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    let feature = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == "Feature")
        .unwrap_or_else(|| {
            panic!(
                "expected Feature button on Manage Insert panel, saw {}",
                world.text()
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(feature));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_window_control(world: &mut ApplicationWorld, window: &str, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let (position, size) = super::super::super::diagnostics::window_geometry(window)
        .unwrap_or_else(|| panic!("expected a window {window:?}"));
    let center = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| {
            let c = run.center();
            run.text == squeezed
                && (0..2)
                    .all(|axis| c[axis] >= position[axis] && c[axis] <= position[axis] + size[axis])
        })
        .unwrap_or_else(|| {
            panic!(
                "expected {squeezed:?} in window {window:?}, which shows {:?}",
                world.window_text(window)
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn assert_window_open(world: &ApplicationWorld, title: &str) {
    assert!(
        super::super::super::diagnostics::window_geometry(title).is_some(),
        "expected {title:?} window to be open, saw {}",
        world.text()
    );
}

pub(super) fn assert_window_closed(world: &ApplicationWorld, title: &str) {
    assert!(
        super::super::super::diagnostics::window_geometry(title).is_none(),
        "expected {title:?} window to be closed, saw {}",
        world.text()
    );
}

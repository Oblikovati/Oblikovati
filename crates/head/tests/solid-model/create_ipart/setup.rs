// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Manage > Author > Create iPart (#3918).
use super::super::super::*;
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) const BROWSER_WINDOW: &str = "Model";
pub(super) const IPART_WINDOW: &str = "iPart Author";
pub(super) const OPTIONS_WINDOW: &str = "iPart Options";

pub(super) fn compact(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

pub(super) fn window_runs(window: &str) -> Vec<super::super::super::diagnostics::RenderedRun> {
    let Some((position, size)) = super::super::super::diagnostics::window_geometry(window) else {
        return Vec::new();
    };
    super::super::super::diagnostics::rendered_frame()
        .runs
        .into_iter()
        .filter(|run| {
            let center = run.center();
            (0..2).all(|axis| {
                center[axis] >= position[axis] && center[axis] <= position[axis] + size[axis]
            })
        })
        .collect()
}

pub(super) fn window_texts(window: &str) -> Vec<String> {
    window_runs(window)
        .into_iter()
        .map(|run| run.text)
        .collect()
}

pub(super) fn find_run_in_window(
    window: &str,
    label: &str,
) -> super::super::super::diagnostics::RenderedRun {
    let want = compact(label);
    let runs = window_runs(window);
    runs.iter()
        .find(|run| compact(&run.text) == want)
        .cloned()
        .unwrap_or_else(|| {
            let texts: Vec<_> = runs.iter().map(|r| r.text.as_str()).collect();
            panic!("missing {label:?} in window {window:?}, saw {texts:?}")
        })
}

pub(super) fn find_global_run(label: &str) -> super::super::super::diagnostics::RenderedRun {
    let want = compact(label);
    let runs = super::super::super::diagnostics::rendered_frame().runs;
    runs.iter()
        .find(|run| compact(&run.text) == want)
        .cloned()
        .unwrap_or_else(|| {
            let texts: Vec<_> = runs.iter().map(|r| r.text.as_str()).collect();
            panic!("missing global run {label:?}, saw {texts:?}")
        })
}

pub(super) fn click_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let center = find_run_in_window(window, label).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn right_click_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let center = find_run_in_window(window, label).center();
    world.right_click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_create_ipart_from_ribbon(world: &mut ApplicationWorld) {
    click_in_window(world, "##application-ribbon", "Manage");
    click_in_window(world, "##application-ribbon", "Create iPart");
    assert!(
        super::super::super::diagnostics::window_geometry(IPART_WINDOW).is_some(),
        "expected iPart Author dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn select_tab(world: &mut ApplicationWorld, tab: &str) {
    click_in_window(world, IPART_WINDOW, tab);
}

pub(super) fn add_item_with_transfer(world: &mut ApplicationWorld, label: &str) {
    click_in_window(world, IPART_WINDOW, label);
    click_in_window(world, IPART_WINDOW, ">>");
}

pub(super) fn first_member_name(world: &mut ApplicationWorld) -> String {
    let browser = world.state().browser.expect("active part browser");
    if let Some(factory) = &browser.ipart_factory {
        return factory.members[0].member_name.clone();
    }
    let stem = browser
        .name
        .strip_suffix(".opd")
        .or_else(|| browser.name.strip_suffix(".OPD"))
        .unwrap_or(&browser.name);
    format!("{stem}-01")
}

pub(super) fn second_member_name(world: &mut ApplicationWorld) -> String {
    let browser = world.state().browser.expect("active part browser");
    if let Some(factory) = &browser.ipart_factory
        && factory.members.len() >= 2
    {
        return factory.members[1].member_name.clone();
    }
    let stem = browser
        .name
        .strip_suffix(".opd")
        .or_else(|| browser.name.strip_suffix(".OPD"))
        .unwrap_or(&browser.name);
    format!("{stem}-02")
}

pub(super) fn click_popup_item(world: &mut ApplicationWorld, label: &str) {
    let center = find_global_run(label).center();
    let pt = super::super::super::diagnostics::pointer_pixels(center);
    world.desktop_click(pt);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn insert_row_from_menu(world: &mut ApplicationWorld) {
    let row_name = first_member_name(world);
    right_click_in_window(world, IPART_WINDOW, &row_name);
    click_popup_item(world, "Insert Row");
}

pub(super) fn set_second_row_fillet_suppress(world: &mut ApplicationWorld) {
    let runs: Vec<_> = window_runs(IPART_WINDOW)
        .into_iter()
        .filter(|run| compact(&run.text) == "Compute")
        .collect();
    assert!(
        runs.len() >= 2,
        "expected at least two Compute cells in iPart Author, got {runs:?}"
    );
    let second_center = runs[1].center();
    world.click(super::super::super::diagnostics::pointer_pixels(
        second_center,
    ));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let suppress_center = find_global_run("Suppress").center();
    world.click(super::super::super::diagnostics::pointer_pixels(
        suppress_center,
    ));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_edit_table_from_browser(world: &mut ApplicationWorld) {
    right_click_in_window(world, BROWSER_WINDOW, "Table");
    click_popup_item(world, "Edit Table");
    assert!(
        super::super::super::diagnostics::window_geometry(IPART_WINDOW).is_some(),
        "expected Edit Table to reopen iPart Author, saw {}",
        world.text()
    );
}

pub(super) fn ensure_browser_table_expanded(world: &mut ApplicationWorld) {
    let first = compact(&first_member_name(world));
    let already_visible = window_runs(BROWSER_WINDOW)
        .iter()
        .any(|run| compact(&run.text).contains(&first));
    if !already_visible {
        click_in_window(world, BROWSER_WINDOW, "Table");
    }
}

pub(super) fn activate_browser_member(world: &mut ApplicationWorld, member_name: &str) {
    let want = compact(member_name);
    let run = window_runs(BROWSER_WINDOW)
        .into_iter()
        .find(|run| compact(&run.text).contains(&want))
        .unwrap_or_else(|| panic!("missing browser member {member_name:?} in {}", world.text()));
    world.right_click(super::super::super::diagnostics::pointer_pixels(
        run.center(),
    ));
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_popup_item(world, "Activate");
}

pub(super) fn replace_focused_text(world: &mut ApplicationWorld, value: &str) {
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(value);
    world.pump(Vec::new());
}

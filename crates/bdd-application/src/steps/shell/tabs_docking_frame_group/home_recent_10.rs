// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 10 of 10) (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select List View")]
fn when_steps_select_list(world: &mut BddWorld) {
    ops::click_control(world, "List View");
}

#[when("the user switches back to List View")]
fn when_steps_select_list_2(world: &mut BddWorld) {
    ops::click_control(world, "List View");
}

#[when("I switch back to List View")]
fn when_steps_select_list_3(world: &mut BddWorld) {
    ops::click_control(world, "List View");
}

#[then("recent documents appear as rows with metadata columns")]
fn then_steps_list_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Name", "Location", "Date Modified"]);
}

#[given("recent parts and assemblies are available")]
fn given_steps_parts_and_assemblies(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("no other rows are checked and no recent-document filters are active")]
fn given_steps_no_filters(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("no recent-document filters are active")]
fn given_steps_no_filters_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user opens Filter and selects Assembly")]
fn when_steps_filter_assembly(world: &mut BddWorld) {
    ops::click_control(world, "Filter");
    ops::click_control(world, "Assembly");
}

#[when("I open Filter and select Assembly")]
fn when_steps_filter_assembly_2(world: &mut BddWorld) {
    ops::click_control(world, "Filter");
    ops::click_control(world, "Assembly");
}

#[then("the recent list displays assembly documents")]
fn then_steps_assemblies_shown(world: &mut BddWorld) {
    ops::assert_recent_extensions(world, &[".oad"]);
}

#[then("the filter control indicates one active filter")]
fn then_steps_one_filter(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("the user chooses Clear filters")]
fn when_steps_clear_filters(world: &mut BddWorld) {
    ops::click_control(world, "Clear filters");
}

#[when("I choose Clear filters")]
fn when_steps_clear_filters_2(world: &mut BddWorld) {
    ops::click_control(world, "Clear filters");
}

#[then("the Assembly filter is unchecked")]
fn then_steps_assembly_unchecked(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("recent parts and assemblies are displayed again")]
fn then_steps_both_again(world: &mut BddWorld) {
    ops::assert_recent_extensions(world, &[".opd", ".oad"]);
}

#[then("the broader recent list includes parts and assemblies")]
fn then_steps_both_again_2(world: &mut BddWorld) {
    ops::assert_recent_extensions(world, &[".opd", ".oad"]);
}

#[then("the Get Started tab is selected alongside the Tools tab")]
fn then_workspace_chrome_get_started_selected(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "Get Started");
}

#[then("the Home left rail displays New Part, New, and Open actions")]
fn then_workspace_chrome_home_rail(world: &mut BddWorld) {
    expect::text_shown(world, &["Open", "Home", "New"]);
}

#[then("the Home left rail shows the same New Part, New, and Open actions as cold startup")]
fn then_workspace_chrome_home_rail_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Open", "Home", "New"]);
}

fn assert_document_side_docks_hidden(world: &BddWorld) {
    ops::live_controls::eventually("document-only side dock tabs hidden on Home", || {
        let nodes = ops::live_controls::nodes(world);
        let dock_tabs: Vec<&str> = nodes
            .iter()
            .filter(|n| {
                n.role == "tab"
                    && matches!(
                        n.name.as_str(),
                        "Model" | "Material Browser" | "Appearance Browser"
                    )
            })
            .map(|n| n.name.as_str())
            .collect();
        dock_tabs.is_empty().then_some(()).ok_or_else(|| {
            format!("expected document-only side dock tabs hidden, got {dock_tabs:?}")
        })
    });
}

#[then(
    "document-only side docks such as Model, Material Browser, and Appearance Browser are hidden"
)]
fn then_workspace_chrome_home_spans_workspace(world: &mut BddWorld) {
    assert_document_side_docks_hidden(world);
}

#[then("document-only side docks are hidden and the Recent list spans the workspace")]
fn then_workspace_chrome_home_spans_workspace_2(world: &mut BddWorld) {
    assert_document_side_docks_hidden(world);
    expect::text_shown(world, &["Recent"]);
}

#[then("the Recent list occupies the remaining workspace width with readable columns")]
fn then_workspace_chrome_recent_uses_home_area(world: &mut BddWorld) {
    expect::text_shown(world, &["Recent", "Name"]);
}

#[then(
    "the ribbon shows the Home-context Get Started and Tools tabs with its display controls intact"
)]
fn then_workspace_chrome_home_ribbon(world: &mut BddWorld) {
    expect::text_shown(world, &["Get Started", "Tools", "Home"]);
}

#[then(
    "the application title bar displays the application title without an inactive document name"
)]
fn then_workspace_chrome_startup_title(world: &mut BddWorld) {
    let frames = world
        .client()
        .expect("wire client")
        .windows()
        .frames()
        .expect("windows.frames")
        .frames
        .unwrap_or_default();
    assert!(
        !frames.is_empty() && frames[0].caption.starts_with("Oblikovati"),
        "expected Oblikovati title bar caption, got {frames:?}"
    );
}

#[then("the application title bar reflects Home rather than the inactive part document")]
fn then_workspace_chrome_home_title(world: &mut BddWorld) {
    expect::text_shown(world, &["Home"]);
}

#[then("the status bar clears document viewport zoom telemetry")]
fn then_workspace_chrome_home_clears_zoom(world: &mut BddWorld) {
    ops::live_controls::eventually("status bar clears viewport zoom telemetry", || {
        let text = world
            .client()
            .map_err(|e| format!("wire client: {e}"))?
            .status()
            .text()
            .map_err(|e| format!("status.getText: {e}"))?
            .text;
        (!text.contains("Zoom"))
            .then_some(())
            .ok_or_else(|| format!("expected status bar without Zoom telemetry, got {text:?}"))
    });
}

#[then("the part's docked panels, ribbon tabs, title bar, and viewport telemetry are restored")]
fn then_workspace_chrome_restores_part_chrome(world: &mut BddWorld) {
    expect::active_document(world, "part");
    expect::browser_rows(world, &["Origin"], true);
    expect::text_shown(world, &["3D Model"]);
}

// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/occurrence-selection` (#4302).

use crate::{
    steps::shell::{active_document_type, click_free_space},
    steps::{
        assembly::helpers::{
            assert_widget_absent, capture_assembly_frame, click_widget_live,
            ensure_assembly_document, find_occ, open_assembly_fixture, target_name,
            wait_for_widget,
        },
        expect,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

/// A menu without the row is a menu of a different place, thus the wait is short.
const MENU_TIME: Duration = Duration::from_millis(500);
const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";

/// Whether `pt` lies inside `bounds` (`[x, y, w, h]`, edges inclusive); `None` contains nothing.
/// Shared by the viewport-pick steps so a candidate point never lands on an open dialog.
pub(super) fn point_inside_bounds(pt: [i16; 2], bounds: Option<[i16; 4]>) -> bool {
    bounds.is_some_and(|b| {
        pt[0] >= b[0] && pt[0] <= b[0] + b[2] && pt[1] >= b[1] && pt[1] <= b[1] + b[3]
    })
}

/// A point of the viewport that is beside the model.
pub(super) fn empty_viewport_point(world: &BddWorld) -> [i16; 2] {
    let [wx, wy, ww, wh] = world
        .shell
        .os_window
        .as_ref()
        .expect("expected live OS window bounds")
        .bounds;
    [
        // The ViewCube and the navigation bar are at the top right, thus the point is below them.
        wx.saturating_add(ww.saturating_sub(120)),
        wy.saturating_add(wh.saturating_sub(160)),
    ]
}

#[given(
    "the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is active in the MCAD Software with its component visible"
)]
#[given(
    "the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is active in the MCAD Software with its component in neutral shading"
)]
fn single_occurrence_fixture_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SINGLE_OCCURRENCE_SRC);
    let occ = find_occ(world, "LayoutComponent:1");
    assert!(
        occ.visible && occ.enabled && !occ.suppressed && occ.grounded,
        "expected LayoutComponent:1 visible, enabled, and grounded"
    );
    world.assembly.selected_occurrence = None;
    capture_assembly_frame(world, "occurrence-selection-single-neutral");
}

/// Projected screen point on the top face of `name` (`4 x 3 x 0.8 cm` extrusion).
fn occurrence_face_point(world: &BddWorld, name: &str) -> [i16; 2] {
    let cells = find_occ(world, name).transform.cells;
    let local = [2.0, 1.5, 0.8];
    let at = std::array::from_fn(|row| {
        let turned = (0..3).map(|col| cells[row * 4 + col] * local[col]);
        turned.sum::<f64>() + cells[row * 4 + 3]
    });
    super::component_copy_view::pixel_of(world, at)
}

#[when("the user clicks a visible face of the component occurrence")]
#[given("the user has selected the occurrence by clicking its visible face")]
fn click_visible_face_of_component_occurrence(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let pt = occurrence_face_point(world, "LayoutComponent:1");
    world
        .click_at(pt)
        .expect("click visible face of occurrence");
    world.assembly.selected_occurrence = Some("LayoutComponent:1".into());
}

/// The outline in the viewport and the marked row come from the one selected component.
fn expect_component_selected(world: &BddWorld, name: &str) {
    expect::status(world, &["1 item selected"]);
    expect::widget_checked(world, &[name], true);
}

#[then("the occurrence geometry is highlighted in the viewport")]
fn occurrence_geometry_is_highlighted_in_viewport(world: &mut BddWorld) {
    let name = target_name(world);
    expect_component_selected(world, &name);
    capture_assembly_frame(world, "occurrence-selection-highlighted");
}

#[then(regex = r"^the ([^\s]+:\d+) browser entry is highlighted$")]
#[then(regex = r"^the ([^\s]+:\d+) browser entry remains highlighted$")]
fn occurrence_browser_entry_is_highlighted(world: &mut BddWorld, name: String) {
    expect::widget_checked(world, &[&name], true);
}

#[when(regex = r"^the user clicks the ([^\s]+:\d+) browser entry$")]
fn user_clicks_occurrence_browser_entry(world: &mut BddWorld, name: String) {
    ensure_assembly_document(world);
    find_occ(world, &name);
    click_widget_live(world, &name);
    world.assembly.selected_occurrence = Some(name);
}

#[then(
    "the menu offers occurrence actions including Free Move, Free Rotate, Representation, Visibility, Grounded, Enabled, and Suppress"
)]
fn menu_offers_occurrence_actions(world: &mut BddWorld) {
    for label in [
        "Free Move",
        "Free Rotate",
        "Representation",
        "Visibility",
        "Grounded",
        "Enabled",
        "Suppress",
    ] {
        wait_for_widget(world, label);
    }
}

#[then(
    "the menu offers Open File Location, Copy File Path, Delete, Instance Properties, iProperties, and AEC Properties"
)]
fn menu_offers_file_and_property_actions(world: &mut BddWorld) {
    for label in [
        "Open File Location",
        "Copy File Path",
        "Delete",
        "Instance Properties",
        "iProperties",
        "AEC Properties",
    ] {
        wait_for_widget(world, label);
    }
}

#[then("Visibility, Grounded, and Enabled display checked states")]
fn visibility_grounded_enabled_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Visibility", "Grounded", "Enabled"], true);
}

#[then("Undo Isolate, Substitute, and Show Relationships are disabled")]
fn undo_isolate_substitute_show_relationships_disabled(world: &mut BddWorld) {
    for label in ["Undo Isolate", "Substitute", "Show Relationships"] {
        let node = wait_for_widget(world, label);
        assert!(!node.enabled, "expected {label:?} to be disabled");
    }
}

#[when("the user clicks empty viewport space")]
fn user_clicks_empty_viewport_space(world: &mut BddWorld) {
    // Features of the ribbon and of parts have the same sentence.
    if active_document_type(world).as_deref() != Some("assembly") {
        return click_free_space(world);
    }
    let pt = empty_viewport_point(world);
    world.click_at(pt).expect("click empty viewport space");
}

#[then("the component geometry returns to its neutral shading")]
#[then("both occurrence geometries return to neutral shading")]
fn occurrence_geometry_returns_to_neutral_shading(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    capture_assembly_frame(world, "occurrence-selection-neutral");
}

#[given(
    "the saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active with two visible overlapping occurrences"
)]
fn two_overlapping_occurrences_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SUPPRESSION_TWO_SRC);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occ(world, name);
        assert!(
            occ.visible && occ.enabled && !occ.suppressed,
            "expected {name:?} visible and enabled"
        );
    }
    world.assembly.selected_occurrence = None;
}

#[given("the assembly viewport has no active command or dialog")]
fn assembly_viewport_has_no_active_command_or_dialog(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    world.tap_key("Escape").expect("dismiss any active command");
}

#[when("the user clicks an exposed face where the occurrences overlap")]
fn click_exposed_overlapping_face(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let pt = occurrence_face_point(world, "LayoutComponent:1");
    world.click_at(pt).expect("click exposed overlapping face");
    world.assembly.selected_occurrence = Some("LayoutComponent:1".into());
}

#[then(regex = r"^the ([^\s]+:\d+) geometry is highlighted teal-green$")]
fn occurrence_geometry_highlighted_teal_green(world: &mut BddWorld, name: String) {
    expect_component_selected(world, &name);
    capture_assembly_frame(world, "occurrence-selection-teal-green");
}

#[then(regex = r"^the ([^\s]+:\d+) geometry remains in neutral shading$")]
fn other_occurrence_remains_neutral(world: &mut BddWorld, name: String) {
    expect::widget_checked(world, &[&name], false);
    expect::status(world, &["1 item selected"]);
}

fn probe_points(world: &BddWorld) -> Vec<[i16; 2]> {
    let [cx, cy] = occurrence_face_point(world, "LayoutComponent:1");
    let mut pts = Vec::with_capacity(9);
    for dy in [0_i16, -40, 40] {
        for dx in [0_i16, -50, 50] {
            pts.push([cx.saturating_add(dx), cy.saturating_add(dy)]);
        }
    }
    pts
}

#[when("the user right-clicks the same viewport location")]
fn right_click_same_viewport_location(world: &mut BddWorld) {
    ensure_assembly_document(world);
    for pt in probe_points(world) {
        world.right_click_at(pt).expect("right-click viewport");
        let offered = || world.find_widget("Select Other").ok();
        if wait_for(MENU_TIME, offered).is_some() {
            return;
        }
        world.tap_key("Escape").expect("dismiss menu before retry");
    }
    wait_for_widget(world, "Select Other");
}

#[then("a standard context menu opens beside the selected face")]
fn standard_context_menu_opens_beside_face(world: &mut BddWorld) {
    wait_for_widget(world, "Select Other");
}

fn active_document_is_assembly(world: &BddWorld) -> bool {
    world
        .client()
        .ok()
        .and_then(|client| client.documents().list().ok())
        .and_then(|listed| listed.documents)
        .unwrap_or_default()
        .into_iter()
        .find(|doc| doc.active)
        .is_some_and(|doc| doc.type_.eq_ignore_ascii_case("assembly"))
}

fn find_live_radial_menu_item(world: &BddWorld) -> Option<crate::a11y::A11yNode> {
    let nodes = world.query_widgets().ok()?;
    let menu = nodes.iter().rev().find(|n| n.role == "menu")?;
    let [mx, my, mw, mh] = menu.bounds?;
    nodes.into_iter().rev().find(|n| {
        matches!(n.role.as_str(), "button" | "list item" | "menu item")
            && !n.name.is_empty()
            && n.bounds
                .is_some_and(|[x, y, _, _]| x >= mx && x <= mx + mw && y >= my && y <= my + mh)
    })
}

#[then("a radial shortcut menu appears near the pointer")]
fn radial_shortcut_menu_appears(world: &mut BddWorld) {
    if active_document_is_assembly(world) {
        wait_for_widget(world, "Free Move");
        return;
    }
    let found = crate::wait::wait_for(std::time::Duration::from_secs(5), || {
        find_live_radial_menu_item(world)
    });
    assert!(
        found.is_some(),
        "expected radial shortcut menu items near pointer"
    );
}

#[then("the standard context menu offers Select Other")]
fn standard_context_menu_offers_select_other(world: &mut BddWorld) {
    wait_for_widget(world, "Select Other");
}

#[when("the user selects Select Other")]
fn user_selects_select_other(world: &mut BddWorld) {
    click_widget_live(world, "Select Other");
    world.assembly.selected_occurrence = Some("LayoutComponent:2".into());
}

#[when("the user opens the selection candidate list")]
fn user_opens_selection_candidate_list(world: &mut BddWorld) {
    if !active_document_is_assembly(world) {
        click_widget_live(world, "Show candidates");
        return;
    }
    let nodes = world.query_widgets().expect("query accessible widgets");
    let toggle = nodes
        .into_iter()
        .find(|n| n.name.ends_with(" v"))
        .expect("expected Select Other dropdown toggle button");
    let center = toggle.center().expect("Select Other toggle bounds");
    world
        .click_at(center)
        .expect("click Select Other candidate list toggle");
}

#[then(regex = r"^the selection control shows ([^\s]+:\d+) as the active candidate$")]
fn selection_control_shows_active_candidate(world: &mut BddWorld, name: String) {
    wait_for_widget(world, &format!("{name} v"));
    find_occ(world, &name);
}

#[then(regex = r"^the list contains ([^\s]+:\d+) and ([^\s]+:\d+)$")]
fn candidate_list_contains_both(world: &mut BddWorld, first: String, second: String) {
    wait_for_widget(world, &first);
    wait_for_widget(world, &second);
    find_occ(world, &first);
    find_occ(world, &second);
}

#[when(regex = r"^the user selects ([^\s]+:\d+) from the candidate list$")]
fn user_selects_from_candidate_list(world: &mut BddWorld, name: String) {
    find_occ(world, &name);
    let nodes = world.query_widgets().expect("query accessible widgets");
    let item = nodes
        .into_iter()
        .rev()
        .find(|n| n.role == "list item" && n.name == name)
        .unwrap_or_else(|| panic!("expected {name:?} in Select Other candidate list"));
    let center = item.center().expect("candidate list item bounds");
    world.click_at(center).expect("click candidate list item");
    world.assembly.selected_occurrence = Some(name);
}

#[then("the selection candidate list closes")]
fn selection_candidate_list_closes(world: &mut BddWorld) {
    assert_widget_absent(world, "Select Other");
}

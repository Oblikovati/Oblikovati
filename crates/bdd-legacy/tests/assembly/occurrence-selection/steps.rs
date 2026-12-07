// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/occurrence-selection`.
use super::assembly_document_basics::{
    assert_active_occurrence_count, assert_tab_active, fixture_path, norm, settle,
};
use super::common_occurrence_context_menu::{
    assert_command_checked, find_occurrence, occurrence_row_run, set_target_occurrence,
};
use super::*;
use cucumber::{given, then, when};
use std::cell::Cell;

const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";
const RIBBON_WINDOW: &str = "##application-ribbon";
const MODEL_WINDOW: &str = "Model";
const SELECT_OTHER_WINDOW: &str = "##assembly-select-other";

thread_local! {
    static LAST_FACE_PIXEL: Cell<Option<[i32; 2]>> = const { Cell::new(None) };
}

fn point_inside_window(pixel: [i32; 2], title: &str) -> bool {
    let Some(([x, y], [w, h])) = diagnostics::window_geometry(title) else {
        return false;
    };
    let min = diagnostics::pointer_pixels([x, y]);
    let max = diagnostics::pointer_pixels([x + w, y + h]);
    pixel[0] >= min[0] && pixel[0] <= max[0] && pixel[1] >= min[1] && pixel[1] <= max[1]
}

fn visible_face_candidates(world: &mut ApplicationWorld) -> Vec<[i32; 2]> {
    let triangles = world.app().window.scene_triangles.clone();
    let mut candidates = Vec::new();
    for tri in &triangles {
        let cx = (tri.positions[0][0] + tri.positions[1][0] + tri.positions[2][0]) as f64 / 3.0;
        let cy = (tri.positions[0][1] + tri.positions[1][1] + tri.positions[2][1]) as f64 / 3.0;
        let cz = (tri.positions[0][2] + tri.positions[1][2] + tri.positions[2][2]) as f64 / 3.0;
        let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, [cx, cy, cz])
        else {
            continue;
        };
        if pixel[0] > 260
            && pixel[1] > 160
            && !point_inside_window(pixel, MODEL_WINDOW)
            && !point_inside_window(pixel, RIBBON_WINDOW)
            && !candidates.contains(&pixel)
        {
            candidates.push(pixel);
        }
    }
    candidates
}

fn click_visible_occurrence_face(world: &mut ApplicationWorld, expected_name: &str) -> [i32; 2] {
    let expected_path = find_occurrence(world, expected_name).path;
    let candidates = visible_face_candidates(world);
    for pixel in candidates.into_iter().step_by(3).take(32) {
        world.click(pixel);
        settle(world);
        let browser = world.state().browser.expect("expected assembly browser");
        if browser.selected_occurrence.as_ref() == Some(&expected_path) {
            LAST_FACE_PIXEL.with(|cell| cell.set(Some(pixel)));
            set_target_occurrence(expected_name);
            return pixel;
        }
    }
    panic!("expected clicking a visible face to select {expected_name:?} ({expected_path:?})");
}

fn assert_browser_row_highlighted(world: &mut ApplicationWorld, name: &str) {
    let occ = find_occurrence(world, name);
    let browser = world.state().browser.expect("expected assembly browser");
    let highlighted = browser.selected_occurrence.as_ref() == Some(&occ.path)
        || browser.focused_occurrence.as_ref() == Some(&occ.path);
    assert!(
        highlighted,
        "expected browser entry {name:?} to be highlighted (selected={:?}, focused={:?})",
        browser.selected_occurrence, browser.focused_occurrence
    );
    let _ = occurrence_row_run(world, name);
}

fn assert_teal_green_viewport_highlight(world: &mut ApplicationWorld, name: &str) {
    let occ = find_occurrence(world, name);
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(
        browser.selected_occurrence.as_ref(),
        Some(&occ.path),
        "expected {name:?} to be selected in the assembly"
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    assert!(
        solid_visibility::visible_selected_face_fill(&capture, &windows),
        "expected {name:?} geometry to be highlighted teal-green in the viewport"
    );
}

fn assert_neutral_viewport_shading(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(
        browser.selected_occurrence.is_none(),
        "expected viewport occurrence selection to be cleared for neutral shading"
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    assert!(
        solid_visibility::visible_fixture_bounds(&capture, &windows).is_some(),
        "expected neutral shaded geometry in the assembly viewport"
    );
    assert!(
        !solid_visibility::visible_selected_face_fill(&capture, &windows)
            && !solid_visibility::visible_selected_fill(&capture, &windows),
        "expected no selection highlight remaining in the assembly viewport"
    );
}

fn find_popup_label<'a>(world: &'a ApplicationWorld, label: &str) -> &'a diagnostics::RenderedRun {
    let wanted = norm(label);
    world
        .frame
        .runs
        .iter()
        .find(|run| world.frame.is_popup_row(run) && norm(&run.text) == wanted)
        .unwrap_or_else(|| {
            let visible: Vec<_> = world
                .frame
                .runs
                .iter()
                .filter(|run| world.frame.is_popup_row(run))
                .map(|run| run.text.as_str())
                .collect();
            panic!("expected popup entry {label:?}; saw {visible:?}")
        })
}

fn open_single_occurrence(world: &mut ApplicationWorld) {
    let path = fixture_path(SINGLE_OCCURRENCE_SRC);
    world.open_fixture(&path);
    settle(world);
    assert_tab_active(world, "single-occurrence.oad");
    assert_active_occurrence_count(world, 1);
    let occ = find_occurrence(world, "LayoutComponent:1");
    assert!(
        !occ.hidden && !occ.disabled && !occ.suppressed && occ.grounded,
        "expected LayoutComponent:1 to start visible, enabled, and grounded"
    );
    set_target_occurrence("LayoutComponent:1");
    LAST_FACE_PIXEL.with(|cell| cell.set(None));
}

pub(super) fn click_empty_assembly_viewport(world: &mut ApplicationWorld) {
    let [left, top, right, bottom] = world.viewport_bounds().map(|side| side as i32);
    let border = 28;
    let corners = [
        [right - border, bottom - border],
        [right - border, top + border],
        [left + border, bottom - border],
        [left + border, top + border],
    ];
    let point = corners
        .into_iter()
        .find(|&p| !point_inside_window(p, MODEL_WINDOW) && !point_inside_window(p, RIBBON_WINDOW))
        .unwrap_or([right - border, bottom - border]);
    world.click(point);
    settle(world);
}

pub(super) fn assert_assembly_radial_menu(world: &ApplicationWorld) {
    let top = find_popup_label(world, "Open").center();
    let side = find_popup_label(world, "Constraint").center();
    assert!(
        top[0] < side[0] && top[1] < side[1],
        "expected radial shortcut menu layout around pointer; Open={top:?}, Constraint={side:?}"
    );
}

pub(super) fn open_assembly_candidate_list(world: &mut ApplicationWorld) {
    let so = world
        .state()
        .browser
        .and_then(|browser| browser.assembly_select_other)
        .expect("expected active Select Other state");
    let active_name = &so.candidates[so.active_index].0;
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| norm(&run.text).contains(&norm(active_name)) && norm(&run.text).ends_with('v'))
        .cloned()
        .unwrap_or_else(|| {
            panic!(
                "expected Select Other candidate toggle button for {active_name:?}; saw {:?}",
                world.window_text(SELECT_OTHER_WINDOW)
            )
        });
    world.click(diagnostics::pointer_pixels(run.center()));
    settle(world);
}

#[given(
    "the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is active in the MCAD Software with its component visible"
)]
#[given(
    "the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is active in the MCAD Software with its component in neutral shading"
)]
fn single_occurrence_fixture_active(world: &mut ApplicationWorld) {
    open_single_occurrence(world);
    assert_neutral_viewport_shading(world);
}

#[when("the user clicks a visible face of the component occurrence")]
#[given("the user has selected the occurrence by clicking its visible face")]
fn click_visible_face_of_component_occurrence(world: &mut ApplicationWorld) {
    let _ = click_visible_occurrence_face(world, "LayoutComponent:1");
}

#[then("the occurrence geometry is highlighted in the viewport")]
fn occurrence_geometry_is_highlighted_in_viewport(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(
        browser.selected_occurrence.is_some(),
        "expected an occurrence to be selected"
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    assert!(
        solid_visibility::visible_selected_face_fill(&capture, &windows)
            || solid_visibility::visible_selected_fill(&capture, &windows),
        "expected selected occurrence geometry to be highlighted in the viewport"
    );
}

#[then(regex = r"^the ([^\s]+:\d+) browser entry is highlighted$")]
#[then(regex = r"^the ([^\s]+:\d+) browser entry remains highlighted$")]
fn occurrence_browser_entry_is_highlighted(world: &mut ApplicationWorld, name: String) {
    assert_browser_row_highlighted(world, &name);
}

#[when(regex = r"^the user clicks the ([^\s]+:\d+) browser entry$")]
fn user_clicks_occurrence_browser_entry(world: &mut ApplicationWorld, name: String) {
    let row = occurrence_row_run(world, &name);
    world.click(diagnostics::pointer_pixels(row.center()));
    settle(world);
    set_target_occurrence(&name);
}

#[then(
    "the menu offers occurrence actions including Free Move, Free Rotate, Representation, Visibility, Grounded, Enabled, and Suppress"
)]
fn menu_offers_occurrence_actions(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::command_popup_open(),
        "expected occurrence context menu to be open"
    );
    for label in [
        "Free Move",
        "Free Rotate",
        "Representation",
        "Visibility",
        "Grounded",
        "Enabled",
        "Suppress",
    ] {
        let _ = find_popup_label(world, label);
    }
}

#[then(
    "the menu offers Open File Location, Copy File Path, Delete, Instance Properties, iProperties, and AEC Properties"
)]
fn menu_offers_file_and_property_actions(world: &mut ApplicationWorld) {
    for label in [
        "Open File Location",
        "Copy File Path",
        "Delete",
        "Instance Properties",
        "iProperties",
        "AEC Properties",
    ] {
        let _ = find_popup_label(world, label);
    }
}

#[then("Visibility, Grounded, and Enabled display checked states")]
fn visibility_grounded_enabled_checked(world: &mut ApplicationWorld) {
    for command in ["Visibility", "Grounded", "Enabled"] {
        assert_command_checked(world, command, true);
    }
}

#[then("Undo Isolate, Substitute, and Show Relationships are disabled")]
fn undo_isolate_substitute_show_relationships_disabled(world: &mut ApplicationWorld) {
    for label in ["Undo Isolate", "Substitute", "Show Relationships"] {
        let run = find_popup_label(world, label).clone();
        world.click(diagnostics::pointer_pixels(run.center()));
        settle(world);
        assert!(
            diagnostics::command_popup_open(),
            "expected disabled menu item {label:?} to leave context menu open"
        );
    }
}

#[then("the component geometry returns to its neutral shading")]
#[then("both occurrence geometries return to neutral shading")]
fn occurrence_geometry_returns_to_neutral_shading(world: &mut ApplicationWorld) {
    assert_neutral_viewport_shading(world);
}

#[given(
    "the saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active with two visible overlapping occurrences"
)]
fn two_overlapping_occurrences_active(world: &mut ApplicationWorld) {
    let path = fixture_path(SUPPRESSION_TWO_SRC);
    world.open_fixture(&path);
    settle(world);
    assert_tab_active(world, "suppression-two-occurrences.oad");
    assert_active_occurrence_count(world, 2);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occurrence(world, name);
        assert!(
            !occ.hidden && !occ.disabled && !occ.suppressed,
            "expected {name:?} to start visible and enabled"
        );
    }
    set_target_occurrence("LayoutComponent:1");
    LAST_FACE_PIXEL.with(|cell| cell.set(None));
}

#[given("the assembly viewport has no active command or dialog")]
fn assembly_viewport_has_no_active_command_or_dialog(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        state.assembly_placement.is_none()
            && state.assembly_free_move.is_none()
            && !state.transaction_open,
        "expected no active assembly command or dialog"
    );
}

#[when("the user clicks an exposed face where the occurrences overlap")]
fn click_exposed_overlapping_face(world: &mut ApplicationWorld) {
    let _ = click_visible_occurrence_face(world, "LayoutComponent:1");
}

#[then(regex = r"^the ([^\s]+:\d+) geometry is highlighted teal-green$")]
fn occurrence_geometry_highlighted_teal_green(world: &mut ApplicationWorld, name: String) {
    assert_teal_green_viewport_highlight(world, &name);
}

#[then(regex = r"^the ([^\s]+:\d+) geometry remains in neutral shading$")]
fn other_occurrence_remains_neutral(world: &mut ApplicationWorld, name: String) {
    let occ = find_occurrence(world, &name);
    let browser = world.state().browser.expect("expected assembly browser");
    assert_ne!(
        browser.selected_occurrence.as_ref(),
        Some(&occ.path),
        "expected {name:?} to remain unselected in neutral shading"
    );
}

#[when("the user right-clicks the same viewport location")]
fn right_click_same_viewport_location(world: &mut ApplicationWorld) {
    let pixel = LAST_FACE_PIXEL
        .with(Cell::get)
        .expect("expected previous viewport face pick location");
    world.right_click(pixel);
    settle(world);
}

#[then("a standard context menu opens beside the selected face")]
fn standard_context_menu_opens_beside_face(world: &mut ApplicationWorld) {
    let standard = find_popup_label(world, "Open File Location");
    let radial = find_popup_label(world, "Open");
    assert_ne!(
        standard.list, radial.list,
        "expected standard context menu and radial shortcut menu in distinct draw lists"
    );
    assert!(
        standard.maximum[1] < radial.minimum[1],
        "expected standard context menu above radial shortcut menu"
    );
}

#[then("the standard context menu offers Select Other")]
fn standard_context_menu_offers_select_other(world: &mut ApplicationWorld) {
    let _ = find_popup_label(world, "Select Other...");
}

#[when("the user selects Select Other")]
fn user_selects_select_other(world: &mut ApplicationWorld) {
    let run = find_popup_label(world, "Select Other...").clone();
    world.click(diagnostics::pointer_pixels(run.center()));
    settle(world);
}

#[then(regex = r"^the selection control shows ([^\s]+:\d+) as the active candidate$")]
fn selection_control_shows_active_candidate(world: &mut ApplicationWorld, name: String) {
    let so = world
        .state()
        .browser
        .and_then(|browser| browser.assembly_select_other)
        .expect("expected active Select Other control");
    assert!(so.control_open, "expected Select Other control to be open");
    assert_eq!(
        so.candidates.get(so.active_index).map(|(n, _)| n.as_str()),
        Some(name.as_str()),
        "expected active Select Other candidate {name:?}"
    );
    let text = world.window_text(SELECT_OTHER_WINDOW);
    assert!(
        norm(&text).contains(&norm(&name)),
        "expected Select Other control window to display {name:?}; saw {text:?}"
    );
}

#[then(regex = r"^the list contains ([^\s]+:\d+) and ([^\s]+:\d+)$")]
fn candidate_list_contains_both(world: &mut ApplicationWorld, first: String, second: String) {
    let so = world
        .state()
        .browser
        .and_then(|browser| browser.assembly_select_other)
        .expect("expected active Select Other state");
    assert!(
        so.list_open,
        "expected Select Other candidate list to be open"
    );
    let text = world.window_text(SELECT_OTHER_WINDOW);
    for expected in [&first, &second] {
        assert!(
            norm(&text).contains(&norm(expected)),
            "expected Select Other candidate list to contain {expected:?}; saw {text:?}"
        );
    }
}

#[when(regex = r"^the user selects ([^\s]+:\d+) from the candidate list$")]
fn user_selects_from_candidate_list(world: &mut ApplicationWorld, name: String) {
    let (pos, size) = diagnostics::window_geometry(SELECT_OTHER_WINDOW)
        .expect("expected visible Select Other candidate list window");
    let wanted = norm(&name);
    let run = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let c = run.center();
            c[0] >= pos[0]
                && c[0] <= pos[0] + size[0]
                && c[1] >= pos[1]
                && c[1] <= pos[1] + size[1]
                && norm(&run.text) == wanted
        })
        .max_by(|a, b| a.minimum[1].total_cmp(&b.minimum[1]))
        .cloned()
        .unwrap_or_else(|| {
            panic!(
                "expected candidate row {name:?} in Select Other list; saw {:?}",
                world.window_text(SELECT_OTHER_WINDOW)
            )
        });
    world.click(diagnostics::pointer_pixels(run.center()));
    settle(world);
}

#[then("the selection candidate list closes")]
fn selection_candidate_list_closes(world: &mut ApplicationWorld) {
    let list_open = world
        .state()
        .browser
        .and_then(|browser| browser.assembly_select_other)
        .is_some_and(|so| so.list_open);
    assert!(
        !list_open,
        "expected Select Other candidate list to close after choosing a candidate"
    );
}

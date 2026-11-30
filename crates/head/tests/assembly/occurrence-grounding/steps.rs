// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/occurrence-grounding`.
use super::assembly_document_basics::{
    assert_active_occurrence_count, assert_tab_active, fixture_path, norm, settle,
};
use super::common_occurrence_context_menu::{
    assert_command_checked, find_occurrence, occurrence_row_run, set_target_occurrence,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers};
use std::cell::RefCell;

const TWO_OCCURRENCES_UNGROUNDED_SRC: &str = "fixtures/cad/two-occurrences-ungrounded.oad";
const RIBBON_WINDOW: &str = "##application-ribbon";
const MODEL_WINDOW: &str = "Model";
const STATUS_BAR_WINDOW: &str = "##status-bar";

thread_local! {
    static BASELINE_BOUNDS: RefCell<Option<([usize; 2], [usize; 2])>> =
        const { RefCell::new(None) };
    static BASELINE_POSITIONS: RefCell<Vec<([f64; 3], [f64; 3])>> =
        const { RefCell::new(Vec::new()) };
}

fn record_viewport_baseline(world: &mut ApplicationWorld) {
    let capture = capture_framebuffer(&mut world.app().window.native);
    let bounds = observe_orientation_solid(&capture)
        .expect("expected visible shaded occurrence geometry in assembly viewport");
    BASELINE_BOUNDS.with(|cell| *cell.borrow_mut() = Some(bounds));
    let positions = scene_triangle_extents(world);
    BASELINE_POSITIONS.with(|cell| *cell.borrow_mut() = positions);
}

fn scene_triangle_extents(world: &mut ApplicationWorld) -> Vec<([f64; 3], [f64; 3])> {
    let tris = &world.app().window.scene_triangles;
    if tris.is_empty() {
        return Vec::new();
    }
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for tri in tris {
        for vertex in &tri.positions {
            for axis in 0..3 {
                let value = vertex[axis] as f64;
                if value < min[axis] {
                    min[axis] = value;
                }
                if value > max[axis] {
                    max[axis] = value;
                }
            }
        }
    }
    vec![(min, max)]
}

fn assert_viewport_unchanged(world: &mut ApplicationWorld) {
    let capture = capture_framebuffer(&mut world.app().window.native);
    let bounds = observe_orientation_solid(&capture)
        .expect("expected visible shaded occurrence geometry in assembly viewport");
    BASELINE_BOUNDS.with(|cell| {
        if let Some(expected) = *cell.borrow() {
            assert_eq!(
                bounds, expected,
                "expected occurrence viewport bounds to remain unchanged"
            );
        }
    });
    let current = scene_triangle_extents(world);
    BASELINE_POSITIONS.with(|cell| {
        let expected = cell.borrow();
        if !expected.is_empty() {
            assert_eq!(
                current.len(),
                expected.len(),
                "expected scene geometry count to remain unchanged"
            );
            for ((c_min, c_max), (e_min, e_max)) in current.iter().zip(expected.iter()) {
                for axis in 0..3 {
                    assert!(
                        (c_min[axis] - e_min[axis]).abs() < 1e-4
                            && (c_max[axis] - e_max[axis]).abs() < 1e-4,
                        "expected occurrence geometry to remain in its original position"
                    );
                }
            }
        }
    });
}

fn point_inside_window(pixel: [i32; 2], title: &str) -> bool {
    let Some(([x, y], [w, h])) = diagnostics::window_geometry(title) else {
        return false;
    };
    let min = diagnostics::pointer_pixels([x, y]);
    let max = diagnostics::pointer_pixels([x + w, y + h]);
    pixel[0] >= min[0] && pixel[0] <= max[0] && pixel[1] >= min[1] && pixel[1] <= max[1]
}

fn open_two_occurrences_ungrounded(world: &mut ApplicationWorld) {
    let path = fixture_path(TWO_OCCURRENCES_UNGROUNDED_SRC);
    world.open_fixture(&path);
    settle(world);
    assert_tab_active(world, "two-occurrences-ungrounded.oad");
    assert_active_occurrence_count(world, 2);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occurrence(world, name);
        assert!(
            !occ.hidden && !occ.disabled && !occ.suppressed && !occ.grounded,
            "expected {name:?} to start visible, enabled, and ungrounded"
        );
    }
    set_target_occurrence("LayoutComponent:1");
    record_viewport_baseline(world);
}

fn tooltip_text(world: &ApplicationWorld) -> String {
    let list = diagnostics::tooltip_draw_list()
        .expect("expected active Free Move tooltip draw list while hovering");
    world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == list)
        .map(|run| run.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[given(regex = r"^the ([^\s]+) occurrence is visible and listed in the browser$")]
fn occurrence_is_visible_and_listed(world: &mut ApplicationWorld, name: String) {
    let occ = find_occurrence(world, &name);
    assert!(
        !occ.hidden && !occ.suppressed,
        "expected occurrence {name:?} to be visible"
    );
    let _ = occurrence_row_run(world, &name);
    set_target_occurrence(&name);
    record_viewport_baseline(world);
}

#[given(regex = r"^the user has selected ([^\s]+) by clicking its visible face$")]
fn user_selected_occurrence_by_clicking_face(world: &mut ApplicationWorld, name: String) {
    let expected_path = find_occurrence(world, &name).path;
    let triangles = world.app().window.scene_triangles.clone();
    let mut candidates: Vec<[i32; 2]> = Vec::new();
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
    let mut selected = false;
    for pixel in candidates.into_iter().step_by(3).take(24) {
        world.click(pixel);
        settle(world);
        let browser = world.state().browser.expect("expected assembly browser");
        if browser.selected_occurrence.as_ref() == Some(&expected_path) {
            selected = true;
            break;
        }
    }
    assert!(
        selected,
        "expected clicking a visible face to select {name:?} ({expected_path:?})"
    );
    set_target_occurrence(&name);
}

#[then("Grounded is checked in the context menu")]
fn grounded_is_checked_in_context_menu(world: &mut ApplicationWorld) {
    assert_command_checked(world, "Grounded", true);
}

#[then("Grounded has no checkmark")]
fn grounded_has_no_checkmark(world: &mut ApplicationWorld) {
    assert_command_checked(world, "Grounded", false);
}

#[then("the selected occurrence remains visible in the viewport")]
fn selected_occurrence_remains_visible_in_viewport(world: &mut ApplicationWorld) {
    assert!(
        !diagnostics::command_popup_open(),
        "expected context menu to be closed"
    );
    let occ = find_occurrence(world, "LayoutComponent:1");
    assert!(
        !occ.hidden && !occ.suppressed,
        "expected selected occurrence to remain visible"
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    assert!(
        observe_orientation_solid(&capture).is_some(),
        "expected selected occurrence geometry to remain visible in viewport"
    );
}

#[given(
    "the saved assembly fixture \"fixtures/cad/two-occurrences-ungrounded.oad\" is active in the MCAD Software with two visible overlapping occurrences"
)]
fn two_occurrences_ungrounded_overlapping_active(world: &mut ApplicationWorld) {
    open_two_occurrences_ungrounded(world);
}

#[given("no occurrence is selected and no command is active")]
fn no_occurrence_selected_no_command_active(world: &mut ApplicationWorld) {
    let state = world.state();
    let browser = state.browser.expect("expected assembly browser");
    assert!(
        browser.selected_occurrence.is_none(),
        "expected no occurrence selected"
    );
    assert!(
        state.assembly_free_move.is_none(),
        "expected no Free Move command active"
    );
}

#[when("the user hovers over Free Move in the Assemble ribbon Position panel")]
fn hover_free_move_in_assemble_ribbon(world: &mut ApplicationWorld) {
    let center = world.run_in_window(RIBBON_WINDOW, "FreeMove").center();
    let point = diagnostics::pointer_pixels(center);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: point,
        modifiers: ViewportModifiers::default(),
    })]);
    settle(world);
}

#[then("the tooltip identifies the command as \"Free Move (V)\"")]
fn tooltip_identifies_free_move_v(world: &mut ApplicationWorld) {
    let text = tooltip_text(world);
    assert!(
        norm(&text).contains(&norm("Free Move (V)")),
        "expected tooltip to identify \"Free Move (V)\"; saw {text:?}"
    );
}

#[then(
    "the tooltip describes an unconstrained move that displays relationship dependencies as an elastic band"
)]
fn tooltip_describes_unconstrained_move_elastic_band(world: &mut ApplicationWorld) {
    let text = tooltip_text(world);
    let normalized = norm(&text).to_ascii_lowercase();
    assert!(
        normalized.contains("move")
            && normalized.contains(&norm("without applying relationships"))
            && normalized.contains(&norm("elastic band"))
            && normalized.contains(&norm("relationship dependencies")),
        "expected tooltip to describe unconstrained move and elastic band relationship dependencies; saw {text:?}"
    );
}

#[then("both occurrences remain visible and unchanged in the viewport")]
fn both_occurrences_remain_visible_and_unchanged(world: &mut ApplicationWorld) {
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occurrence(world, name);
        assert!(
            !occ.hidden && !occ.suppressed,
            "expected {name:?} to remain visible"
        );
    }
    assert_viewport_unchanged(world);
}

#[given(
    "the saved two-occurrence assembly fixture \"fixtures/cad/two-occurrences-ungrounded.oad\" is active in the MCAD Software with no command active"
)]
fn two_occurrences_ungrounded_no_command_active(world: &mut ApplicationWorld) {
    open_two_occurrences_ungrounded(world);
    assert!(
        world.state().assembly_free_move.is_none(),
        "expected no Free Move command active"
    );
}

#[given(regex = r"^([^\s]+) and ([^\s]+) are visible and listed in the assembly browser$")]
fn two_occurrences_visible_and_listed(world: &mut ApplicationWorld, first: String, second: String) {
    for name in [&first, &second] {
        let occ = find_occurrence(world, name);
        assert!(
            !occ.hidden && !occ.suppressed,
            "expected {name:?} to be visible"
        );
        let _ = occurrence_row_run(world, name);
    }
    set_target_occurrence(&first);
}

#[given(regex = r"^([^\s]+) is not grounded$")]
fn occurrence_is_not_grounded(world: &mut ApplicationWorld, name: String) {
    let occ = find_occurrence(world, &name);
    assert!(!occ.grounded, "expected {name:?} to start ungrounded");
    set_target_occurrence(&name);
}

#[then(regex = r"^([^\s]+) remains visible in the viewport$")]
fn named_occurrence_remains_visible_in_viewport(world: &mut ApplicationWorld, name: String) {
    assert!(
        !diagnostics::command_popup_open(),
        "expected context menu to be closed"
    );
    let occ = find_occurrence(world, &name);
    assert!(
        !occ.hidden && !occ.suppressed,
        "expected {name:?} to remain visible"
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    assert!(
        observe_orientation_solid(&capture).is_some(),
        "expected {name:?} geometry to remain visible in viewport"
    );
}

#[when("the user chooses Free Move from the occurrence context menu")]
fn user_chooses_free_move_from_occurrence_context_menu(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::command_popup_open(),
        "expected occurrence context menu to be open before choosing Free Move"
    );
    let popup_list = world.run("Grounded").list;
    let wanted = norm("Free Move");
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| run.list == popup_list && norm(&run.text) == wanted)
        .cloned()
        .unwrap_or_else(|| {
            let items: Vec<_> = world
                .frame
                .runs
                .iter()
                .filter(|run| run.list == popup_list)
                .map(|run| run.text.as_str())
                .collect();
            panic!("expected Free Move in occurrence context menu; saw {items:?}")
        });
    let point = diagnostics::pointer_pixels(run.center());
    world.click(point);
    settle(world);
}

#[then("the status bar displays \"Cannot drag ground component\"")]
fn status_bar_displays_cannot_drag_ground_component(world: &mut ApplicationWorld) {
    let status = world.window_text(STATUS_BAR_WINDOW);
    assert!(
        norm(&status).contains(&norm("Cannot drag ground component")),
        "expected status bar to display \"Cannot drag ground component\"; saw {status:?}"
    );
}

#[then("the Free Move ribbon command is no longer active")]
fn free_move_ribbon_command_no_longer_active(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        state.assembly_free_move.is_none(),
        "expected Free Move ribbon command to be inactive; got {:?}",
        state.assembly_free_move
    );
}

#[then("both occurrence geometries remain in their original viewport positions")]
fn both_occurrence_geometries_remain_in_original_positions(world: &mut ApplicationWorld) {
    assert_viewport_unchanged(world);
}

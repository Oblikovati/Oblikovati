// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/occurrence-suppression`.
use super::assembly_document_basics::{assert_viewport_empty, norm, settle};
use super::assembly_occurrence_visibility::baseline_triangles;
use super::common_occurrence_context_menu::{
    assert_command_checked, find_occurrence, occurrence_row_run,
};
use super::*;
use cucumber::{then, when};

const SUPPRESSION_NOTICE: &str = "Suppression";

fn assert_suppression_notice_open(world: &ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(SUPPRESSION_NOTICE).is_some(),
        "expected modal window {SUPPRESSION_NOTICE:?} to be open"
    );
    let text = world.window_text(SUPPRESSION_NOTICE);
    assert!(
        norm(&text).contains(&norm("Important!")),
        "expected {SUPPRESSION_NOTICE:?} notice to show Important!; saw {text:?}"
    );
}

#[then("Suppress has no checkmark")]
fn suppress_has_no_checkmark(world: &mut ApplicationWorld) {
    assert_command_checked(world, "Suppress", false);
}

#[then("the Suppression notice opens")]
#[then("the Suppression notice opens again")]
fn suppression_notice_opens(world: &mut ApplicationWorld) {
    assert_suppression_notice_open(world);
}

#[then("the notice says suppressed components do not participate in the Bill of Materials")]
fn notice_says_suppressed_excluded_from_bom(world: &mut ApplicationWorld) {
    assert_suppression_notice_open(world);
    let text = world.window_text(SUPPRESSION_NOTICE);
    assert!(
        norm(&text).to_ascii_lowercase().contains(
            &norm("suppressed components do not participate in the Bill of Materials")
                .to_ascii_lowercase()
        ),
        "expected Suppression notice to explain BOM exclusion; saw {text:?}"
    );
}

#[then("the notice shows \"Always show this message\"")]
fn notice_shows_always_show_this_message(world: &mut ApplicationWorld) {
    assert_suppression_notice_open(world);
    let text = world.window_text(SUPPRESSION_NOTICE);
    assert!(
        norm(&text).contains(&norm("Always show this message")),
        "expected Suppression notice to show \"Always show this message\"; saw {text:?}"
    );
}

#[when("the user accepts the Suppression notice")]
fn user_accepts_suppression_notice(world: &mut ApplicationWorld) {
    assert_suppression_notice_open(world);
    let ok = world.run_in_window(SUPPRESSION_NOTICE, "OK").center();
    world.click(diagnostics::pointer_pixels(ok));
    settle(world);
}

#[then("the notice closes")]
fn notice_closes(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(SUPPRESSION_NOTICE).is_none(),
        "expected modal window {SUPPRESSION_NOTICE:?} to close after acceptance"
    );
}

#[then("the browser entry appears dimmed")]
fn browser_entry_appears_dimmed(world: &mut ApplicationWorld) {
    let occ = find_occurrence(world, "LayoutComponent:1");
    assert!(
        occ.suppressed,
        "expected LayoutComponent:1 to be suppressed"
    );
    let dimmed = occurrence_row_run(world, "LayoutComponent:1");
    let normal = occurrence_row_run(world, "LayoutComponent:2");
    assert_ne!(
        dimmed.color, normal.color,
        "expected suppressed browser row LayoutComponent:1 to appear dimmed relative to LayoutComponent:2"
    );
}

#[then(regex = r"^the shaded geometry for ([^\s]+) is absent from the viewport$")]
fn shaded_geometry_for_occurrence_is_absent(world: &mut ApplicationWorld, name: String) {
    assert!(
        !diagnostics::command_popup_open(),
        "expected context menu to be closed"
    );
    let occ = find_occurrence(world, &name);
    assert!(
        occ.suppressed,
        "expected occurrence {name:?} to be suppressed"
    );
    let visible_count = world
        .state()
        .browser
        .map(|browser| {
            browser
                .occurrences
                .iter()
                .filter(|row| !row.hidden && !row.suppressed)
                .count()
        })
        .unwrap_or(0);
    let current_triangles = world.app().window.scene_triangles.len();
    if visible_count == 0 {
        assert_eq!(
            current_triangles, 0,
            "expected no shaded scene triangles when all occurrences are suppressed"
        );
        assert_viewport_empty(world);
    } else {
        let baseline = baseline_triangles();
        assert!(
            current_triangles > 0 && (baseline == 0 || current_triangles < baseline),
            "expected suppressing {name:?} to remove its shaded geometry (triangles {current_triangles} vs baseline {baseline})"
        );
        let capture = capture_framebuffer(&mut world.app().window.native);
        assert!(
            observe_orientation_solid(&capture).is_some(),
            "expected remaining visible occurrence geometry to stay shaded in viewport"
        );
    }
}

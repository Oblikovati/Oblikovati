// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/occurrence-visibility` (#4302).

use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, capture_assembly_frame, click_widget_live, find_occ,
        open_assembly_fixture, part_menu_tells, refresh_assembly_state, target_name,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";

fn assert_occ_hidden(world: &mut BddWorld, name: &str) {
    assert_widget_absent(world, "Open File Location");
    let occ = find_occ(world, name);
    assert!(
        !occ.visible && !occ.suppressed,
        "expected {name:?} hidden and unsuppressed"
    );
    capture_assembly_frame(world, "occurrence-visibility-hidden");
}

fn assert_occ_visible(world: &mut BddWorld, name: &str) {
    assert_widget_absent(world, "Open File Location");
    let occ = find_occ(world, name);
    assert!(
        occ.visible && !occ.suppressed,
        "expected {name:?} visible and unsuppressed"
    );
    capture_assembly_frame(world, "occurrence-visibility-visible");
}

#[given(
    "a disposable working copy of \"fixtures/cad/single-occurrence.oad\" with one visible occurrence is active in the MCAD Software"
)]
fn disposable_single_occurrence_visible_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SINGLE_OCCURRENCE_SRC);
    let occ = find_occ(world, "LayoutComponent:1");
    assert!(
        occ.visible && occ.enabled && !occ.suppressed,
        "expected LayoutComponent:1 visible and enabled"
    );
    world.assembly.selected_occurrence = Some("LayoutComponent:1".into());
    capture_assembly_frame(world, "occurrence-visibility-single-baseline");
}

#[given(
    "the saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active in the MCAD Software with two visible overlapping occurrences"
)]
fn saved_two_overlapping_occurrences_visibility_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SUPPRESSION_TWO_SRC);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occ(world, name);
        assert!(
            occ.visible && occ.enabled && !occ.suppressed,
            "expected {name:?} visible and enabled"
        );
    }
    world.assembly.selected_occurrence = Some("LayoutComponent:1".into());
    capture_assembly_frame(world, "occurrence-visibility-two-baseline");
}

#[when("the user clicks Visibility")]
fn user_clicks_visibility(world: &mut BddWorld) {
    click_widget_live(world, "Visibility");
    assert_widget_absent(world, "Open File Location");
    refresh_assembly_state(world);
}

#[then("Visibility is checked in the context menu")]
fn visibility_is_checked_in_context_menu(world: &mut BddWorld) {
    if part_menu_tells(world, "Visibility", true) {
        return;
    }
    wait_for_widget(world, "Visibility");
    let name = target_name(world);
    assert!(
        find_occ(world, &name).visible,
        "expected Visibility checked for {name:?}"
    );
}

#[then("Visibility is not checked in the context menu")]
#[then("Visibility has no checkmark")]
fn visibility_is_not_checked_in_context_menu(world: &mut BddWorld) {
    wait_for_widget(world, "Visibility");
    let name = target_name(world);
    assert!(
        !find_occ(world, &name).visible,
        "expected Visibility unchecked for {name:?}"
    );
}

#[then(regex = r"^the shaded geometry for ([^\s]+) is hidden in the viewport$")]
fn shaded_geometry_for_occurrence_is_hidden(world: &mut BddWorld, name: String) {
    assert_occ_hidden(world, &name);
}

#[then("its shaded geometry is hidden in the viewport")]
#[then("its shaded geometry remains hidden in the viewport")]
fn its_shaded_geometry_is_hidden(world: &mut BddWorld) {
    assert_occ_hidden(world, "LayoutComponent:1");
}

#[then(regex = r"^the shaded geometry for ([^\s]+) is visible in the viewport$")]
fn shaded_geometry_for_occurrence_is_visible(world: &mut BddWorld, name: String) {
    assert_occ_visible(world, &name);
}

#[then("its shaded geometry is visible in the viewport")]
fn its_shaded_geometry_is_visible(world: &mut BddWorld) {
    assert_occ_visible(world, "LayoutComponent:1");
}

#[then("both occurrence geometries are visible with normal shading")]
fn both_occurrence_geometries_visible_with_normal_shading(world: &mut BddWorld) {
    assert_widget_absent(world, "Open File Location");
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occ(world, name);
        assert!(
            occ.visible && occ.enabled && !occ.suppressed,
            "expected {name:?} visible with normal shading"
        );
    }
    capture_assembly_frame(world, "occurrence-visibility-both-restored");
}

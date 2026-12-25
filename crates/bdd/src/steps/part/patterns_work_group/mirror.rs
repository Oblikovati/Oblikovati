// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Mirror (#4305).

use crate::steps::{
    expect,
    part::{
        panel,
        patterns_work_group::pattern_panel::{self, PatternPanel},
    },
};
use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_count_at_least, assert_feature_exists, body_count, body_volume_cm3,
            circular_end_face, planar_faces, select_refs, thicken_face,
        },
        shared::{
            add_feature_wire, assert_panel_closed, assert_text_visible, assert_widget_visible,
            click_part_widget, right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(super) const PANEL: PatternPanel = PatternPanel {
    command: "Part.Mirror",
    title: "Mirror",
};
pub(super) const PLANE: &str = "Mirror Plane";
use serde_json::json;

#[when("the user opens Mirror and selects Chamfer1")]
pub(super) fn open_mirror_and_select_chamfer1(world: &mut BddWorld) {
    PANEL.open_on(world, "Chamfer1");
    panel::press(world, "Features", "radio button");
}

#[when("the user chooses the YZ origin plane shortcut")]
#[when("the user chooses the YZ Plane shortcut")]
pub(super) fn choose_yz_origin_plane_shortcut(world: &mut BddWorld) {
    panel::pick_row(world, PLANE, "YZ Plane");
    panel::field_holds(world, PLANE, "1/1");
}

#[then("a mirror-plane preview appears and OK is enabled")]
fn mirror_plane_preview_and_ok_enabled(world: &mut BddWorld) {
    pattern_panel::previewed(world);
}

#[then("Mirror1 appears in the browser")]
pub(super) fn mirror1_appears_in_browser(world: &mut BddWorld) {
    panel::healthy(world, "Mirror1");
    expect::browser_rows(world, &["Mirror1"], true);
}

#[given("the feature Mirror dialog is open with Chamfer1 selected")]
fn feature_mirror_open_with_chamfer1(world: &mut BddWorld) {
    open_mirror_and_select_chamfer1(world);
}

#[when("the user expands its options")]
fn expand_mirror_options(world: &mut BddWorld) {
    pattern_panel::expand(world, "Advanced Properties", pattern_panel::METHOD);
}

#[then("Identical is selected")]
fn identical_is_selected(world: &mut BddWorld) {
    pattern_panel::close_list(world);
    panel::field_holds(world, pattern_panel::METHOD, "Identical");
}

#[given(
    "the user creates a separate disk by thickening the exposed circular end face by 1 mm as a New Solid"
)]
fn create_separate_disk_by_thickening(world: &mut BddWorld) {
    let face = circular_end_face(world);
    thicken_face(world, &face.key, "1 mm", "newSolid");
    assert_body_count_at_least(world, 2);
}

#[given("the user opens Mirror")]
fn given_user_opens_mirror(world: &mut BddWorld) {
    panel::open(world, PANEL.command, PANEL.title);
}

#[when("the user switches Mirror to solid-body mode")]
fn switch_mirror_to_solid_mode(world: &mut BddWorld) {
    panel::press(world, "Solid", "radio button");
}

#[then("the dialog shows a Solids selector, mirror-plane shortcuts, and removes Original")]
fn dialog_shows_solids_planes_and_remove_original(world: &mut BddWorld) {
    expect::widget_enabled(world, &[pattern_panel::SOURCES, PLANE], true);
    expect::widget_checked(world, &["Remove Original"], false);
}

#[when("the user selects the solid and the XZ plane with Remove Original unchecked")]
fn select_solid_and_xz_retain_original(world: &mut BddWorld) {
    // The thin disk is the solid with the least volume; the panel can have a solid already.
    let volumes = volumes(world);
    let disk = (0..volumes.len()).min_by(|a, b| volumes[*a].total_cmp(&volumes[*b]));
    let disk = disk.expect("a solid");
    world.part.last_volume_cm3 = Some(volumes.iter().sum::<f64>() + volumes[disk]);
    panel::make_empty(world, pattern_panel::SOURCES);
    panel::pick_bodies(world, pattern_panel::SOURCES, &[disk]);
    panel::pick_row(world, PLANE, "XZ Plane");
    expect::widget_checked(world, &["Remove Original"], false);
}

#[then(
    "Mirror1 appears in the browser and a separate mirrored disk is visible on the opposite side of the XZ plane"
)]
fn mirror1_and_separate_mirrored_disk_visible(world: &mut BddWorld) {
    mirror1_appears_in_browser(world);
    let expected = world.part.last_volume_cm3;
    let expected = expected.expect("the volume of the solids and of one more disk");
    panel::same_volume(volumes(world).iter().sum(), expected);
}

fn volumes(world: &BddWorld) -> Vec<f64> {
    let bodies = 0..i64::try_from(body_count(world)).expect("a body number");
    bodies.map(|body| body_volume_cm3(world, body)).collect()
}

#[given("the user creates OffsetSrf1 by offsetting a planar block face by 1 mm")]
fn create_offsetsrf1_1mm(world: &mut BddWorld) {
    let face = planar_faces(world, 0).swap_remove(0);
    thicken_face(world, &face.key, "1 mm", "surface");
    assert_feature_exists(world, "OffsetSrf1");
}

#[given(
    "the user mirrors the disk across the XZ plane with Remove Original unchecked, creating Mirror1"
)]
fn mirror_disk_across_xz_creating_mirror1(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "mirror",
        json!({ "mode": "body", "workPlaneRef": "origin/plane/xz", "removeOriginal": false }),
    );
    assert_feature_exists(world, "Mirror1");
}

#[when("the user edits Mirror1 and activates Include Work/Surface Features")]
fn edit_mirror1_and_activate_include_surfaces(world: &mut BddWorld) {
    right_click_part_widget(world, "Mirror1");
    click_part_widget(world, "Edit Feature");
    click_part_widget(world, "Include Work/Surface Features");
}

#[when("the user selects OffsetSrf1 in the browser")]
fn select_offsetsrf1_in_browser(world: &mut BddWorld) {
    select_refs(world, &["feature/OffsetSrf1"]);
}

#[then("OffsetSrf1 is highlighted and OK is available")]
fn offsetsrf1_highlighted_and_ok_available(world: &mut BddWorld) {
    assert_text_visible(world, "OffsetSrf1");
    assert_widget_visible(world, "OK");
}

#[then("the dialog closes and the part is displayed with Mirror1 in the browser")]
fn dialog_closes_and_part_displayed_with_mirror1(world: &mut BddWorld) {
    assert_panel_closed(world, "Mirror");
    assert_feature_exists(world, "Mirror1");
}

#[given("the user creates Mirror1 from Emboss1 across the YZ plane")]
fn create_mirror1_from_emboss1_yz(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "mirror",
        json!({ "sourceFeatures": ["Emboss1"], "workPlaneRef": "origin/plane/yz" }),
    );
    assert_feature_exists(world, "Mirror1");
}

#[when("the user edits Mirror1, expands Creation Method, selects Adjust, and accepts")]
fn edit_mirror1_select_adjust_and_accept(world: &mut BddWorld) {
    panel::reopen(world, "Mirror1", PANEL.title);
    pattern_panel::choose_creation_method(world, "Adjust");
    panel::press(world, "OK", "button");
}

#[then("an Edit Mirror Pattern Failure window reports that the edit failed")]
fn edit_mirror_pattern_failure_reports_failed(world: &mut BddWorld) {
    panel::refused(world, PANEL.title);
    expect::text_shown(world, &["Edit Mirror Pattern Failure"]);
}

#[when("the user expands the error tree through Part16 and Mirror1")]
fn expand_error_tree_part16_and_mirror1(world: &mut BddWorld) {
    click_part_widget(world, "Mirror1");
}

#[then("it reports that one or more feature occurrences failed to execute")]
fn error_tree_reports_occurrences_failed(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["one or more feature occurrences failed to execute"],
    );
}

#[when("the user cancels the failure window")]
fn cancel_failure_window(world: &mut BddWorld) {
    panel::cancel_open(world);
}

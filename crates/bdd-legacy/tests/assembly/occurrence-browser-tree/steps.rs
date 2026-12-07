// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/occurrence-browser-tree`.
use super::assembly_browser_tree::{
    assembly_viewport_remains_unchanged, branch_is_expanded, branch_run, child_rows_between,
    child_runs_between,
};
use super::assembly_document_basics::{
    assert_active_occurrence_count, assert_tab_active, fixture_path, norm, settle,
};
use super::viewport_pan::camera;
use super::*;
use cucumber::{given, then};

const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const BLANK_METRIC_ASSEMBLY_SRC: &str = "fixtures/cad/blank-metric-assembly.oad";
const EXTRUSION_PART_SRC: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";
const TARGET_OCCURRENCE: &str = "LayoutComponent:1";

fn record_baseline_viewport(world: &mut ApplicationWorld) {
    let capture = capture_framebuffer(&mut world.app().window.native);
    assert!(
        observe_orientation_solid(&capture).is_some(),
        "expected visible shaded occurrence geometry in assembly viewport"
    );
    world.observed_view_camera = Some(camera(world));
    world.last_capture = Some(capture);
}

#[given("saved fixture \"fixtures/cad/single-occurrence.oad\" is active in the MCAD Software")]
fn saved_single_occurrence_active(world: &mut ApplicationWorld) {
    let path = fixture_path(SINGLE_OCCURRENCE_SRC);
    let _ = fixture_path(EXTRUSION_PART_SRC);
    world.saved_path = Some(path.clone());
    world.open_fixture(&path);
    settle(world);
    assert_tab_active(world, "single-occurrence.oad");
    assert_active_occurrence_count(world, 1);
}

#[given(
    "the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" remains open in another document tab"
)]
fn blank_metric_assembly_open_in_another_tab(world: &mut ApplicationWorld) {
    let active_id = world.active_id();
    let blank_path = fixture_path(BLANK_METRIC_ASSEMBLY_SRC);
    world.open_fixture(&blank_path);
    settle(world);
    assert_tab_active(world, "blank-metric-assembly.oad");
    world.other_document = Some(world.active_id());
    world.activate_through_tab(active_id);
    world.hover([0, 0]);
    settle(world);
    assert_tab_active(world, "single-occurrence.oad");
}

#[given(regex = r"^the ([^\s]+:\d+) browser branch is collapsed$")]
fn occurrence_browser_branch_is_collapsed(world: &mut ApplicationWorld, branch: String) {
    assert!(
        !branch_is_expanded(world, &branch),
        "expected {branch:?} browser branch to start collapsed; saw child rows {:?}",
        child_rows_between(world, &branch)
    );
    assert!(
        child_rows_between(world, &branch).is_empty(),
        "expected no child rows under collapsed {branch:?}; saw {:?}",
        child_rows_between(world, &branch)
    );
    record_baseline_viewport(world);
}

#[then("the browser shows the occurrence's Representations branch")]
fn browser_shows_occurrence_representations_branch(world: &mut ApplicationWorld) {
    let parent = branch_run(world, TARGET_OCCURRENCE);
    let children = child_runs_between(world, TARGET_OCCURRENCE);
    let reps = children
        .iter()
        .find(|run| norm(&run.text) == norm("Representations"))
        .unwrap_or_else(|| {
            panic!(
                "expected indented Representations branch under {TARGET_OCCURRENCE:?}; saw {:?}",
                child_rows_between(world, TARGET_OCCURRENCE)
            )
        });
    assert!(
        reps.minimum[0] > parent.minimum[0],
        "expected occurrence Representations branch to be indented under {TARGET_OCCURRENCE:?} (parent x={}, reps x={})",
        parent.minimum[0],
        reps.minimum[0]
    );
}

#[then("the Representations branch shows Model State: [Primary]")]
fn representations_branch_shows_model_state_primary(world: &mut ApplicationWorld) {
    let children = child_runs_between(world, TARGET_OCCURRENCE);
    let reps = children
        .iter()
        .find(|run| norm(&run.text) == norm("Representations"))
        .expect("expected Representations branch under occurrence");
    let model_state = children
        .iter()
        .find(|run| norm(&run.text) == norm("Model State: [Primary]"))
        .unwrap_or_else(|| {
            panic!(
                "expected \"Model State: [Primary]\" under occurrence Representations; saw {:?}",
                child_rows_between(world, TARGET_OCCURRENCE)
            )
        });
    assert!(
        model_state.minimum[1] > reps.maximum[1],
        "expected Model State: [Primary] below Representations"
    );
}

#[then("the browser shows the occurrence's Origin branch")]
fn browser_shows_occurrence_origin_branch(world: &mut ApplicationWorld) {
    let parent = branch_run(world, TARGET_OCCURRENCE);
    let children = child_runs_between(world, TARGET_OCCURRENCE);
    let reps = children
        .iter()
        .find(|run| norm(&run.text) == norm("Representations"))
        .expect("expected Representations branch under occurrence");
    let origin = children
        .iter()
        .find(|run| norm(&run.text) == norm("Origin"))
        .unwrap_or_else(|| {
            panic!(
                "expected Origin branch under {TARGET_OCCURRENCE:?}; saw {:?}",
                child_rows_between(world, TARGET_OCCURRENCE)
            )
        });
    assert!(
        origin.minimum[0] > parent.minimum[0] && origin.minimum[1] > reps.maximum[1],
        "expected indented Origin branch below Representations under {TARGET_OCCURRENCE:?}"
    );
}

#[then("the occurrence child rows are no longer shown")]
fn occurrence_child_rows_are_no_longer_shown(world: &mut ApplicationWorld) {
    let children = child_rows_between(world, TARGET_OCCURRENCE);
    assert!(
        children.is_empty(),
        "expected occurrence child rows under {TARGET_OCCURRENCE:?} to be hidden; saw {children:?}"
    );
}

#[then("the component remains unchanged in the viewport")]
fn component_remains_unchanged_in_viewport(world: &mut ApplicationWorld) {
    assembly_viewport_remains_unchanged(world);
}

#[then("no save prompt is shown")]
fn no_save_prompt_is_shown(world: &mut ApplicationWorld) {
    world.expect_no_text("before closing");
}

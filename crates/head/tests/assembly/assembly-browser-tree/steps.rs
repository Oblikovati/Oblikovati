// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step bindings for `assembly/assembly-browser-tree`.
use super::assembly_document_basics::{assert_tab_active, fixture_path, norm, settle};
use super::viewport_pan::camera;
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiBrowserKind;

pub(super) fn model_window_runs(world: &ApplicationWorld) -> Vec<&diagnostics::RenderedRun> {
    let (position, size) =
        diagnostics::window_geometry("Model").expect("expected visible Model browser window");
    let mut runs: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let center = run.center();
            center[0] >= position[0]
                && center[0] < position[0] + size[0]
                && center[1] >= position[1]
                && center[1] < position[1] + size[1]
        })
        .collect();
    runs.sort_by(|a, b| a.minimum[1].total_cmp(&b.minimum[1]));
    runs
}

pub(super) fn branch_run<'a>(
    world: &'a ApplicationWorld,
    branch: &str,
) -> &'a diagnostics::RenderedRun {
    let wanted = norm(branch);
    model_window_runs(world)
        .into_iter()
        .find(|run| norm(&run.text) == wanted)
        .unwrap_or_else(|| {
            panic!(
                "expected branch {branch:?} in Model browser; saw {:?}",
                world.window_text("Model")
            )
        })
}

fn next_sibling_labels(branch: &str) -> &'static [&'static str] {
    match branch {
        "Representations" => &["Relationships"],
        "LayoutComponent:1" => &["LayoutComponent:2", "End of Assembly"],
        other => panic!("unsupported assembly browser branch {other:?}"),
    }
}

fn expected_children(branch: &str) -> &'static [&'static str] {
    match branch {
        "Representations" => &["Model State: Primary", "View: Default", "Position"],
        "LayoutComponent:1" => &["Representations", "Model State: [Primary]", "Origin"],
        other => panic!("unsupported assembly browser branch {other:?}"),
    }
}

pub(super) fn child_runs_between<'a>(
    world: &'a ApplicationWorld,
    branch: &str,
) -> Vec<&'a diagnostics::RenderedRun> {
    let parent = branch_run(world, branch);
    let runs = model_window_runs(world);
    let sibling_top = next_sibling_labels(branch)
        .iter()
        .find_map(|label| {
            let wanted = norm(label);
            runs.iter()
                .find(|run| run.minimum[1] > parent.maximum[1] && norm(&run.text) == wanted)
                .map(|run| run.minimum[1])
        })
        .unwrap_or(f32::INFINITY);
    runs.into_iter()
        .filter(|run| {
            let y = run.center()[1];
            y > parent.maximum[1] && y < sibling_top
        })
        .collect()
}

pub(super) fn child_rows_between(world: &ApplicationWorld, branch: &str) -> Vec<String> {
    child_runs_between(world, branch)
        .into_iter()
        .map(|run| norm(&run.text))
        .collect()
}

pub(super) fn branch_is_expanded(world: &ApplicationWorld, branch: &str) -> bool {
    let children = child_rows_between(world, branch);
    expected_children(branch)
        .iter()
        .all(|expected| children.iter().any(|row| row.contains(&norm(expected))))
}

fn click_branch_disclosure(world: &mut ApplicationWorld, branch: &str) {
    let run = branch_run(world, branch);
    let label_left = diagnostics::caption_icon_left(run).unwrap_or(run.minimum[0]);
    let point = diagnostics::pointer_pixels([label_left - 10., run.center()[1]]);
    world.click(point);
    settle(world);
}

fn viewport_pixels_match(
    before: &oblikovati_viewport::ViewportCapture,
    after: &oblikovati_viewport::ViewportCapture,
    windows: &[[f32; 4]],
) -> usize {
    assert_eq!(
        before.extent, after.extent,
        "viewport capture extent changed"
    );
    let width = before.extent[0] as usize;
    let height = before.extent[1] as usize;
    let occluded: Vec<[usize; 4]> = windows
        .iter()
        .map(|rect| {
            [
                (rect[0].floor().max(0.) as usize).min(width),
                (rect[1].floor().max(0.) as usize).min(height),
                (rect[2].ceil().max(0.) as usize).min(width),
                (rect[3].ceil().max(0.) as usize).min(height),
            ]
        })
        .collect();
    let mut diffs = 0usize;
    for y in 0..height {
        for x in 0..width {
            if occluded
                .iter()
                .any(|rect| x >= rect[0] && x < rect[2] && y >= rect[1] && y < rect[3])
            {
                continue;
            }
            let offset = (y * width + x) * 4;
            if before.rgba[offset..offset + 4] != after.rgba[offset..offset + 4] {
                diffs += 1;
            }
        }
    }
    diffs
}

#[given(
    "the saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active in the MCAD Software"
)]
fn suppression_two_occurrences_active(world: &mut ApplicationWorld) {
    let path = fixture_path("fixtures/cad/suppression-two-occurrences.oad");
    let _ = fixture_path("fixtures/cad/extrusion/extrusion-rect-8mm.opd");
    world.open_fixture(&path);
    settle(world);
    assert_tab_active(world, "suppression-two-occurrences.oad");
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert_eq!(browser.kind, GuiBrowserKind::Assembly);
    assert!(
        browser
            .occurrences
            .iter()
            .any(|occ| occ.name == "LayoutComponent:1" && !occ.deferred && occ.error.is_none()),
        "expected resolved LayoutComponent:1 occurrence, got {:?}",
        browser.occurrences
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    assert!(
        observe_orientation_solid(&capture).is_some(),
        "expected visible assembly geometry in viewport"
    );
    world.observed_view_camera = Some(camera(world));
    world.last_capture = Some(capture);
}

#[given(regex = r"^the (.+) browser branch is expanded$")]
fn browser_branch_is_expanded(world: &mut ApplicationWorld, branch: String) {
    if !branch_is_expanded(world, &branch) {
        click_branch_disclosure(world, &branch);
    }
    assert!(
        branch_is_expanded(world, &branch),
        "expected {branch:?} child rows to be visible; saw {:?}",
        child_rows_between(world, &branch)
    );
}

#[when(regex = r"^the user activates the collapse control for (.+)$")]
fn activate_collapse_control(world: &mut ApplicationWorld, branch: String) {
    assert!(
        branch_is_expanded(world, &branch),
        "expected {branch:?} to be expanded before collapsing"
    );
    click_branch_disclosure(world, &branch);
}

#[when(regex = r"^the user activates the expand control for (.+)$")]
fn activate_expand_control(world: &mut ApplicationWorld, branch: String) {
    assert!(
        !branch_is_expanded(world, &branch),
        "expected {branch:?} to be collapsed before expanding"
    );
    click_branch_disclosure(world, &branch);
}

#[then(regex = r"^the child rows of (.+) are hidden$")]
fn child_rows_are_hidden(world: &mut ApplicationWorld, branch: String) {
    let _ = branch_run(world, &branch);
    let children = child_rows_between(world, &branch);
    assert!(
        children.is_empty(),
        "expected child rows of {branch:?} to be hidden, but saw {children:?}"
    );
}

#[then(regex = r"^the child rows of (.+) are shown again$")]
fn child_rows_are_shown_again(world: &mut ApplicationWorld, branch: String) {
    let children = child_rows_between(world, &branch);
    for expected in expected_children(&branch) {
        assert!(
            children.iter().any(|row| row.contains(&norm(expected))),
            "expected child row {expected:?} under {branch:?}, saw {children:?}"
        );
    }
}

#[then("the assembly viewport remains unchanged")]
pub(super) fn assembly_viewport_remains_unchanged(world: &mut ApplicationWorld) {
    settle(world);
    let earlier_camera = world
        .observed_view_camera
        .expect("expected baseline viewport camera");
    assert_eq!(camera(world), earlier_camera, "assembly viewport camera");
    let current = capture_framebuffer(&mut world.app().window.native);
    assert!(
        observe_orientation_solid(&current).is_some(),
        "expected visible assembly geometry in viewport"
    );
    let baseline = world
        .last_capture
        .as_ref()
        .expect("expected baseline viewport capture");
    let diffs = viewport_pixels_match(baseline, &current, &diagnostics::window_occlusions());
    assert_eq!(
        diffs, 0,
        "expected assembly viewport pixels outside GUI windows to remain unchanged, found {diffs} differing pixels"
    );
}

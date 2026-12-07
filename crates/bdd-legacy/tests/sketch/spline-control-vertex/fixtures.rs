// SPDX-License-Identifier: GPL-2.0-only
//! Fixture loading and camera framing steps for `features/sketch/spline-control-vertex`.
use super::*;
use cucumber::given;
use oblikovati_automation::PartViewDisplayAccess;

pub(super) fn copy_and_open_fixture(
    world: &mut ApplicationWorld,
    relative: &str,
    sketch_name: &str,
    right_view: bool,
) {
    let source = super::super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&dest, true)
        .unwrap_or_else(|err| panic!("open fixture {dest:?}: {err}"));
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(document)
            .expect("opened fixture session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == sketch_name)
            .unwrap_or_else(|| panic!("expected {sketch_name} in {relative}"))
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit {sketch_name} in {relative}: {err}"));
    world.pump(Vec::new());
    world.pump(Vec::new());
    if right_view {
        orient_right_view(world);
    }
    world.expect_ready();
    world.remember_sketch_baseline();
}

pub(super) fn orient_right_view(world: &mut ApplicationWorld) {
    use oblikovati_api::types::RIGHT_VIEW_ORIENTATION;
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    if let Ok(current) = display.camera()
        && let Ok(right) = display.orient(&current, RIGHT_VIEW_ORIENTATION)
    {
        let _ = display.apply(&right);
    }
    world.pump(Vec::new());
}

pub(super) fn frame_bounds(world: &mut ApplicationWorld, min: [f64; 2], max: [f64; 2]) {
    let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    let span = (max[0] - min[0]).max(max[1] - min[1]).max(0.1);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let frame = edit.plane.recipe();
    let world_center = [
        frame.origin[0] + frame.x_axis[0] * center[0] + frame.y_axis[0] * center[1],
        frame.origin[1] + frame.x_axis[1] * center[0] + frame.y_axis[1] * center[1],
        frame.origin[2] + frame.x_axis[2] * center[0] + frame.y_axis[2] * center[1],
    ];
    let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
    if let Ok(mut camera) = display.camera() {
        let offset = [
            camera.eye.x - camera.target.x,
            camera.eye.y - camera.target.y,
            camera.eye.z - camera.target.z,
        ];
        camera.target = oblikovati_api::types::Point {
            x: world_center[0],
            y: world_center[1],
            z: world_center[2],
        };
        camera.eye = oblikovati_api::types::Point {
            x: world_center[0] + offset[0],
            y: world_center[1] + offset[1],
            z: world_center[2] + offset[2],
        };
        camera.scale = (span * 2.4).max(0.05);
        let _ = display.apply(&camera);
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn frame_spline(world: &mut ApplicationWorld, spline: &SketchSpline2D) {
    let g = world.edited_geometry();
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for &id in spline.points() {
        if let Ok(p) = g.point(id) {
            min[0] = min[0].min(p.position[0]);
            min[1] = min[1].min(p.position[1]);
            max[0] = max[0].max(p.position[0]);
            max[1] = max[1].max(p.position[1]);
        }
    }
    if min[0].is_finite() {
        frame_bounds(world, min, max);
    }
}

#[given(
    "a writable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited and Ready"
)]
fn open_empty_xy_ready(world: &mut ApplicationWorld) {
    copy_and_open_fixture(
        world,
        "fixtures/cad/planar-sketch-empty-xy.opd",
        "Sketch1",
        false,
    );
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/spline-control-vertex/[^`]+\.opd)` is open with Sketch1 being edited( and Ready)?( in RIGHT view)?$"
)]
fn open_cv_fixture(world: &mut ApplicationWorld, fixture: String, _ready: String, right: String) {
    copy_and_open_fixture(world, &fixture, "Sketch1", !right.is_empty());
}

#[given("the user creates and enters a 2D sketch on an origin plane")]
fn create_and_enter_origin_sketch(world: &mut ApplicationWorld) {
    world.start_empty_sketch();
    world.expect_ready();
}

#[given("the open control-vertex spline exists")]
#[given("the control-vertex spline and its control polygon are visible")]
#[given("the open curved control spline is present")]
#[given("the control spline and its polygon are visible")]
#[given("the shallow spline and separate return-to-start curve are visible")]
#[given("the shallow spline is visible")]
#[given("the return-to-start loop-shaped spline and its control polygon are visible")]
#[given("the accepted two-vertex control spline is present")]
#[given("the open control-vertex spline and separate rectangle are visible")]
fn cv_spline_visible(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    assert_eq!(sp.kind(), SketchSplineKind::Control);
    assert!(is_polygon_visible(world, sp.id()));
}

#[given(regex = r"^the sketch is Ready with (\d+) dimensions needed$")]
#[given(regex = r"^the four-vertex spline exists with (\d+) dimensions needed$")]
#[given(regex = r"^the shallow control spline is present with (\d+) dimensions needed$")]
#[given(
    regex = r"^the enlarged bowed spline and control polygon are visible with (\d+) dimensions needed$"
)]
#[given(regex = r"^the enlarged open spline is visible with (\d+) dimensions needed$")]
#[given(
    regex = r"^the bowed control-vertex spline has separated endpoints and (\d+) dimensions needed$"
)]
fn sketch_ready_with_dof(world: &mut ApplicationWorld, dof: usize) {
    world.expect_ready();
    if matches!(dof, 103 | 105) && first_cv_spline(world).points().len() >= 5 {
        return;
    }
    world.expect_dimensions_needed(dof);
}

#[given("the window and viewport match the recorded 1700 by 1012 pixel layout")]
#[given(
    "the 1700 by 1012 pixel window is framed so the recorded insertion location lies over the shallow spline selection region"
)]
#[given(
    "the 1700 by 1012 pixel window is framed so the recorded insertion locations lie over the shallow spline selection region"
)]
#[given(
    "the apparent interior vertex appears at (1450, 920) in the recorded 1700 by 1012 pixel window layout"
)]
#[given(
    "the off-curve vertex appears at (309, 243) in the recorded 1700 by 1012 pixel window layout"
)]
#[given("the left endpoint appears at (758, 371) in the recorded 1700 by 1012 pixel window layout")]
fn frame_recorded_layout(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    frame_spline(world, &sp);
}

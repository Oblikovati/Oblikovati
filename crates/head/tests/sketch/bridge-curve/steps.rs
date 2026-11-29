// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `features/sketch/bridge-curve` BDD step definitions.
use super::super::ApplicationWorld;
use cucumber::{given, when};
use oblikovati_model::sketch::SketchSplineKind;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

#[path = "assertions.rs"]
mod assertions;
#[path = "curvature.rs"]
mod curvature;
#[path = "measure_and_projection.rs"]
mod measure_and_projection;

pub(super) fn syn_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn syn_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn open_bridge_curve_tool(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Line", "Bridge Curve");
    world.pump(Vec::new());
}

fn copy_and_open_bridge_fixture(world: &mut ApplicationWorld, relative: &str, sketch_name: &str) {
    let source = super::super::scenario_root().join(relative);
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
    world.expect_ready();
    world.record_initial_sketch();
}

pub(super) fn click_sketch_point(world: &mut ApplicationWorld, point: [f64; 2]) {
    let px = world.sketch_pixel_of(point);
    syn_click(world, px);
}

pub(super) fn spline_count(world: &mut ApplicationWorld) -> usize {
    world.edited_geometry().splines().len()
}

pub(super) fn baseline_spline_count(world: &ApplicationWorld) -> usize {
    world
        .observed_sketch
        .as_ref()
        .expect("expected baseline sketch")
        .geometry
        .splines()
        .len()
}

pub(super) fn fit_spline_positions(world: &mut ApplicationWorld) -> Vec<[f64; 2]> {
    let geometry = world.edited_geometry();
    let spline = geometry
        .splines()
        .iter()
        .find(|s| matches!(s.kind(), SketchSplineKind::Fit { .. }))
        .expect("expected fit-point spline");
    spline
        .points()
        .iter()
        .map(|id| geometry.point(*id).expect("fit point").position)
        .collect()
}

pub(super) fn baseline_fit_spline_positions(world: &ApplicationWorld) -> Vec<[f64; 2]> {
    let geometry = &world
        .observed_sketch
        .as_ref()
        .expect("expected baseline sketch")
        .geometry;
    let spline = geometry
        .splines()
        .iter()
        .find(|s| matches!(s.kind(), SketchSplineKind::Fit { .. }))
        .expect("expected baseline fit-point spline");
    spline
        .points()
        .iter()
        .map(|id| geometry.point(*id).expect("fit point").position)
        .collect()
}

pub(super) fn bridge_spline_mid_world(world: &mut ApplicationWorld) -> [f64; 2] {
    let geometry = world.edited_geometry();
    let spline = geometry.splines().last().expect("expected bridge spline");
    let pts: Vec<[f64; 2]> = spline
        .points()
        .iter()
        .map(|id| geometry.point(*id).expect("spline point").position)
        .collect();
    if pts.len() == 4 {
        [
            0.125 * pts[0][0] + 0.375 * pts[1][0] + 0.375 * pts[2][0] + 0.125 * pts[3][0],
            0.125 * pts[0][1] + 0.375 * pts[1][1] + 0.375 * pts[2][1] + 0.125 * pts[3][1],
        ]
    } else {
        pts[pts.len() / 2]
    }
}

pub(super) fn assert_dimensions_needed(world: &mut ApplicationWorld, expected: usize) {
    let actual = world.state().dimensions_needed.expect("expected DOF count");
    assert_eq!(
        actual, expected,
        "dimensions needed {actual}: expected {expected}"
    );
}

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/bridge-curve/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited$"
)]
fn open_bridge_fixture(world: &mut ApplicationWorld, fixture: String, sketch_name: String) {
    copy_and_open_bridge_fixture(world, &fixture, &sketch_name);
}

#[given("the reconstructed interpolation and control-vertex splines are visible")]
fn splines_visible(world: &mut ApplicationWorld) {
    let g = world.edited_geometry();
    assert!(
        g.splines()
            .iter()
            .any(|s| matches!(s.kind(), SketchSplineKind::Fit { .. }))
    );
    assert!(
        g.splines()
            .iter()
            .any(|s| s.kind() == SketchSplineKind::Control)
    );
}

#[given("the two horizontal lines have a visible gap between their facing endpoints")]
fn separated_lines_visible(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 2);
}

#[given(
    regex = r"^the sketch has (\d+) dimensions needed(?: and contains a left interpolation spline)?$"
)]
fn sketch_has_dof(world: &mut ApplicationWorld, expected: usize) {
    assert_dimensions_needed(world, expected);
}

#[given("Bridge Curve requests its first curve")]
fn bridge_requests_first(world: &mut ApplicationWorld) {
    open_bridge_curve_tool(world);
    world.expect_text("Select first curve");
}

#[given("Bridge Curve has accepted the lower-left arc near its left end as its first source")]
fn bridge_accepted_lower_left_arc(world: &mut ApplicationWorld) {
    open_bridge_curve_tool(world);
    click_sketch_point(world, [-2.95, -1.7]);
    world.expect_text("Select second curve");
}

#[given("the user selects the lower arc near its left end and selects it again")]
fn select_lower_arc_twice(world: &mut ApplicationWorld) {
    open_bridge_curve_tool(world);
    click_sketch_point(world, [-2.95, -1.7]);
    world.expect_text("Select second curve");
    click_sketch_point(world, [-1.05, -1.7]);
}

#[given("Bridge Curve still requests a second curve")]
fn bridge_still_requests_second(world: &mut ApplicationWorld) {
    world.expect_text("Select second curve");
}

#[given(
    "the user creates and accepts a bridge from the fit-point spline near its right end to the control-point spline near its left end in this session"
)]
fn create_spline_bridge_in_session(world: &mut ApplicationWorld) {
    open_bridge_curve_tool(world);
    click_sketch_point(world, [-2.05, 0.95]);
    world.expect_text("Select second curve");
    click_sketch_point(world, [1.05, 0.95]);
    world.expect_ready();
    assert_eq!(spline_count(world), baseline_spline_count(world) + 1);
}

#[given("the user creates a bridge between the left ends of the two arcs in this session")]
#[given(
    "the user creates a bridge between the left ends of the lower and upper arcs in this session"
)]
fn create_left_arc_bridge_in_session(world: &mut ApplicationWorld) {
    open_bridge_curve_tool(world);
    click_sketch_point(world, [-2.95, -1.7]);
    world.expect_text("Select second curve");
    click_sketch_point(world, [1.05, 2.3]);
    world.expect_ready();
    assert_eq!(spline_count(world), baseline_spline_count(world) + 1);
}

#[when("the user open the Create curve dropdown and choose Bridge Curve")]
fn open_dropdown_choose_bridge(world: &mut ApplicationWorld) {
    open_bridge_curve_tool(world);
}

#[when("the user invoke Bridge Curve and select the interpolation spline near its right end")]
#[when("the user invoke Bridge Curve and select the left interpolation spline")]
fn invoke_and_select_fit_spline(world: &mut ApplicationWorld) {
    open_bridge_curve_tool(world);
    click_sketch_point(world, [-2.05, 0.95]);
}

#[when("the user click the spline near its right end")]
fn click_fit_spline_right_end(world: &mut ApplicationWorld) {
    click_sketch_point(world, [-2.05, 0.95]);
}

#[when("the user select the control-vertex spline near its left end")]
fn select_control_spline_left(world: &mut ApplicationWorld) {
    click_sketch_point(world, [1.05, 0.95]);
}

#[when("the user select the left line near its right endpoint")]
fn select_left_line_right(world: &mut ApplicationWorld) {
    click_sketch_point(world, [-1.1, 0.0]);
}

#[when("the user select the right line near its left endpoint")]
fn select_right_line_left(world: &mut ApplicationWorld) {
    click_sketch_point(world, [1.1, 0.0]);
}

#[when("the user click the lower-left arc near its left end")]
fn click_lower_left_arc(world: &mut ApplicationWorld) {
    click_sketch_point(world, [-2.95, -1.7]);
}

#[when("the user click the opposite side of that same arc")]
fn click_opposite_side_same_arc(world: &mut ApplicationWorld) {
    click_sketch_point(world, [-1.05, -1.7]);
}

#[when("the user select the distinct upper-right arc")]
#[when("the user click the distinct upper-right arc near its left end")]
fn select_upper_right_arc_left(world: &mut ApplicationWorld) {
    click_sketch_point(world, [1.05, 2.3]);
}

#[when("the user invoke Bridge Curve and select the lower arc near its right end")]
fn invoke_and_select_lower_arc_right(world: &mut ApplicationWorld) {
    open_bridge_curve_tool(world);
    click_sketch_point(world, [-1.05, -1.7]);
}

#[when("the user select the upper arc near its right end")]
fn select_upper_arc_right(world: &mut ApplicationWorld) {
    click_sketch_point(world, [2.95, 2.3]);
}

#[when("the user dismiss the constraint chooser and press Ctrl+Z")]
#[when("the user press Ctrl+Z after the recorded chooser dismissal")]
fn dismiss_and_undo(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[when("the user inspect the first join glyph context menu")]
fn inspect_first_join_glyph_menu(world: &mut ApplicationWorld) {
    let px = world.sketch_pixel_of([-3.0, -2.0]);
    syn_right_click(world, px);
}

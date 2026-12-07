// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Move constraint-policy scenarios (move-18, move-23, move-24).
use super::{ApplicationWorld, diagnostics, move_helpers as h};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchMoveAction, GuiSketchMoveDimPolicy, GuiSketchMoveGeomPolicy, GuiSketchMoveStage,
};

// ── move-18: coupled-lines-25-tolerance.opd ─────────────────────────────────

#[given(
    "a copy of `fixtures/cad/sketch-move/coupled-lines-25-tolerance.opd` is open with Sketch1 being edited in FRONT view"
)]
fn open_coupled_lines(world: &mut ApplicationWorld) {
    h::open_move_fixture(
        world,
        "fixtures/cad/sketch-move/coupled-lines-25-tolerance.opd",
    );
}

#[given(
    "the user opens Move, disables Copy and Precise Input, and enables Optimize for Single Selection"
)]
fn setup_move_18_options(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, false, true);
}

#[given("the recorded fixture has two horizontal lines and their 25 +/-1 separation annotation")]
fn ensure_coupled_lines_fixture(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    if sketch.lines().len() != 2 || sketch.constraints().is_empty() {
        h::open_move_fixture(
            world,
            "fixtures/cad/sketch-move/coupled-lines-25-tolerance.opd",
        );
    }
    let sketch = h::current_sketch(world);
    assert_eq!(sketch.lines().len(), 2, "expected two horizontal lines");
    assert!(
        !sketch.constraints().is_empty(),
        "expected separation dimension constraint"
    );
}

#[given("Copy and Precise Input are off and Optimize for Single Selection is on")]
fn move_18_verify_options(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, false, true);
}

#[when("both constraint policies are Never")]
fn move_18_both_never(world: &mut ApplicationWorld) {
    h::set_move_policies(
        world,
        GuiSketchMoveDimPolicy::Never,
        GuiSketchMoveGeomPolicy::Never,
    );
}

#[when("the upper line is moved from the base point to the endpoint")]
fn move_18_move_upper_line(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let upper = sketch
        .lines()
        .iter()
        .max_by(|a, b| {
            let ya = h::line_endpoints(&sketch, a.id)[0][1];
            let yb = h::line_endpoints(&sketch, b.id)[0][1];
            ya.total_cmp(&yb)
        })
        .expect("upper line")
        .id;
    let [p0, p1] = h::line_endpoints(&sketch, upper);
    let mid = [(p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5];
    let mid_px = world.sketch_pixel_of(mid);
    world.sketch_click(mid_px);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Base
    );
    world.sketch_click(mid_px);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Target
    );
    let target = [mid[0], mid[1] + 1.0];
    let target_px = world.sketch_pixel_of(target);
    world.hover(target_px);
    world.sketch_click(target_px);
    world.pump(Vec::new());
}

#[then("Move returns to geometry selection without an error or relaxation question")]
fn move_18_returns_without_error(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Geometry
    );
    assert!(diagnostics::window_geometry("Move could not be completed").is_none());
    assert!(diagnostics::window_geometry("Relax Dimensions").is_none());
    assert!(diagnostics::window_geometry("Remove Constraints").is_none());
}

#[then("both horizontal lines visibly shift screen-up while the separation annotation remains")]
fn move_18_both_lines_shifted(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    h::MOVE_MEM.with(|m| {
        let mem = m.borrow();
        assert_eq!(mem.lines_before.len(), 2);
        for (id, before) in &mem.lines_before {
            let after = h::line_endpoints(&sketch, *id);
            let dy = after[0][1] - before[0][1];
            assert!(
                dy > 0.5,
                "expected line {id:?} to shift upward, before={before:?} after={after:?}"
            );
            let before_px = world.sketch_pixel_of(before[0]);
            let after_px = world.sketch_pixel_of(after[0]);
            assert!(
                after_px[1] < before_px[1],
                "expected line {id:?} screen-up: {before_px:?} -> {after_px:?}"
            );
        }
    });
    assert!(
        !sketch.constraints().is_empty(),
        "expected separation dimension to remain"
    );
}

#[then("the two lines return to their recorded original screen positions")]
fn move_18_restored(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    h::MOVE_MEM.with(|m| {
        let mem = m.borrow();
        for (id, before) in &mem.lines_before {
            let after = h::line_endpoints(&sketch, *id);
            for i in 0..2 {
                assert!(
                    (after[i][0] - before[i][0]).abs() < 1e-6
                        && (after[i][1] - before[i][1]).abs() < 1e-6,
                    "expected line {id:?} restored: before={before:?} after={after:?}"
                );
            }
        }
    });
}

// ── move-23 & move-24: horizontal-fixed-spline-candidate.opd ────────────────

#[given(
    "a writable copy of `fixtures/cad/sketch-move/horizontal-fixed-spline-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_fixed_spline(world: &mut ApplicationWorld) {
    h::open_move_fixture(
        world,
        "fixtures/cad/sketch-move/horizontal-fixed-spline-candidate.opd",
    );
}

#[given("both Move constraint policies are Never and precise input is off")]
#[given("the user sets both Move constraint policies to Never and turns precise input off")]
fn spline_policies_never(world: &mut ApplicationWorld) {
    h::zoom_all(world);
    h::ensure_move_options(world, false, false, true);
    h::set_move_policies(
        world,
        GuiSketchMoveDimPolicy::Never,
        GuiSketchMoveGeomPolicy::Never,
    );
}

fn spline_pick_and_base(world: &mut ApplicationWorld) -> ([i32; 2], [i32; 2], [i32; 2]) {
    let sketch = h::current_sketch(world);
    let spline = sketch.splines().first().expect("expected spline");
    let pts: Vec<[f64; 2]> = spline
        .points()
        .iter()
        .map(|id| sketch.point(*id).expect("spline pt").position)
        .collect();
    let pick_pt = pts[1];
    let base_pt = pts[0];
    let end_pt = [base_pt[0], base_pt[1] - 1.0];
    (
        world.sketch_pixel_of(pick_pt),
        world.sketch_pixel_of(base_pt),
        world.sketch_pixel_of(end_pt),
    )
}

#[when(
    "the user selects the reconstructed spline at screen (640, 479) and chooses screen (605, 502) as the base"
)]
fn spline_select_and_base(world: &mut ApplicationWorld) {
    let (pick_px, base_px, _) = spline_pick_and_base(world);
    world.sketch_click(pick_px);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Base
    );
    world.sketch_click(base_px);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Target
    );
}

#[when("the user supplies screen (605, 650) as the endpoint")]
fn spline_supply_endpoint(world: &mut ApplicationWorld) {
    let (_, _, end_px) = spline_pick_and_base(world);
    world.hover(end_px);
    world.sketch_click(end_px);
    world.pump(Vec::new());
}

#[then("the Move constraint-settings failure is displayed")]
fn spline_failure_displayed(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::ConstrainedRejection
    );
    assert!(diagnostics::window_geometry("Move could not be completed").is_some());
    world.expect_text("Constraint Settings for Sketch Edit Tools");
}

#[then("the original white outline remains")]
fn spline_original_remains(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let spline = sketch.splines().first().expect("spline");
    let after: Vec<[f64; 2]> = spline
        .points()
        .iter()
        .map(|id| sketch.point(*id).expect("pt").position)
        .collect();
    h::MOVE_MEM.with(|m| {
        assert_eq!(after, m.borrow().spline_points_before);
    });
}

#[given(
    "the user selects screen (640, 479), chooses screen (605, 502) as the base, and supplies screen (605, 650) as the endpoint"
)]
fn move_24_never_attempt(world: &mut ApplicationWorld) {
    spline_select_and_base(world);
    spline_supply_endpoint(world);
    spline_failure_displayed(world);
}

#[given(
    "the user cancels the resulting constraint-settings failure and returns to geometry selection"
)]
fn move_24_cancel_failure(world: &mut ApplicationWorld) {
    let cancel = world
        .run_in_window("Move could not be completed", "Cancel")
        .center();
    world.click(diagnostics::pointer_pixels(cancel));
    world.pump(Vec::new());
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Geometry
    );
}

#[when("only Break Geometric Constraints is changed to Always")]
fn move_24_geom_always(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .sketch_move_from_gui(GuiSketchMoveAction::SetGeomPolicy(
            GuiSketchMoveGeomPolicy::Always,
        ))
        .expect("set geom Always");
    world.pump(Vec::new());
    let st = world.state().sketch_move.expect("Move");
    assert_eq!(st.dim_policy, GuiSketchMoveDimPolicy::Never);
    assert_eq!(st.geom_policy, GuiSketchMoveGeomPolicy::Always);
}

#[when("the user repeats the same selection, base and endpoint screen clicks")]
fn move_24_repeat_clicks(world: &mut ApplicationWorld) {
    spline_select_and_base(world);
    spline_supply_endpoint(world);
}

#[then("a displaced purple point appears while the broad curve remains in its original location")]
fn move_24_displaced(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let spline = sketch.splines().first().expect("spline");
    let after: Vec<[f64; 2]> = spline
        .points()
        .iter()
        .map(|id| sketch.point(*id).expect("pt").position)
        .collect();
    h::MOVE_MEM.with(|m| {
        let before = &m.borrow().spline_points_before;
        let moved = after
            .iter()
            .zip(before.iter())
            .any(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) > 0.1);
        assert!(
            moved,
            "expected spline geometry to displace under Geometric Always: before={before:?} after={after:?}"
        );
    });
}

#[then("the displaced point disappears and the white outline is restored")]
fn move_24_restored(world: &mut ApplicationWorld) {
    spline_original_remains(world);
}

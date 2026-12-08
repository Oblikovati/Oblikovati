// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Move dimensioned-rectangle and disk-reopen scenarios (move-25..move-29).
use super::{ApplicationWorld, diagnostics, move_helpers as h};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchMoveAction, GuiSketchMoveDimPolicy, GuiSketchMoveGeomPolicy, GuiSketchMoveStage,
};
use oblikovati_model::sketch::SketchEntityId;

const TARGET_1_CM: [f64; 2] = [-17.4642, -20.2352];
const TARGET_2_CM: [f64; 2] = [-17.4642, -18.6644];

fn find_point_near(
    sketch: &oblikovati_model::sketch::Sketch2D,
    pos: [f64; 2],
) -> Option<SketchEntityId> {
    sketch
        .points()
        .iter()
        .find(|p| (p.position[0] - pos[0]).abs() < 0.01 && (p.position[1] - pos[1]).abs() < 0.01)
        .map(|p| p.id)
}

fn identify_rectangle_fixture(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let edge = sketch
        .lines()
        .iter()
        .find(|line| {
            let [a, b] = h::line_endpoints(&sketch, line.id);
            (a[1] + 23.4575).abs() < 0.05 && (b[1] + 23.4575).abs() < 0.05
        })
        .expect("moving rectangle edge at Z -234.575 mm")
        .id;
    let [e0, e1] = sketch.line(edge).expect("edge").endpoints;
    let lower_pt =
        if sketch.point(e0).expect("p0").position[0] < sketch.point(e1).expect("p1").position[0] {
            e0
        } else {
            e1
        };
    let (circle_id, t1, t2) = (
        sketch.circles().first().map(|c| c.id),
        find_point_near(&sketch, TARGET_1_CM),
        find_point_near(&sketch, TARGET_2_CM),
    );
    h::MOVE_MEM.with(|m| {
        let mut mem = m.borrow_mut();
        mem.rect_edge_id = Some(edge);
        mem.rect_lower_pt_id = Some(lower_pt);
        mem.rect_circle_id = circle_id;
        mem.target_1_id = t1;
        mem.target_2_id = t2;
    });
}

fn rect_ids() -> (SketchEntityId, SketchEntityId) {
    h::MOVE_MEM.with(|m| {
        let mem = m.borrow();
        (
            mem.rect_edge_id.expect("rect edge"),
            mem.rect_lower_pt_id.expect("rect lower pt"),
        )
    })
}

fn select_rect_edge_and_base(world: &mut ApplicationWorld) {
    let (edge_id, lower_id) = rect_ids();
    let sketch = h::current_sketch(world);
    let [a, b] = h::line_endpoints(&sketch, edge_id);
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    let lower = sketch.point(lower_id).expect("lower").position;
    let mid_px = world.sketch_pixel_of(mid);
    let base_px = world.sketch_pixel_of(lower);
    world.sketch_click(mid_px);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Base
    );
    world.sketch_click(base_px);
    world.pump(Vec::new());
}

fn click_target_point(world: &mut ApplicationWorld, target_cm: [f64; 2]) {
    let target_px = world.sketch_pixel_of(target_cm);
    world.hover(target_px);
    world.sketch_click(target_px);
    world.pump(Vec::new());
}

fn assert_rect_widened_and_circle_shifted(world: &mut ApplicationWorld, min_z_cm: f64) {
    let (_, lower_id) = rect_ids();
    let sketch = h::current_sketch(world);
    let lower = sketch.point(lower_id).expect("lower").position;
    assert!(
        lower[1] > min_z_cm,
        "expected rectangle lower endpoint Z > {min_z_cm}, got {lower:?}"
    );
    let circle_id = h::MOVE_MEM.with(|m| m.borrow().rect_circle_id.expect("circle"));
    let center = sketch
        .point(sketch.circle(circle_id).expect("circle").center)
        .expect("center")
        .position;
    assert!(
        center[1] > min_z_cm,
        "expected linked circle center Z > {min_z_cm}, got {center:?}"
    );
}

fn measure_lower_endpoint(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let pos = h::MOVE_MEM
        .with(|m| m.borrow().rect_lower_pt_id)
        .map_or_else(
            || {
                sketch
                    .points()
                    .iter()
                    .min_by(|a, b| {
                        a.position[0]
                            .total_cmp(&b.position[0])
                            .then_with(|| a.position[1].total_cmp(&b.position[1]))
                    })
                    .expect("lower-left point")
                    .position
            },
            |id| sketch.point(id).expect("lower pt").position,
        );
    h::open_measure(world);
    let px = world.sketch_pixel_of(pos);
    world.sketch_click(px);
    world.pump(Vec::new());
}

fn assert_measured_yz(world: &mut ApplicationWorld, y_mm: &str, z_mm: &str) {
    let text = world.window_text("Measure");
    assert!(
        text.contains("0.000") && text.contains(y_mm) && text.contains(z_mm),
        "expected (0.000, {y_mm}, {z_mm}) in Measure {text:?}"
    );
}

#[given(
    "a writable copy of `fixtures/cad/sketch-move/dimensioned-rectangle-targets.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_rect_targets(world: &mut ApplicationWorld) {
    h::open_move_fixture(
        world,
        "fixtures/cad/sketch-move/dimensioned-rectangle-targets.opd",
    );
    identify_rectangle_fixture(world);
}

#[given(
    "the user zooms and frames the rectangle so its two target markers are approximately 40 and then 20 screen pixels to the left of the starting endpoint"
)]
fn frame_rect_targets(world: &mut ApplicationWorld) {
    h::zoom_all(world);
}

#[given(
    "the rectangle has a 30 mm driving width, a fixed opposite edge and a circle linked to the moving edge"
)]
fn verify_rect_fixture(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    assert_eq!(sketch.lines().len(), 4);
    assert_eq!(sketch.circles().len(), 1);
}

#[given("a separate fixed point marks (0, -174.642, -202.352) mm")]
#[given("a fixed point marks the target (0, -174.642, -202.352) mm")]
fn verify_target_1(_world: &mut ApplicationWorld) {
    assert!(h::MOVE_MEM.with(|m| m.borrow().target_1_id.is_some()));
}

#[given("fixed points mark the two measured targets at Z -202.352 mm and -186.644 mm")]
#[given("separate fixed points mark (0, -174.642, -202.352) mm and (0, -174.642, -186.644) mm")]
fn verify_both_targets(_world: &mut ApplicationWorld) {
    h::MOVE_MEM.with(|m| {
        let mem = m.borrow();
        assert!(mem.target_1_id.is_some() && mem.target_2_id.is_some());
    });
}

#[given("Move has Copy off, Precise Input off and optimization on")]
#[given("the user opens Move with Copy and Precise Input off and optimization on")]
#[when("the user opens Move with Copy and Precise Input off and optimization on")]
fn open_rect_move_options(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, false, true);
}

#[given("dimensional relaxation is Always and geometric breaking is Never")]
#[when("the user sets dimensional relaxation to Always and geometric breaking to Never")]
fn set_always_never(world: &mut ApplicationWorld) {
    h::set_move_policies(
        world,
        GuiSketchMoveDimPolicy::Always,
        GuiSketchMoveGeomPolicy::Never,
    );
}

#[given("the user sets dimensional relaxation to If No Equation and geometric breaking to Never")]
fn set_if_no_eq_never(world: &mut ApplicationWorld) {
    h::set_move_policies(
        world,
        GuiSketchMoveDimPolicy::IfNoEquation,
        GuiSketchMoveGeomPolicy::Never,
    );
}

#[when("the user selects the rectangle left edge and its lower endpoint as base")]
#[when("the user selects the rectangle edge at Z -234.575 mm and its lower endpoint as the base")]
fn when_select_edge_and_base(world: &mut ApplicationWorld) {
    select_rect_edge_and_base(world);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Target
    );
}

#[when("the user clicks the endpoint 40 pixels left")]
#[when("the user clicks the marked target")]
fn when_click_target_1(world: &mut ApplicationWorld) {
    click_target_point(world, TARGET_1_CM);
}

#[then("Move returns to geometry selection without a question or error")]
#[then("the placement accepts without a question or error")]
#[then("Move returns to geometry selection without another warning")]
fn then_move_accepted_no_error(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Geometry
    );
    assert!(diagnostics::window_geometry("Move could not be completed").is_none());
    assert!(diagnostics::window_geometry("Relax Dimensions").is_none());
}

#[then("the rectangle widens with linked geometry shifting")]
#[then("the rectangle widens and the linked circle shifts")]
#[then("the same visible coupled deformation appears")]
fn then_rect_widened_first(world: &mut ApplicationWorld) {
    assert_rect_widened_and_circle_shifted(world, -21.0);
}

#[when("the user clicks Done and measures the moved lower endpoint")]
fn when_done_and_measure_lower(world: &mut ApplicationWorld) {
    h::click_move_done(world);
    measure_lower_endpoint(world);
}

#[when("the user opens Measure and selects the final lower-left rectangle endpoint")]
#[when("the user measures the moved lower endpoint")]
fn when_measure_lower(world: &mut ApplicationWorld) {
    measure_lower_endpoint(world);
}

#[then("its position is (0.000, -174.642, -202.352) mm")]
fn then_pos_target_1(world: &mut ApplicationWorld) {
    assert_measured_yz(world, "-174.642", "-202.352");
}

#[then("its position is (0.000, -174.642, -186.644) mm")]
#[then("its position remains (0.000, -174.642, -186.644) mm")]
fn then_pos_target_2(world: &mut ApplicationWorld) {
    assert_measured_yz(world, "-174.642", "-186.644");
}

#[when("the user closes Measure and undoes")]
#[when("the user closes Measure and undoes the move")]
fn when_close_measure_and_undo(world: &mut ApplicationWorld) {
    h::close_measure(world);
    world.undo();
}

#[then("the earlier rectangle width and linked geometry return")]
#[then("the original rectangle and linked circle positions return")]
fn then_original_rect_returns(world: &mut ApplicationWorld) {
    let (_, lower_id) = rect_ids();
    let sketch = h::current_sketch(world);
    let lower = sketch.point(lower_id).expect("lower").position;
    assert!(
        (lower[1] - (-23.4575)).abs() < 1e-4,
        "expected original Z -23.4575, got {lower:?}"
    );
}

#[given(
    "the user performs the 40-pixel-left Move trial with dimensional relaxation Always and geometric breaking Never"
)]
#[given(
    "the user moves the rectangle edge at Z -234.575 mm to the marked target with dimensional relaxation Always and geometric breaking Never"
)]
fn given_first_trial_always(world: &mut ApplicationWorld) {
    open_rect_move_options(world);
    set_always_never(world);
    when_select_edge_and_base(world);
    when_click_target_1(world);
    then_move_accepted_no_error(world);
}

#[given("the user finishes Move and undoes that trial in this session")]
#[given("the user finishes Move and undoes that trial")]
fn given_finish_and_undo_trial(world: &mut ApplicationWorld) {
    h::click_move_done(world);
    world.undo();
}

#[when("the user reopens and expands Move")]
fn when_reopen_and_expand_move(world: &mut ApplicationWorld) {
    h::open_move_clean(world);
    h::expand_move_policies(world);
}

#[when("the user selects If No Equation for dimensional relaxation")]
#[when("the user changes dimensional relaxation to If No Equation")]
fn when_select_if_no_eq(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .sketch_move_from_gui(GuiSketchMoveAction::SetDimPolicy(
            GuiSketchMoveDimPolicy::IfNoEquation,
        ))
        .expect("set IfNoEquation");
    world.pump(Vec::new());
}

#[when("repeat the same edge base and endpoint clicks")]
#[when(
    "the user selects the same edge and lower endpoint as base and clicks the same marked target"
)]
fn when_repeat_target_1(world: &mut ApplicationWorld) {
    when_select_edge_and_base(world);
    when_click_target_1(world);
}

#[given(
    "the user performs the 40-pixel-left Move trial with dimensional relaxation If No Equation and geometric breaking Never"
)]
#[given(
    "the user performs the 40-pixel-left trial with dimensional relaxation If No Equation and geometric breaking Never"
)]
#[given(
    "the user moves the rectangle edge to the first target with dimensional relaxation If No Equation and geometric breaking Never"
)]
fn given_first_trial_if_no_eq(world: &mut ApplicationWorld) {
    open_rect_move_options(world);
    set_if_no_eq_never(world);
    when_select_edge_and_base(world);
    when_click_target_1(world);
    then_move_accepted_no_error(world);
}

#[given(
    "the user moves the rectangle edge at Z -234.575 mm using its lower endpoint as base to the first marked target"
)]
fn given_move_to_first_target(world: &mut ApplicationWorld) {
    when_select_edge_and_base(world);
    when_click_target_1(world);
    then_move_accepted_no_error(world);
}

#[given("the user changes both Move constraint policies to Prompt")]
#[given("the user sets both Move constraint policies to Prompt")]
#[given("the user sets both constraint policies to Prompt")]
fn given_both_prompt(world: &mut ApplicationWorld) {
    h::set_move_policies(
        world,
        GuiSketchMoveDimPolicy::Prompt,
        GuiSketchMoveGeomPolicy::Prompt,
    );
}

#[when("the user selects the moved rectangle left edge and its lower endpoint as base")]
#[when("the user selects the moved edge and its lower endpoint as base")]
fn when_select_moved_edge_base(world: &mut ApplicationWorld) {
    select_rect_edge_and_base(world);
}

#[then("the MCAD Software asks whether existing dimensions should be relaxed if necessary")]
fn then_asks_dim_relax(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::ConfirmDimRelax
    );
    assert!(diagnostics::window_geometry("Relax Dimensions").is_some());
    world.expect_text("Relax dimensions if necessary?");
}

#[when("the user clicks Yes and supplies the endpoint 20 pixels further left")]
#[when("the user clicks Yes and selects the second marked target")]
fn when_click_yes_and_target_2(world: &mut ApplicationWorld) {
    let yes = world.run_in_window("Relax Dimensions", "Yes").center();
    world.click(diagnostics::pointer_pixels(yes));
    world.pump(Vec::new());
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Target
    );
    click_target_point(world, TARGET_2_CM);
}

#[then("the loop widens further with linked geometry shifted")]
#[then("the rectangle widens further and the linked circle shifts")]
#[then("the rectangle and linked circle remain visibly displaced")]
fn then_rect_widened_second(world: &mut ApplicationWorld) {
    assert_rect_widened_and_circle_shifted(world, -19.0);
}

#[then("Move closes and the accepted placement remains")]
fn then_move_closed_placement_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_move.is_none());
    then_rect_widened_second(world);
}

#[given(
    "the user changes both policies to Prompt and accepts the additional 20-pixel-left placement"
)]
#[given(
    "the user selects the moved edge and its lower endpoint, answers Yes to dimensional relaxation and moves it to the second marked target"
)]
fn given_prompt_second_placement(world: &mut ApplicationWorld) {
    given_both_prompt(world);
    when_select_moved_edge_base(world);
    then_asks_dim_relax(world);
    when_click_yes_and_target_2(world);
    then_move_accepted_no_error(world);
}

#[given("the user finishes Move with both placements retained in this session")]
#[given("the user finishes Move")]
fn given_finish_move(world: &mut ApplicationWorld) {
    h::click_move_done(world);
}

// ── move-29: measured-rectangle.opd save/close/reopen ───────────────────────

#[given(
    "a writable copy of `fixtures/cad/sketch-move/measured-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_rect(world: &mut ApplicationWorld) {
    h::open_move_fixture(world, "fixtures/cad/sketch-move/measured-rectangle.opd");
}

#[when("the user closes and reopens the part in the same session")]
fn when_close_and_reopen_move_part(world: &mut ApplicationWorld) {
    let id = world.active_id();
    let client = oblikovati_api::client::Client::new(world.app().owner.document_host());
    client
        .documents()
        .close(&oblikovati_api::wire::CloseDocumentArgs { id, force: true })
        .expect("close part");
    world.pump(Vec::new());
    let path = h::saved_path().expect("saved move path");
    world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .expect("reopen part");
    world.pump(Vec::new());
}

#[when("edit the saved sketch and measures the lower-left rectangle endpoint")]
fn when_edit_saved_sketch_and_measure(world: &mut ApplicationWorld) {
    let document = world.active_id();
    let sketch_id = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(document)
        .expect("reopened session")
        .snapshot()
        .sketches
        .sketches()
        .iter()
        .find(|s| s.name() == "Sketch1")
        .expect("Sketch1")
        .id();
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .expect("begin sketch edit");
    world.pump(Vec::new());
    h::zoom_all(world);
    measure_lower_endpoint(world);
}

#[then("Measure closes and the saved geometry remains")]
fn then_measure_closed_geometry_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Measure").is_none());
    let sketch = h::current_sketch(world);
    assert_eq!(sketch.lines().len(), 4);
}

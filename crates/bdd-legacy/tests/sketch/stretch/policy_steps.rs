// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/stretch` scenarios 14-20 (constraint policies & multi-curve).
use super::stretch_helpers as h;
use super::{ApplicationWorld, diagnostics};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchStretchAction, GuiSketchStretchDimPolicy, GuiSketchStretchGeomPolicy,
    GuiSketchStretchStage, GuiStretchPromptFrequency,
};

fn upper_edge_and_base(
    world: &mut ApplicationWorld,
) -> (oblikovati_model::sketch::SketchEntityId, [f64; 2]) {
    let sketch = h::current_sketch(world);
    let [_, _, top, _] = h::find_rectangle_edges(&sketch);
    let pts = h::line_endpoints(&sketch, top);
    let base = if pts[0][0] <= pts[1][0] {
        pts[0]
    } else {
        pts[1]
    };
    (top, base)
}

#[given("precise input is off and both constraint policies are Never")]
fn precise_off_both_never(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, true);
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Never,
        GuiSketchStretchGeomPolicy::Never,
    );
}

#[when("the rectangle upper edge and its upper-left base are selected")]
#[when("the rectangle upper edge and upper-left base are selected")]
fn select_upper_edge_and_base(world: &mut ApplicationWorld) {
    let (top, base) = upper_edge_and_base(world);
    h::click_sketch_line(world, top);
    if world.state().sketch_stretch.expect("Stretch").stage != GuiSketchStretchStage::BasePoint {
        h::click_stretch_base_point(world);
    }
    h::click_sketch_point(world, base);
}

#[when("a point 5 mm above the base is clicked")]
fn click_5mm_above_base(world: &mut ApplicationWorld) {
    let (_, base) = upper_edge_and_base(world);
    h::click_sketch_point(world, [base[0], base[1] + 0.5]);
}

#[then("endpoint-entry remains active without an error dialog")]
fn endpoint_remains_active_no_error(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
    assert!(super::diagnostics::window_geometry("Stretch could not be completed").is_none());
}

#[when("dimensional Always is selected during that pending stage and the target is clicked")]
fn dim_always_during_pending(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::SetDimPolicy(
            GuiSketchStretchDimPolicy::Always,
        ));
    world.pump(Vec::new());
    click_5mm_above_base(world);
}

#[when("then If No Equation is selected and the target is clicked")]
fn if_no_eq_during_pending(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::SetDimPolicy(
            GuiSketchStretchDimPolicy::IfNoEquation,
        ));
    world.pump(Vec::new());
    click_5mm_above_base(world);
}

#[then("no accepted transition or changed edge position is established")]
fn no_accepted_transition_or_change(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after, before);
}

#[when("both policies are restored to Prompt and Escape is pressed")]
fn restore_prompt_and_escape(world: &mut ApplicationWorld) {
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Prompt,
        GuiSketchStretchGeomPolicy::Prompt,
    );
    h::press_escape(world);
}

#[then("Stretch closes with the prior visible geometry")]
fn stretch_closes_prior_geometry(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after, before);
}

#[given("fresh Stretch has precise input off and optimization on")]
fn fresh_stretch_no_precise_opt_on(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, true);
}

#[when("dimensional Always and geometric Never are selected before the edge")]
fn select_always_never_before_edge(world: &mut ApplicationWorld) {
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Always,
        GuiSketchStretchGeomPolicy::Never,
    );
}

#[then("Stretch returns to geometry selection without a question or error")]
fn returns_geom_no_question(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
}

#[then("the rectangle upper edge is retained at the higher visible row")]
fn upper_edge_higher(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let [_, _, top, _] = h::find_rectangle_edges(&sketch);
    let after_y = h::line_endpoints(&sketch, top)[0][1];
    let before_y = h::STRETCH_MEM.with(|m| {
        m.borrow()
            .lines_before
            .iter()
            .find(|(id, _)| *id == top)
            .expect("before top")
            .1[0][1]
    });
    assert!(after_y > before_y + 0.4, "expected upper edge higher");
}

#[then("its sides extend upward while its bottom stays at the prior visible row")]
fn sides_extend_bottom_stays(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let [bottom, _, top, left] = h::find_rectangle_edges(&sketch);
    let top_y = h::line_endpoints(&sketch, top)[0][1];
    let left_pts = h::line_endpoints(&sketch, left);
    let left_max_y = left_pts[0][1].max(left_pts[1][1]);
    let bot_y = h::line_endpoints(&sketch, bottom)[0][1];
    h::assert_close(left_max_y, top_y, 0.05, "side extends to top");
    h::assert_close(bot_y, 0.0, 0.05, "bottom stays at prior row");
}

#[when("Done and Undo are invoked")]
fn done_and_undo(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
    h::invoke_undo(world);
}

#[then("the prior visible rectangle returns")]
#[then("the earlier connected rectangle returns")]
pub(super) fn prior_rect_returns(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after.len(), before.len());
    for (a, b) in after.iter().zip(before.iter()) {
        h::assert_close(a[0], b[0], 0.05, "restored x");
        h::assert_close(a[1], b[1], 0.05, "restored y");
    }
}

#[given(
    "the user opens Stretch with Precise Input off and optimization on, selects dimensional Always and geometric Never, stretches the upper edge 5 mm upward, finishes and undoes the edit"
)]
fn setup_always_never_undone(world: &mut ApplicationWorld) {
    fresh_stretch_no_precise_opt_on(world);
    select_always_never_before_edge(world);
    select_upper_edge_and_base(world);
    click_5mm_above_base(world);
    done_and_undo(world);
}

#[given("the preceding accepted Always/Never result has been undone")]
fn preceding_undone(world: &mut ApplicationWorld) {
    prior_rect_returns(world);
}

#[when("Stretch reopens and its options expand")]
fn reopen_and_expand(world: &mut ApplicationWorld) {
    h::open_stretch(world);
}

#[then("Always and Never remain selected")]
fn always_never_remain(world: &mut ApplicationWorld) {
    if let Some(st) = world.state().sketch_move {
        assert_eq!(
            st.dim_policy,
            oblikovati_gui::GuiSketchMoveDimPolicy::Always
        );
        assert_eq!(
            st.geom_policy,
            oblikovati_gui::GuiSketchMoveGeomPolicy::Never
        );
        return;
    }
    let st = world.state().sketch_stretch.expect("Stretch");
    assert_eq!(st.dim_policy, GuiSketchStretchDimPolicy::Always);
    assert_eq!(st.geom_policy, GuiSketchStretchGeomPolicy::Never);
}

#[when("If No Equation is selected before fresh edge and base selection")]
fn if_no_eq_fresh_select(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::SetDimPolicy(
            GuiSketchStretchDimPolicy::IfNoEquation,
        ));
    world.pump(Vec::new());
    select_upper_edge_and_base(world);
}

#[then("Stretch returns to geometry selection with the taller visible rectangle")]
fn returns_geom_taller_rect(world: &mut ApplicationWorld) {
    returns_geom_no_question(world);
    upper_edge_higher(world);
    sides_extend_bottom_stays(world);
}

#[when("both Prompt choices are restored and Done and Undo are invoked")]
fn restore_prompt_done_undo(world: &mut ApplicationWorld) {
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Prompt,
        GuiSketchStretchGeomPolicy::Prompt,
    );
    done_and_undo(world);
}

#[given("fresh Stretch has both policies set to Prompt and optimization enabled")]
fn fresh_prompt_opt_on(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, true);
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Prompt,
        GuiSketchStretchGeomPolicy::Prompt,
    );
}

#[then("the geometric constraint removal question appears")]
fn geom_question_appears(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::ConfirmGeomRemove
    );
}

#[when("its preference list is opened and Always show this message retained")]
fn retain_always_show(world: &mut ApplicationWorld) {
    assert_eq!(
        world
            .state()
            .sketch_stretch
            .expect("Stretch")
            .prompt_frequency,
        GuiStretchPromptFrequency::Always
    );
}

#[when("No is selected and a point 5 mm above the base is clicked")]
fn no_and_5mm_above(world: &mut ApplicationWorld) {
    let stage = world.state().sketch_stretch.expect("Stretch").stage;
    if stage == GuiSketchStretchStage::ConfirmDimRelax {
        h::respond_dim_relax(world, false);
        let sketch = h::current_sketch(world);
        let (_, upper) = h::find_spacing_lines(&sketch);
        let pts = h::line_endpoints(&sketch, upper);
        let left = if pts[0][0] <= pts[1][0] {
            pts[0]
        } else {
            pts[1]
        };
        h::click_sketch_point(world, [left[0], left[1] + 0.5]);
    } else {
        h::respond_geom_remove(world, false);
        click_5mm_above_base(world);
    }
}

#[then("geometry selection resumes with the upper edge higher and side boundaries extended")]
fn geom_resumes_higher_extended(world: &mut ApplicationWorld) {
    returns_geom_taller_rect(world);
}

#[then("no dimensional constraint question appears in this path")]
fn no_dim_question(world: &mut ApplicationWorld) {
    let status = world.state().sketch_stretch.expect("Stretch open");
    assert_ne!(
        status.stage,
        GuiSketchStretchStage::ConfirmDimRelax,
        "unexpected dimensional constraint prompt"
    );
    assert!(
        diagnostics::window_geometry("Relax Dimensions").is_none(),
        "expected no Relax Dimensions modal"
    );
}

#[given("fresh Stretch options show both policies as Prompt")]
fn fresh_both_prompt(world: &mut ApplicationWorld) {
    fresh_prompt_opt_on(world);
}

#[when("geometric Always is selected before the upper edge and its base")]
fn geom_always_before_edge(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::SetGeomPolicy(
            GuiSketchStretchGeomPolicy::Always,
        ));
    world.pump(Vec::new());
    select_upper_edge_and_base(world);
}

#[then("endpoint entry begins without a constraint question")]
fn endpoint_begins_no_question(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[then("Stretch returns to geometry selection")]
fn stretch_returns_to_geom_selection(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
}

#[then("the upper edge is visibly above the unchanged side endpoints")]
fn upper_edge_detached_above_sides(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let [_, _, top, left] = h::find_rectangle_edges(&sketch);
    let top_y = h::line_endpoints(&sketch, top)[0][1];
    let left_pts = h::line_endpoints(&sketch, left);
    let left_max_y = left_pts[0][1].max(left_pts[1][1]);
    assert!(
        top_y > left_max_y + 0.4,
        "expected detached top ({top_y}) above side ({left_max_y})"
    );
}

#[when("geometric Prompt is restored and Done and Undo are invoked")]
fn restore_geom_prompt_done_undo(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::SetGeomPolicy(
            GuiSketchStretchGeomPolicy::Prompt,
        ));
    world.pump(Vec::new());
    done_and_undo(world);
}

#[given(
    "the user opens Stretch with geometric constraint policy Prompt, selects the upper edge and chooses its upper-left endpoint as base"
)]
fn open_geom_prompt_select_upper_base(world: &mut ApplicationWorld) {
    fresh_prompt_opt_on(world);
    select_upper_edge_and_base(world);
}

#[given("the geometric question is open")]
fn geom_question_is_open(world: &mut ApplicationWorld) {
    geom_question_appears(world);
}

#[when("No and then Escape are supplied")]
fn no_then_escape(world: &mut ApplicationWorld) {
    h::respond_geom_remove(world, false);
    h::press_escape(world);
}

#[then("Stretch closes and its unaccepted preview disappears")]
fn stretch_closes_preview_gone(world: &mut ApplicationWorld) {
    stretch_closes_prior_geometry(world);
}

// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for construction ellipse Offset and post-offset center/constraint chooser (Scenarios 13-15).
use super::{ApplicationWorld, diagnostics, offset_helpers as h};
use cucumber::{given, then, when};
use oblikovati_model::sketch::{SketchEllipse2D, SketchEntityId};

fn first_ellipse(world: &mut ApplicationWorld) -> SketchEllipse2D {
    *h::current_sketch(world)
        .ellipses()
        .first()
        .expect("expected an ellipse in sketch")
}

fn ellipse_perimeter_pos(world: &mut ApplicationWorld, ellipse: SketchEllipse2D) -> [f64; 2] {
    let g = h::current_sketch(world);
    let center = g.point(ellipse.center()).expect("center").position;
    ellipse
        .evaluate(center, 0.7)
        .expect("perimeter point")
        .position
}

fn ellipse_outward_pos(world: &mut ApplicationWorld, ellipse: SketchEllipse2D) -> [f64; 2] {
    let g = h::current_sketch(world);
    let center = g.point(ellipse.center()).expect("center").position;
    let axis = ellipse.major_axis();
    let r = ellipse.radii()[0] + 0.3;
    [center[0] + axis[0] * r, center[1] + axis[1] * r]
}

#[when("the user starts Offset and clicks the ellipse perimeter")]
fn start_offset_click_ellipse(world: &mut ApplicationWorld) {
    h::reset_memory(world);
    let e = first_ellipse(world);
    h::OFFSET_MEM.with(|slot| slot.borrow_mut().source_ellipse_id = Some(e.id()));
    h::ensure_offset_options(world, true, true);
    let p_pos = ellipse_perimeter_pos(world, e);
    let p_px = world.sketch_pixel_of(p_pos);
    world.sketch_click(p_px);
    world.pump(Vec::new());
    let out_pos = ellipse_outward_pos(world, e);
    let out_px = world.sketch_pixel_of(out_pos);
    world.hover(out_px);
    world.pump(Vec::new());
}

#[then("the status requests an offset position")]
fn status_requests_offset_position(world: &mut ApplicationWorld) {
    h::expect_offset_requests_position(world);
}

#[then("an offset distance input appears near the pointer")]
fn offset_distance_input_appears(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_hud.is_some(),
        "expected offset distance HUD input near pointer"
    );
}

#[when("the user types 1 into that input without accepting it")]
fn type_1_without_accepting(world: &mut ApplicationWorld) {
    h::type_text(world, "1");
    let st = world.state();
    let hud = st.sketch_hud.as_ref().expect("HUD");
    assert_eq!(hud.fields[0].text, "1");
}

#[then("the typed input is canceled and the pointer-derived distance is shown again")]
fn typed_input_canceled_pointer_restored(world: &mut ApplicationWorld) {
    let st = world.state();
    let hud = st
        .sketch_hud
        .as_ref()
        .expect("HUD still visible after canceling typed distance");
    assert!(
        hud.fields[0].text.ends_with("mm") && !hud.fields[0].locked,
        "expected pointer-derived distance, got {:?}",
        hud.fields[0]
    );
}

#[then("the sketch returns to Ready without placing an offset")]
fn ready_without_offset(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(h::current_sketch(world).ellipses().len(), 1);
}

// --- Scenario 14: Select regular result of offsetting construction ellipse ---

#[when("the user enters 1 mm and accepts the outward offset")]
fn enter_1mm_accept_outward_ellipse(world: &mut ApplicationWorld) {
    let src_id = h::OFFSET_MEM
        .with(|slot| slot.borrow().source_ellipse_id)
        .expect("source ellipse");
    let src = *h::current_sketch(world).ellipse(src_id).expect("ellipse");
    let out_pos = ellipse_outward_pos(world, src);
    let out_px = world.sketch_pixel_of(out_pos);
    world.hover(out_px);
    world.pump(Vec::new());
    h::type_text(world, "1 mm");
    h::press_enter(world);
}

#[then("a new outer curve appears and Offset requests another source curve")]
fn new_outer_ellipse_appears(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert_eq!(g.ellipses().len(), 2, "expected source + outer ellipse");
    let src_id = h::OFFSET_MEM
        .with(|slot| slot.borrow().source_ellipse_id)
        .expect("source ellipse");
    let outer = g
        .ellipses()
        .iter()
        .find(|e| e.id() != src_id)
        .expect("outer ellipse")
        .id();
    h::OFFSET_MEM.with(|slot| slot.borrow_mut().offset_ellipse_id = Some(outer));
    h::expect_offset_requests_curve(world);
}

#[when("the user presses Escape and selects the new outer curve")]
fn escape_and_select_outer_ellipse(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let outer_id = h::OFFSET_MEM
        .with(|slot| slot.borrow().offset_ellipse_id)
        .expect("outer ellipse");
    let outer = *h::current_sketch(world).ellipse(outer_id).expect("outer");
    let pos = ellipse_perimeter_pos(world, outer);
    let px = world.sketch_pixel_of(pos);
    world.sketch_click(px);
    world.pump(Vec::new());
}

#[then("the new curve is the only selected object and is ordinary geometry")]
fn new_curve_selected_ordinary(world: &mut ApplicationWorld) {
    let outer_id = h::OFFSET_MEM
        .with(|slot| slot.borrow().offset_ellipse_id)
        .expect("outer ellipse");
    let selected: Vec<SketchEntityId> = world
        .state()
        .sketch_selection
        .entities
        .iter()
        .map(|(_, id)| *id)
        .collect();
    assert_eq!(selected, vec![outer_id]);
    assert!(
        !h::current_sketch(world)
            .is_explicit_construction(outer_id)
            .expect("construction flag"),
        "expected offset ellipse to be ordinary geometry"
    );
}

#[when("the user clicks the original inner ellipse perimeter")]
fn click_original_inner_ellipse(world: &mut ApplicationWorld) {
    let src_id = h::OFFSET_MEM
        .with(|slot| slot.borrow().source_ellipse_id)
        .expect("source ellipse");
    let src = *h::current_sketch(world).ellipse(src_id).expect("src");
    let pos = ellipse_perimeter_pos(world, src);
    let px = world.sketch_pixel_of(pos);
    world.sketch_click(px);
    world.pump(Vec::new());
}

#[then("the original ellipse is the only selected object and remains construction geometry")]
fn original_ellipse_selected_construction(world: &mut ApplicationWorld) {
    let src_id = h::OFFSET_MEM
        .with(|slot| slot.borrow().source_ellipse_id)
        .expect("source ellipse");
    let selected: Vec<SketchEntityId> = world
        .state()
        .sketch_selection
        .entities
        .iter()
        .map(|(_, id)| *id)
        .collect();
    assert_eq!(selected, vec![src_id]);
    assert!(
        h::current_sketch(world)
            .is_explicit_construction(src_id)
            .expect("construction flag"),
        "expected original ellipse to remain construction"
    );
}

#[then("both curves remain visible")]
fn both_curves_remain_visible(world: &mut ApplicationWorld) {
    assert_eq!(h::current_sketch(world).ellipses().len(), 2);
}

// --- Scenario 15: Choose center or axis relation after offsetting an ellipse ---

fn toggle_construction(world: &mut ApplicationWorld) {
    if !world.frame.runs.iter().any(|r| r.text == "Construction") {
        world.click_text("Format");
        world.pump(Vec::new());
    }
    let px = world.exact_run_center("Construction");
    world.sketch_click(px);
    world.pump(Vec::new());
}

#[given("the user converts the ellipse to Construction and creates an outward 1 mm offset")]
fn convert_ellipse_construction_and_offset(world: &mut ApplicationWorld) {
    let e = first_ellipse(world);
    h::OFFSET_MEM.with(|slot| slot.borrow_mut().source_ellipse_id = Some(e.id()));
    let p_pos = ellipse_perimeter_pos(world, e);
    let p_px = world.sketch_pixel_of(p_pos);
    world.sketch_click(p_px);
    world.pump(Vec::new());
    toggle_construction(world);
    world.sketch_click([1140, 680]);
    world.pump(Vec::new());
    start_offset_click_ellipse(world);
    enter_1mm_accept_outward_ellipse(world);
    new_outer_ellipse_appears(world);
}

#[given("the user exits Offset and restores the original ellipse to ordinary format")]
fn exit_offset_restore_original_ordinary(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    click_original_inner_ellipse(world);
    toggle_construction(world);
    world.sketch_click([1140, 680]);
    world.pump(Vec::new());
}

#[when("the user clicks the original ellipse center and opens the nearby pick chooser")]
fn click_original_ellipse_center_open_chooser(world: &mut ApplicationWorld) {
    let src_id = h::OFFSET_MEM
        .with(|slot| slot.borrow().source_ellipse_id)
        .expect("source ellipse");
    let g = h::current_sketch(world);
    let src = g.ellipse(src_id).expect("src");
    let center = g.point(src.center()).expect("center").position;
    let px = world.sketch_pixel_of(center);
    world.sketch_click(px);
    world.pump(Vec::new());
    h::open_select_other_at(world, px);
}

#[then("the chooser lists \"1. Point (Sketch1)\" followed by \"2. Constraint\"")]
fn chooser_lists_point_then_constraint(world: &mut ApplicationWorld) {
    let row = world.run("Select Other");
    let mut items: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            run.minimum[0] > row.maximum[0]
                && (run.minimum[1] - row.minimum[1]).abs() < 150.
                && matches!(run.text.as_str(), "Point" | "Constraint")
        })
        .map(|run| (run.text.clone(), run.minimum[1]))
        .collect();
    items.sort_by(|a, b| a.1.total_cmp(&b.1));
    assert!(
        items.len() >= 2 && items[0].0 == "Point" && items[1].0 == "Constraint",
        "expected Point followed by Constraint in Select Other; got {items:?}"
    );
}

#[when("the user chooses \"2. Constraint\"")]
fn choose_constraint_from_chooser(world: &mut ApplicationWorld) {
    let row = world.run("Select Other").clone();
    let target = world
        .frame
        .runs
        .iter()
        .find(|run| {
            run.minimum[0] > row.maximum[0]
                && (run.minimum[1] - row.minimum[1]).abs() < 150.
                && run.text == "Constraint"
        })
        .expect("Constraint candidate in Select Other")
        .center();
    world.sketch_click(diagnostics::pointer_pixels(target));
    world.pump(Vec::new());
}

#[then("the original ellipse and its major-axis indicator are highlighted")]
fn original_ellipse_and_axis_highlighted(world: &mut ApplicationWorld) {
    let src_id = h::OFFSET_MEM
        .with(|slot| slot.borrow().source_ellipse_id)
        .expect("source ellipse");
    let mark = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .find(|m| m.text == "H")
        .expect("Horizontal constraint mark");
    assert!(mark.related.contains(&src_id));
}

#[then("the offset curve remains visible")]
fn offset_curve_remains_visible(world: &mut ApplicationWorld) {
    assert_eq!(h::current_sketch(world).ellipses().len(), 2);
}

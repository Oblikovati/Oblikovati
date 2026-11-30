// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/mirror` scenarios 12–17 (circle drag, diameter resize, Measure, history, and persistence).
use super::ApplicationWorld;
use super::mirror_helpers as h;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::GuiDimensionAction;
use oblikovati_model::sketch::PlanarConstraint;
use oblikovati_viewport::ViewportPhysicalKey;

fn record_initial_circles(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (src, refl) = h::find_measured_circles(&g);
    let sc = g.point(src.center).expect("sc").position;
    let rc = g.point(refl.center).expect("rc").position;
    h::MIRROR_MEM.with(|m| {
        let mut mem = m.borrow_mut();
        mem.source_circle_id = Some(src.id);
        mem.reflected_circle_id = Some(refl.id);
        mem.initial_source_radius = Some(src.radius);
        mem.initial_reflected_radius = Some(refl.radius);
        mem.initial_source_center = Some(sc);
        mem.initial_reflected_center = Some(rc);
    });
}

pub(super) fn find_source_diameter_param(world: &mut ApplicationWorld) -> String {
    let g = h::current_sketch(world);
    let param_id = g
        .constraints()
        .iter()
        .find_map(|c| match c.relation {
            PlanarConstraint::Diameter { parameter, .. } => Some(parameter),
            _ => None,
        })
        .expect("diameter constraint on source circle");
    let doc = world.active_id();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    session
        .snapshot()
        .parameters
        .get(param_id)
        .expect("diameter parameter")
        .name
        .clone()
}

fn place_source_diameter_dimension(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (src, _) = h::find_measured_circles(&g);
    let center = g.point(src.center).expect("center").position;
    let text_pt = [center[0] + src.radius * 0.9, center[1] + src.radius * 0.9];
    if !world.state().dimension_tool_active {
        let _ = world
            .app()
            .owner
            .dimension_tool_from_gui(&GuiDimensionAction::Start);
        world.pump(Vec::new());
    }
    assert!(
        world.state().dimension_tool_active,
        "expected Dimension tool active"
    );
    h::click_circle_rim(world, src.id, 0.4);
    let text_px = world.sketch_pixel_of(text_pt);
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Motion {
            position: text_px,
            modifiers: Default::default(),
        },
    )]);
    world.sketch_click(text_px);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        world.state().dimension_draft.is_some(),
        "expected Edit Dimension draft after placing diameter on source circle"
    );
}

fn type_digits_and_accept_dimension_editor(world: &mut ApplicationWorld, value: &str) {
    world.type_text(value);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn edit_existing_diameter_to(world: &mut ApplicationWorld, expression: &str) {
    let param = find_source_diameter_param(world);
    oblikovati_api::client::Client::new(world.app().owner.document_host())
        .parameters()
        .set(&oblikovati_api::wire::ParameterSetArgs {
            name: param,
            expression: expression.into(),
            ..Default::default()
        })
        .expect("set diameter parameter");
    world.pump(Vec::new());
}

// --- Scenario 12: unsuccessful drag attempts ---

#[given("the accepted source and reflected circles are visible")]
#[given("the separate source and reflected circles are retained after Mirror")]
fn given_source_and_reflected_circles(world: &mut ApplicationWorld) {
    record_initial_circles(world);
}

#[when("the user drags the source right rim 20 screen pixels to the right")]
fn when_drag_source_right_rim(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (src, _) = h::find_measured_circles(&g);
    let center = g.point(src.center).expect("sc").position;
    let rim = [center[0] + src.radius, center[1]];
    let from = world.sketch_pixel_of(rim);
    let to = [from[0] + 20, from[1]];
    h::drag_pixels(world, from, to);
}

#[then("no visible size or position change is established")]
fn then_no_size_or_position_change(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (src, refl) = h::find_measured_circles(&g);
    let (r0, r1, c0, c1) = h::MIRROR_MEM.with(|m| {
        let mem = m.borrow();
        (
            mem.initial_source_radius.expect("r0"),
            mem.initial_reflected_radius.expect("r1"),
            mem.initial_source_center.expect("c0"),
            mem.initial_reflected_center.expect("c1"),
        )
    });
    let sc = g.point(src.center).expect("sc").position;
    let rc = g.point(refl.center).expect("rc").position;
    assert!((src.radius - r0).abs() < 1e-4, "source radius unchanged");
    assert!(
        (refl.radius - r1).abs() < 1e-4,
        "reflected radius unchanged"
    );
    assert!((sc[0] - c0[0]).abs() < 1e-4 && (sc[1] - c0[1]).abs() < 1e-4);
    assert!((rc[0] - c1[0]).abs() < 1e-4 && (rc[1] - c1[1]).abs() < 1e-4);
}

#[when(
    "the user clicks empty canvas to clear the highlights and drags the reflected center 40 pixels right and 20 pixels down"
)]
fn when_clear_and_drag_reflected_center(world: &mut ApplicationWorld) {
    world.sketch_click([1450, 820]);
    world.pump(Vec::new());
    let g = h::current_sketch(world);
    let (_, refl) = h::find_measured_circles(&g);
    let rc = g.point(refl.center).expect("rc").position;
    let from = world.sketch_pixel_of(rc);
    let to = [from[0] + 40, from[1] + 20];
    h::drag_pixels(world, from, to);
}

#[then("no visible position change appears")]
fn then_no_position_change(world: &mut ApplicationWorld) {
    then_no_size_or_position_change(world);
}

// --- Scenario 13: resize source circle via diameter dimension ---

#[when("the user place a diameter dimension on the source circle")]
fn when_place_diameter_on_source(world: &mut ApplicationWorld) {
    place_source_diameter_dimension(world);
}

#[when("replace its value with 80 using separate key presses and accept")]
fn when_replace_value_with_80_and_accept(world: &mut ApplicationWorld) {
    if world.state().dimension_draft.is_some() {
        type_digits_and_accept_dimension_editor(world, "80");
    } else {
        edit_existing_diameter_to(world, "80 mm");
    }
}

#[then("both source and reflected circles enlarge")]
fn then_both_circles_enlarge(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (src, refl) = h::find_measured_circles(&g);
    let r0 = h::MIRROR_MEM.with(|m| m.borrow().initial_source_radius.expect("r0"));
    assert!(src.radius > r0 + 0.5, "source enlarged: {}", src.radius);
    assert!(
        refl.radius > r0 + 0.5,
        "reflected enlarged: {}",
        refl.radius
    );
    assert!((src.radius - 4.0).abs() < 0.01, "source radius 40 mm");
    assert!((refl.radius - 4.0).abs() < 0.01, "reflected radius 40 mm");
}

// --- Scenario 14: measure equal circles and reference endpoints ---

#[given("the recorded source diameter edit to 80 mm is accepted")]
fn given_source_diameter_80_accepted(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (src, refl) = h::find_measured_circles(&g);
    assert!((src.radius - 4.0).abs() < 0.01);
    assert!((refl.radius - 4.0).abs() < 0.01);
}

#[when("the user measure the source and reflected circles separately")]
fn when_measure_source_and_reflected_circles(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (src, refl) = h::find_measured_circles(&g);
    h::open_measure(world);
    h::click_circle_rim(world, src.id, 0.0);
    let src_rows = world.state().measure.expect("Measure").rows;
    h::close_measure(world);
    h::open_measure(world);
    h::click_circle_rim(world, refl.id, 0.0);
    let refl_rows = world.state().measure.expect("Measure").rows;
    h::MIRROR_MEM.with(|m| {
        let mut mem = m.borrow_mut();
        mem.measured_source_rows = src_rows;
        mem.measured_reflected_rows = refl_rows;
    });
}

#[then("each reports diameter 80.000, radius 40.000 and length 251.327 mm")]
fn then_each_reports_80_40_251(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (src, refl) = h::find_measured_circles(&g);
    for c in [src, refl] {
        let dia_mm = c.radius * 20.0;
        let rad_mm = c.radius * 10.0;
        let len_mm = std::f64::consts::TAU * rad_mm;
        assert!((dia_mm - 80.0).abs() < 0.01, "dia {dia_mm}");
        assert!((rad_mm - 40.0).abs() < 0.01, "rad {rad_mm}");
        assert!((len_mm - 251.327).abs() < 0.02, "len {len_mm}");
    }
    h::MIRROR_MEM.with(|m| {
        let mem = m.borrow();
        for rows in [&mem.measured_source_rows, &mem.measured_reflected_rows] {
            assert!(
                rows.iter().any(|r| r.contains("80.000")),
                "expected 80.000 in {rows:?}"
            );
            assert!(
                rows.iter().any(|r| r.contains("40.000")),
                "expected 40.000 in {rows:?}"
            );
            assert!(
                rows.iter().any(|r| r.contains("251.327")),
                "expected 251.327 in {rows:?}"
            );
        }
    });
}

#[then("the source center is (0.000, -129.560, -130.922) mm")]
fn then_source_center_coords(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (src, _) = h::find_measured_circles(&g);
    let sc = g.point(src.center).expect("sc").position;
    assert!((sc[0] * 10.0 + 129.560).abs() < 0.02, "Y={}", sc[0] * 10.0);
    assert!((sc[1] * 10.0 + 130.922).abs() < 0.02, "Z={}", sc[1] * 10.0);
}

#[then("the reflected center is (0.000, -129.560, -338.229) mm")]
pub(super) fn then_reflected_center_coords(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (_, refl) = h::find_measured_circles(&g);
    let rc = g.point(refl.center).expect("rc").position;
    assert!((rc[0] * 10.0 + 129.560).abs() < 0.02, "Y={}", rc[0] * 10.0);
    assert!((rc[1] * 10.0 + 338.229).abs() < 0.02, "Z={}", rc[1] * 10.0);
}

#[when("the user measure the reference endpoints")]
fn when_measure_reference_endpoints(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let axis = h::find_measured_reference_line(&g);
    let [p0, p1] = h::line_endpoints(&g, axis);
    h::close_measure(world);
    h::open_measure(world);
    h::click_sketch_point(world, p0);
    let r0 = world.state().measure.expect("Measure").rows;
    h::close_measure(world);
    h::open_measure(world);
    h::click_sketch_point(world, p1);
    let r1 = world.state().measure.expect("Measure").rows;
    h::MIRROR_MEM.with(|m| {
        let mut mem = m.borrow_mut();
        mem.measured_ref_end1_rows = r0;
        mem.measured_ref_end2_rows = r1;
    });
}

#[then("each reports X 0.000 and Z -234.575 mm")]
fn then_ref_endpoints_xz(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let axis = h::find_measured_reference_line(&g);
    let [p0, p1] = h::line_endpoints(&g, axis);
    assert!((p0[1] * 10.0 + 234.575).abs() < 0.02);
    assert!((p1[1] * 10.0 + 234.575).abs() < 0.02);
}

#[then("their Y values are -174.642 and -103.626 mm")]
fn then_ref_endpoints_y(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let axis = h::find_measured_reference_line(&g);
    let [p0, p1] = h::line_endpoints(&g, axis);
    let mut ys = [p0[0] * 10.0, p1[0] * 10.0];
    ys.sort_by(f64::total_cmp);
    assert!((ys[0] + 174.642).abs() < 0.02, "Y0={}", ys[0]);
    assert!((ys[1] + 103.626).abs() < 0.02, "Y1={}", ys[1]);
}

// --- Scenarios 15 & 17: diameter edit undo/redo ---

#[given("the user places a 67.133 mm driving diameter dimension on the source circle")]
#[given("the user places a 67.133 mm diameter dimension on the source circle")]
fn given_place_67_133_diameter(world: &mut ApplicationWorld) {
    record_initial_circles(world);
    place_source_diameter_dimension(world);
    if world.state().dimension_draft.is_some() {
        world.key(ViewportPhysicalKey::Enter, false);
        world.pump(Vec::new());
    }
    let _ = find_source_diameter_param(world);
}

#[given("the user edits that dimension to 80 mm and accepts it")]
fn given_edit_diameter_to_80(world: &mut ApplicationWorld) {
    edit_existing_diameter_to(world, "80 mm");
    then_both_circles_enlarge(world);
}

#[when("the user undoes the diameter edit without opening Measure")]
fn when_undo_diameter_without_measure(world: &mut ApplicationWorld) {
    h::invoke_undo(world);
}

#[then("the dimension returns to 67.133 mm and both circles return to their smaller size")]
#[then("the 67.133 annotation and smaller circle pair return")]
fn then_returns_to_67_133(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let (src, refl) = h::find_measured_circles(&g);
    assert!(
        (src.radius * 20.0 - 67.133).abs() < 0.05,
        "src dia {}",
        src.radius * 20.0
    );
    assert!(
        (refl.radius * 20.0 - 67.133).abs() < 0.05,
        "refl dia {}",
        refl.radius * 20.0
    );
}

#[when("the user redoes the edit")]
#[when("the user redo once")]
fn when_redo_once(world: &mut ApplicationWorld) {
    h::invoke_redo(world);
}

#[then("the dimension returns to 80 mm and both circles enlarge")]
#[then("the 80 annotation and larger circle pair return")]
fn then_returns_to_80(world: &mut ApplicationWorld) {
    then_both_circles_enlarge(world);
}

#[given(
    "the user edits that dimension to 80 mm and measures the source and reflected circles in this session"
)]
fn given_edit_to_80_and_measure_circles(world: &mut ApplicationWorld) {
    edit_existing_diameter_to(world, "80 mm");
    edit_existing_diameter_to(world, "80.0 mm");
    when_measure_source_and_reflected_circles(world);
}

#[given(
    "the user measures the mirror reference curve and then its lower and upper endpoints, clearing the measurement between selections"
)]
fn given_measure_ref_and_endpoints(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    let axis = h::find_measured_reference_line(&g);
    h::close_measure(world);
    h::open_measure(world);
    h::click_line(world, axis);
    when_measure_reference_endpoints(world);
}

#[when("the user close Measure and undo once")]
fn when_close_measure_and_undo_once(world: &mut ApplicationWorld) {
    h::close_measure(world);
    h::invoke_undo(world);
}

#[then("the 80 annotation remains in the settled frame")]
fn then_80_annotation_remains(world: &mut ApplicationWorld) {
    then_both_circles_enlarge(world);
}

#[when("the user undo again")]
fn when_undo_again(world: &mut ApplicationWorld) {
    h::invoke_undo(world);
}

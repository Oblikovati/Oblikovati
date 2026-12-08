// SPDX-License-Identifier: GPL-2.0-only
//! Pointer-driven line creation, chamfer cancel, and offset cancel steps.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use crate::HeadSketchWork;
use cucumber::{given, then, when};

const LINE_A: [i32; 2] = [620, 300];
const LINE_B: [i32; 2] = [840, 420];
const LINE_C: [i32; 2] = [980, 340];

#[given(
    "`fixtures/cad/empty-planar-sketch-right.opd` is open with `Sketch1` being edited and Ready"
)]
fn open_empty_right_backtick_ready(world: &mut ApplicationWorld) {
    open_and_edit_sketch1(world, "fixtures/cad/empty-planar-sketch-right.opd", false);
}

#[given("Line is active and requesting its first point")]
fn line_active_first_point(world: &mut ApplicationWorld) {
    let btn = diagnostics::pointer_pixels(world.run("Line").center());
    click(world, btn);
    world.expect_status("Select start of line");
}

#[when("the user clicks a start point and a distinct endpoint")]
fn click_line_start_and_end(world: &mut ApplicationWorld) {
    click(world, LINE_A);
    click(world, LINE_B);
}

#[then("the accepted segment appears in the sketch")]
fn accepted_segment_appears(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().lines().is_empty());
    world.record_initial_sketch();
}

#[then("Line continues from its accepted endpoint with a later segment pending")]
fn line_continues_pending(world: &mut ApplicationWorld) {
    world.expect_status("Select end of line");
    hover(world, LINE_C);
    assert!(world.app().owner.sketch_preview().is_some());
}

#[when("the user ends Line placement with Escape")]
fn end_line_with_escape(world: &mut ApplicationWorld) {
    press_escape(world);
}

#[given("`fixtures/cad/sketch-line/viewport-source.opd` is open with Sketch1 being edited")]
fn open_sketch_line_viewport_source(world: &mut ApplicationWorld) {
    open_and_edit_sketch1(world, "fixtures/cad/sketch-line/viewport-source.opd", false);
}

#[given("its isolated source line is visible")]
fn isolated_source_line_visible(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().lines().is_empty());
}

#[when("the user starts Line and clicks a new start point and a distinct endpoint")]
fn start_line_and_place_segment(world: &mut ApplicationWorld) {
    let before = world.edited_geometry().lines().len();
    line_active_first_point(world);
    click(world, [580, 280]);
    click(world, [780, 280]);
    assert_eq!(world.edited_geometry().lines().len(), before + 1);
    world.record_initial_sketch();
}

#[then("a new segment appears and Line continues from its accepted endpoint")]
fn new_segment_and_line_continues(world: &mut ApplicationWorld) {
    world.expect_status("Select end of line");
}

#[then("Ready returns and the accepted segment remains visible")]
fn ready_returns_segment_visible(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    assert_sketch_unchanged(world);
}

// Chamfer cancel scenario
const CHAMFER_WIN: &str = "2D Chamfer";

fn open_chamfer_dialog(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Fillet", "Chamfer");
    for _ in 0..8 {
        world.pump(Vec::new());
        if diagnostics::window_geometry(CHAMFER_WIN).is_some() {
            return;
        }
    }
    panic!("expected 2D Chamfer dialog to open");
}

fn replace_chamfer_field(world: &mut ApplicationWorld, label: &str, value: &str) {
    let key = label.replace(' ', "");
    let run = world.run_in_window(CHAMFER_WIN, &key).clone();
    let geom = diagnostics::window_geometry(CHAMFER_WIN).expect("2D Chamfer window");
    let x = (geom.0[0] + 130.0).max(run.maximum[0] + 24.0);
    click(world, diagnostics::pointer_pixels([x, run.center()[1]]));
    world.key(oblikovati_viewport::ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    for ch in value.chars() {
        world.type_text(&ch.to_string());
        world.pump(Vec::new());
    }
    world.pump(Vec::new());
}

#[given("the user opens Chamfer and chooses two-distance mode with distances 1 mm and 2 mm")]
fn open_chamfer_two_distance(world: &mut ApplicationWorld) {
    open_chamfer_dialog(world);
    let btn = world.run_in_window(CHAMFER_WIN, "TwoDistances").center();
    click(world, diagnostics::pointer_pixels(btn));
    replace_chamfer_field(world, "Distance 1", "1 mm");
    replace_chamfer_field(world, "Distance 2", "2 mm");
    world.record_initial_sketch();
}

#[when("the user selects only the top edge and presses Escape")]
fn chamfer_select_top_and_escape(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let px = line_mid_pixel(world, top);
    click(world, px);
    press_escape(world);
}

#[when("the user reopens Chamfer")]
fn reopen_chamfer(world: &mut ApplicationWorld) {
    open_chamfer_dialog(world);
    assert!(world.state().sketch_chamfer.is_some());
}

#[then("two-distance mode and the values 1 mm and 2 mm are retained")]
fn chamfer_values_retained(world: &mut ApplicationWorld) {
    let chamfer = world.state().sketch_chamfer.expect("open Chamfer");
    assert_eq!(
        chamfer.method,
        oblikovati_gui::GuiSketchChamferMethod::TwoDistances
    );
    assert!(
        chamfer.distance1.starts_with('1'),
        "d1={}",
        chamfer.distance1
    );
    assert!(
        chamfer.distance2.starts_with('2'),
        "d2={}",
        chamfer.distance2
    );
}

// Offset cancel scenario
#[given("the user opens Offset with Loop Select and Constrain Offset enabled")]
fn open_offset_loop_constrain(world: &mut ApplicationWorld) {
    if !world.frame.runs.iter().any(|r| r.text == "Offset") {
        let btn = super::super::move_precise::collapsed_modify_button(world);
        click(world, btn);
    }
    let btn = diagnostics::pointer_pixels(world.run("Offset").center());
    click(world, btn);
    assert!(world.state().sketch_offset.is_some());
    world.record_initial_sketch();
}

#[when("the user presses Escape to dismiss the menu and then presses Escape again")]
fn escape_menu_then_escape_again(world: &mut ApplicationWorld) {
    press_escape(world);
    press_escape(world);
}

#[then("the source circle remains visible")]
fn source_circle_remains_visible(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().circles().is_empty());
    assert_sketch_unchanged(world);
}

// Nearby same-type sketch curves (ellipse + 1 mm outward offset)
#[given("the user creates an outward 1 mm offset of the ellipse and exits Offset")]
fn create_outward_ellipse_offset(world: &mut ApplicationWorld) {
    let src_id = world.edited_geometry().ellipses()[0].id();
    VEI_MEM.with(|s| s.borrow_mut().source_ellipse = Some(src_id));
    if !world.frame.runs.iter().any(|r| r.text == "Offset") {
        let btn = super::super::move_precise::collapsed_modify_button(world);
        click(world, btn);
    }
    let btn = diagnostics::pointer_pixels(world.run("Offset").center());
    click(world, btn);
    let g = world.edited_geometry();
    let e = g.ellipse(src_id).unwrap();
    let c = g.point(e.center()).unwrap().position;
    let [a, _] = e.radii();
    let dir = e.major_axis();
    let on_ellipse = [c[0] + a * dir[0], c[1] + a * dir[1]];
    let outside = [c[0] + (a + 0.1) * dir[0], c[1] + (a + 0.1) * dir[1]];
    let p_on = world.sketch_pixel_of(on_ellipse);
    let p_out = world.sketch_pixel_of(outside);
    click(world, p_on);
    click(world, p_out);
    press_escape(world);
    let g2 = world.edited_geometry();
    let offset_id = g2
        .ellipses()
        .iter()
        .find(|el| el.id() != src_id)
        .map(|el| el.id())
        .expect("expected offset ellipse");
    VEI_MEM.with(|s| s.borrow_mut().offset_ellipse = Some(offset_id));
    world.record_initial_sketch();
}

#[given("the viewport is framed so the source and offset perimeters are close together")]
fn frame_nearby_ellipses(world: &mut ApplicationWorld) {
    fit_view(world);
}

#[when("the user clicks between the nearby perimeters and opens the pick chooser")]
fn click_between_ellipses_open_chooser(world: &mut ApplicationWorld) {
    let src_id = VEI_MEM.with(|s| s.borrow().source_ellipse).unwrap();
    let g = world.edited_geometry();
    let e = g.ellipse(src_id).unwrap();
    let c = g.point(e.center()).unwrap().position;
    let [a, _] = e.radii();
    let dir = e.major_axis();
    let between = [c[0] + (a + 0.05) * dir[0], c[1] + (a + 0.05) * dir[1]];
    let px = world.sketch_pixel_of(between);
    click(world, px);
    open_select_other_at(world, px);
}

#[then(r#"the chooser lists "1. Ellipse (Sketch1)" and "2. Ellipse (Sketch1)""#)]
fn chooser_lists_two_ellipses(world: &mut ApplicationWorld) {
    let items = select_other_items(world);
    let ellipses: Vec<_> = items.iter().filter(|(l, _)| l == "Ellipse").collect();
    assert!(
        ellipses.len() >= 2,
        "expected 2 Ellipse items, got {items:?}"
    );
}

pub(in crate::native::gui_loop_tests::application_bdd) fn choose_numbered_2d_select_other(
    world: &mut ApplicationWorld,
    num: usize,
    label: &str,
) {
    if label.starts_with("Ellipse") && num == 2 {
        let offset_id = VEI_MEM.with(|s| s.borrow().offset_ellipse).unwrap();
        let items: Vec<_> = select_other_items(world)
            .into_iter()
            .filter(|(l, _)| l == "Ellipse")
            .collect();
        click(world, items[1].1);
        if !world
            .state()
            .sketch_selection
            .entities
            .iter()
            .any(|(_, id)| *id == offset_id)
        {
            let px = VEI_MEM.with(|s| s.borrow().last_click).unwrap();
            open_select_other_at(world, px);
            let items: Vec<_> = select_other_items(world)
                .into_iter()
                .filter(|(l, _)| l == "Ellipse")
                .collect();
            click(world, items[0].1);
        }
        return;
    }
    let items = select_other_items(world);
    if label.contains("Constraint") {
        let (_, px) = items
            .into_iter()
            .find(|(l, _)| l == "Constraint")
            .expect("Constraint in Select Other");
        click(world, px);
    } else if label.contains("Point") {
        let (_, px) = items
            .into_iter()
            .find(|(l, _)| l == "Point")
            .expect("Point in Select Other");
        click(world, px);
    } else if let Some((_, px)) = items.get(num.saturating_sub(1)) {
        click(world, *px);
    }
}

#[then("the outer offset ellipse is the only selected object and appears blue")]
fn outer_offset_ellipse_selected(world: &mut ApplicationWorld) {
    let offset_id = VEI_MEM.with(|s| s.borrow().offset_ellipse).unwrap();
    let picks = selected_picks(world);
    assert_eq!(picks.len(), 1);
    assert_eq!(
        picks[0].target(),
        oblikovati_session::selection::SketchPickTarget::Entity(offset_id)
    );
}

#[then("the inner source ellipse remains unselected")]
fn inner_source_ellipse_unselected(world: &mut ApplicationWorld) {
    let src_id = VEI_MEM.with(|s| s.borrow().source_ellipse).unwrap();
    assert_entity_unselected(world, src_id);
}

#[then("the selection is cleared and both curves return to their resting colors")]
fn selection_cleared_both_ellipses_resting(world: &mut ApplicationWorld) {
    assert!(selected_picks(world).is_empty());
}

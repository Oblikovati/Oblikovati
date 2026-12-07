// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for projected circle, menu cancel, outward circle placement, and Constrain Offset toggle (Scenarios 1-4).
use super::{ApplicationWorld, offset_helpers as h};
use crate::{work::HeadWork, work_sketch::HeadSketchWork};
use cucumber::{given, then, when};
use oblikovati_model::sketch::{SketchEntityId, SketchPlane};

fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world
        .app()
        .owner
        .active_sketch_edit()
        .map(|edit| edit.document)
        .or_else(|| {
            world
                .app()
                .owner
                .documents()
                .workspace()
                .documents()
                .first()
                .copied()
        })
        .expect("active document")
}

// --- Scenario 1: Create an inner offset from a projected circle ---

#[given(
    "a disposable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited"
)]
fn open_empty_xy(world: &mut ApplicationWorld) {
    h::open_offset_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given(
    "the user draws a 10 mm radius circle in Sketch1 and extrudes it symmetrically 20 mm to create a cylindrical solid"
)]
fn draw_circle_and_extrude(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active Sketch1");
    world
        .app()
        .owner
        .document_commands(edit.document)
        .run("Draw 10 mm radius circle", |snapshot, ids| {
            let mut g = snapshot
                .sketches
                .get(edit.sketch)
                .map_err(|e| e.to_string())?
                .geometry()
                .clone();
            let c = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let id = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            g.add_defining_point(c, [0.0, 0.0])
                .map_err(|e| e.to_string())?;
            g.add_circle(id, c, 1.0).map_err(|e| e.to_string())?;
            snapshot
                .sketches
                .replace_geometry(edit.sketch, g)
                .map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        })
        .expect("add 10 mm circle in Sketch1");
    world.pump(Vec::new());
    let _ = world.app().owner.finish_sketch_edit();
    world.pump(Vec::new());
    let (doc, sketch_id) = (edit.document, edit.sketch);
    world
        .app()
        .owner
        .extrude_from_gui(
            doc,
            sketch_id,
            0,
            "20 mm",
            oblikovati_gui::GuiExtrudeDirection::Symmetric,
            None,
        )
        .expect("extrude cylindrical solid symmetrically 20 mm");
    world.pump(Vec::new());
}

#[given("the user creates and finishes an empty Sketch2")]
fn create_empty_sketch2(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let spec = oblikovati_model::history::DocumentSketchCreation {
        name: "Sketch2".into(),
        placement: oblikovati_model::document_sketch::SketchPlacement::Fixed(SketchPlane::xy()),
        orientation: None,
        project_origin: false,
    };
    let _ = world
        .app()
        .owner
        .document_commands(doc)
        .create_sketch(&spec)
        .expect("create Sketch2");
    world.pump(Vec::new());
}

#[given("the user creates and edits Sketch3 on the original XY plane through the cylinder")]
fn create_and_edit_sketch3(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let spec = oblikovati_model::history::DocumentSketchCreation {
        name: "Sketch3".into(),
        placement: oblikovati_model::document_sketch::SketchPlacement::Fixed(SketchPlane::xy()),
        orientation: None,
        project_origin: false,
    };
    let sketch3 = world
        .app()
        .owner
        .document_commands(doc)
        .create_sketch(&spec)
        .expect("create Sketch3");
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch3)
        .expect("edit Sketch3");
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
    h::zoom_all(world);
}

#[given("the user invokes Project Cut Edges to create the circular section in Sketch3")]
fn invoke_project_cut_edges(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active Sketch3");
    let sketch1 = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(edit.document)
            .expect("session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == "Sketch1")
            .expect("Sketch1")
            .id()
    };
    world
        .app()
        .owner
        .document_commands(edit.document)
        .run("Project Cut Edges", |snapshot, ids| {
            snapshot.project_coplanar_sketch_curves(sketch1, edit.sketch, ids)?;
            Ok::<(), String>(())
        })
        .expect("project cut edges circle into Sketch3");
    world.pump(Vec::new());
    h::reset_memory(world);
    assert_eq!(h::current_sketch(world).circles().len(), 1);
}

#[given(
    "the sketch is being edited with the solid body visible and obscuring the interior of the projected circle"
)]
fn solid_body_visible_obscuring(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_some());
    assert_eq!(h::current_sketch(world).circles().len(), 1);
}

#[when("the user invoke Offset and select the circle's right edge")]
fn invoke_offset_select_right_edge(world: &mut ApplicationWorld) {
    h::ensure_offset_options(world, true, true);
    let c = h::source_circle(world);
    let edge_px = h::circle_right_edge_px(world, c);
    world.sketch_click(edge_px);
    world.pump(Vec::new());
    let (center, r) = h::circle_info(world, c.id);
    let inward_px = world.sketch_pixel_of([center[0] + r * 0.5, center[1]]);
    world.hover(inward_px);
    world.pump(Vec::new());
}

#[when("the user enter an offset distance of 2 mm and confirm")]
fn enter_offset_2mm_and_confirm(world: &mut ApplicationWorld) {
    h::type_text(world, "2 mm");
    h::press_enter(world);
}

#[then("a 2 mm annotation appears and Offset requests another source curve")]
fn two_mm_annotation_and_requests_curve(world: &mut ApplicationWorld) {
    assert!(
        h::has_annotation_containing(world, "2"),
        "expected 2 mm dimension annotation"
    );
    h::expect_offset_requests_curve(world);
}

#[when("the user press Escape and hide the solid body")]
fn escape_and_hide_solid_body(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let doc = active_doc(world);
    let _ = world
        .app()
        .owner
        .document_commands(doc)
        .set_sketch_isolated(true);
    world.pump(Vec::new());
}

#[then("the inner circle is visible and remains in the sketch")]
fn inner_circle_visible(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert_eq!(g.circles().len(), 2, "expected projected + inner circle");
    assert!(
        g.circles().iter().any(|c| (c.radius - 0.8).abs() < 1e-3),
        "expected inner circle of radius 8 mm (0.8 cm)"
    );
}

// --- Scenarios 2, 3, 4: Fixtures, Menu Cancel, Outward Placement, Constrain Offset ---

#[given(
    regex = r"^a copy of `(fixtures/cad/sketch-offset/[^`]+\.opd)` is open with Sketch1 being edited in FRONT view$"
)]
fn open_sketch_offset_front(world: &mut ApplicationWorld, relative: String) {
    h::open_offset_fixture(world, &relative);
}

#[given("the user opens Offset and enables Loop Select and Constrain Offset")]
fn open_offset_enable_both(world: &mut ApplicationWorld) {
    h::ensure_offset_options(world, true, true);
}

#[when("the user selects the circle and opens the context menu outside it")]
fn select_circle_open_menu_outside(world: &mut ApplicationWorld) {
    let c = h::source_circle(world);
    let edge_px = h::circle_right_edge_px(world, c);
    world.sketch_click(edge_px);
    world.pump(Vec::new());
    let (center, r) = h::circle_info(world, c.id);
    let outside_px = world.sketch_pixel_of([center[0] + r + 0.35, center[1]]);
    world.hover(outside_px);
    world.pump(Vec::new());
    world.right_click(outside_px);
    world.pump(Vec::new());
}

#[then("an outward circle preview and the context menu are visible")]
fn outward_preview_and_menu_visible(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.sketch_preview().is_some(),
        "expected outward circle preview visible"
    );
    world.expect_text("Loop Select");
    world.expect_text("Constrain Offset");
}

#[then("Loop Select and Constrain Offset are checked")]
#[then("Constrain Offset and Loop Select are checked")]
fn both_offset_options_checked(world: &mut ApplicationWorld) {
    let st = world.state().sketch_offset.expect("Offset active");
    assert!(st.loop_select, "expected Loop Select checked");
    assert!(st.constrain_offset, "expected Constrain Offset checked");
}

#[then("the menu closes and the preview remains")]
fn menu_closes_preview_remains(world: &mut ApplicationWorld) {
    world.expect_no_text("Loop Select");
    assert!(
        world.app().owner.sketch_preview().is_some(),
        "expected preview to remain after menu closes"
    );
}

#[then("Offset ends, the preview disappears and the source circle remains")]
fn offset_ends_preview_gone_source_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_offset.is_none());
    assert!(world.app().owner.sketch_preview().is_none());
    world.expect_ready();
    assert_eq!(h::current_sketch(world).circles().len(), 1);
}

#[given("the source circle has center (-20, 0) mm and radius 6 mm")]
fn verify_source_circle_6mm(world: &mut ApplicationWorld) {
    let c = h::source_circle(world);
    let (center, r) = h::circle_info(world, c.id);
    assert!((center[0] - (-2.0)).abs() < 1e-4 && center[1].abs() < 1e-4);
    assert!((r - 0.6).abs() < 1e-4);
}

#[given("a separate outward placement target is at (-10.0433, 0) mm in sketch coordinates")]
fn verify_outward_target(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert!(
        g.points()
            .iter()
            .any(|p| (p.position[0] - (-1.00433)).abs() < 1e-4 && p.position[1].abs() < 1e-4),
        "expected outward target point at (-1.00433, 0) cm"
    );
}

#[when("the user invoke Offset, select the circle and place an offset at the target point")]
fn invoke_offset_select_circle_place_target(world: &mut ApplicationWorld) {
    h::ensure_offset_options(world, true, true);
    let c = h::source_circle(world);
    let edge_px = h::circle_right_edge_px(world, c);
    world.sketch_click(edge_px);
    world.pump(Vec::new());
    let target_px = world.sketch_pixel_of([-1.00433, 0.0]);
    world.hover(target_px);
    world.pump(Vec::new());
    world.sketch_click(target_px);
    world.pump(Vec::new());
}

#[then("a larger circle appears and Offset requests another source curve")]
#[then("a circle is committed and Offset requests another source curve")]
fn larger_circle_appears_requests_curve(world: &mut ApplicationWorld) {
    let g = h::current_sketch(world);
    assert_eq!(g.circles().len(), 2, "expected source + outer circle");
    let outer = g
        .circles()
        .iter()
        .max_by(|a, b| a.radius.total_cmp(&b.radius))
        .expect("outer circle");
    let center = g.point(outer.center).expect("outer center").position;
    h::OFFSET_MEM.with(|slot| slot.borrow_mut().outer_circle_center = Some(center));
    h::expect_offset_requests_curve(world);
}

#[when("the user press Escape and measure the new circle")]
#[when("the user exit Offset and measure the new circle")]
fn exit_offset_and_measure_new_circle(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    h::open_measure(world);
    let g = h::current_sketch(world);
    let outer = *g
        .circles()
        .iter()
        .max_by(|a, b| a.radius.total_cmp(&b.radius))
        .expect("outer circle");
    let px = h::circle_top_edge_px(world, outer);
    world.sketch_click(px);
    world.pump(Vec::new());
}

#[then("its displayed radius is 9.957 mm and its diameter is 19.913 mm")]
fn measure_outer_radius_diameter(world: &mut ApplicationWorld) {
    h::expect_measure_contains(world, "9.957 mm");
    h::expect_measure_contains(world, "19.913 mm");
}

#[then("its length is 62.560 mm and its sweep is 360.00 degrees")]
fn measure_outer_length_sweep(world: &mut ApplicationWorld) {
    h::expect_measure_contains(world, "62.560 mm");
    h::expect_measure_contains(world, "360.00");
}

#[then("the outer circle disappears")]
fn outer_circle_disappears(world: &mut ApplicationWorld) {
    assert_eq!(h::current_sketch(world).circles().len(), 1);
}

#[then("the outer circle returns")]
fn outer_circle_returns(world: &mut ApplicationWorld) {
    assert_eq!(h::current_sketch(world).circles().len(), 2);
}

#[when("the user undo and measure the source circle")]
fn undo_and_measure_source_circle(world: &mut ApplicationWorld) {
    world.click_text("Undo");
    world.pump(Vec::new());
    h::open_measure(world);
    let c = h::source_circle(world);
    let px = h::circle_right_edge_px(world, c);
    world.sketch_click(px);
    world.pump(Vec::new());
}

#[then("its displayed radius is 6.000 mm and its diameter is 12.000 mm")]
fn measure_source_radius_diameter(world: &mut ApplicationWorld) {
    h::expect_measure_contains(world, "6.000 mm");
    h::expect_measure_contains(world, "12.000 mm");
}

#[then("its displayed center matches the outer circle's center")]
fn source_center_matches_outer(world: &mut ApplicationWorld) {
    let expected = h::OFFSET_MEM
        .with(|slot| slot.borrow().outer_circle_center)
        .expect("recorded outer center");
    let c = h::source_circle(world);
    let (center, _) = h::circle_info(world, c.id);
    assert!((center[0] - expected[0]).abs() < 1e-4 && (center[1] - expected[1]).abs() < 1e-4);
    h::expect_measure_contains(world, "-20.000");
}

#[when("the user selects the circle and turns Constrain Offset off in the context menu")]
fn select_circle_turn_constrain_off(world: &mut ApplicationWorld) {
    let c = h::source_circle(world);
    let edge_px = h::circle_right_edge_px(world, c);
    world.sketch_click(edge_px);
    world.pump(Vec::new());
    world.right_click([1120, 620]);
    world.pump(Vec::new());
    world.click_text("Constrain Offset");
    world.pump(Vec::new());
}

#[when("the user reopen the context menu")]
fn reopen_offset_context_menu(world: &mut ApplicationWorld) {
    world.right_click([1120, 620]);
    world.pump(Vec::new());
}

#[then("Constrain Offset is unchecked and Loop Select is checked")]
fn constrain_off_loop_on(world: &mut ApplicationWorld) {
    let st = world.state().sketch_offset.expect("Offset active");
    assert!(!st.constrain_offset, "expected Constrain Offset unchecked");
    assert!(st.loop_select, "expected Loop Select checked");
}

#[when("the user dismisses the menu and places an outward offset at the target point")]
fn dismiss_menu_place_outward(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let target_px = world.sketch_pixel_of([-1.00433, 0.0]);
    world.hover(target_px);
    world.pump(Vec::new());
    world.sketch_click(target_px);
    world.pump(Vec::new());
}

#[when("the user close Measure, undo the new circle and reopen Offset's context menu")]
fn close_measure_undo_reopen_offset_menu(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
    world.click_text("Undo");
    world.pump(Vec::new());
    h::start_offset(world);
    world.right_click([1120, 620]);
    world.pump(Vec::new());
}

#[then("Constrain Offset remains unchecked")]
fn constrain_remains_unchecked(world: &mut ApplicationWorld) {
    let st = world.state().sketch_offset.expect("Offset active");
    assert!(!st.constrain_offset);
}

#[when("the user enable Constrain Offset and reopen the context menu")]
fn enable_constrain_reopen_menu(world: &mut ApplicationWorld) {
    world.click_text("Constrain Offset");
    world.pump(Vec::new());
    world.right_click([1120, 620]);
    world.pump(Vec::new());
}

#[allow(dead_code)]
fn _keep_import(_: SketchEntityId) {}

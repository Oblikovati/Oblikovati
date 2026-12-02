// SPDX-License-Identifier: GPL-2.0-only
//! BDD step bindings for `features/sketch/project-geometry` Scenarios 07–12.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_model::history::SketchDimensionEdit;
use oblikovati_model::sketch::SketchEntityConstraintState;

// --- Scenario 07 & 08: Associative update & Finish history ---

#[given("the user projects the arc and line into Sketch3, exits the command and hides Sketch2")]
#[given(
    "the user projects the visible Sketch2 arc and dimensioned line into Sketch3, exits the command and hides Sketch2"
)]
fn project_arc_and_line_exit_hide(world: &mut ApplicationWorld) {
    h::project_arc_and_line_into_sketch3(world);
    h::set_sketch_visibility(world, "Sketch2", false);
}

#[given("the isolated projected line measures 10.000 mm")]
fn isolated_projected_line_measures_10mm(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world, "Sketch3");
    let line = g.lines().first().expect("projected line");
    let a = g.point(line.endpoints[0]).expect("p0").position;
    let b = g.point(line.endpoints[1]).expect("p1").position;
    let len_mm = (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0;
    assert!(
        (len_mm - 10.0).abs() < 1e-3,
        "expected 10.000 mm projected line, got {len_mm:.3} mm"
    );
}

#[when("the user edit source Sketch2 dimension d0 from 10 mm to 20 mm")]
fn edit_sketch2_d0_to_20mm(world: &mut ApplicationWorld) {
    h::edit_sketch_by_name(world, "Sketch2");
    let doc = h::active_doc(world);
    let sketch2 = h::sketch_id_by_name(world, "Sketch2");
    let dim_id = {
        let g = h::sketch_geometry(world, "Sketch2");
        g.dimensional_constraints()
            .next()
            .expect("d0 dimension in Sketch2")
            .0
            .id
    };
    world
        .app()
        .owner
        .document_commands(doc)
        .run("Edit Dimension", |snapshot, _| {
            snapshot
                .edit_sketch_dimension(
                    sketch2,
                    dim_id,
                    &SketchDimensionEdit {
                        target_expression: Some("20 mm".into()),
                        ..Default::default()
                    },
                )
                .map_err(|e| e.to_string())
        })
        .expect("edit Sketch2 d0 to 20 mm");
    world.pump(Vec::new());
}

#[when("the user finish the source sketch")]
fn finish_source_sketch(world: &mut ApplicationWorld) {
    h::finish_active_sketch(world);
}

#[then("source visibility returns to hidden")]
fn source_visibility_returns_hidden(world: &mut ApplicationWorld) {
    assert!(!h::sketch_visible(world, "Sketch2"));
}

#[when("the user open Measure and select the projected line")]
fn open_measure_select_projected_line(world: &mut ApplicationWorld) {
    h::edit_sketch_by_name(world, "Sketch3");
    h::open_measure(world);
    let g = h::sketch_geometry(world, "Sketch3");
    let line = g.lines().first().expect("expected projected line");
    let a = g.point(line.endpoints[0]).expect("p0").position;
    let b = g.point(line.endpoints[1]).expect("p1").position;
    let off_mid = [a[0] + (b[0] - a[0]) * 0.3, a[1] + (b[1] - a[1]) * 0.3];
    let plane = h::sketch_plane(world, "Sketch3");
    let px = h::sketch_point_pixel(world, plane, off_mid);
    world.sketch_click(px);
    world.pump(Vec::new());
}

#[then("its length is 20.000 mm")]
fn measured_length_20mm(world: &mut ApplicationWorld) {
    world.expect_measure("20.000 mm");
}

#[given("the user edits Sketch2 d0 from 10 mm to 20 mm and finishes that sketch in this session")]
fn given_edit_sketch2_d0_and_finish(world: &mut ApplicationWorld) {
    edit_sketch2_d0_to_20mm(world);
    finish_source_sketch(world);
}

#[then("source Sketch2 reopens with the 20 value retained")]
fn sketch2_reopens_with_20(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("Sketch2 reopened after Undo of Finish");
    assert_eq!(edit.sketch, h::sketch_id_by_name(world, "Sketch2"));
    let g = h::sketch_geometry(world, "Sketch2");
    let line = g.lines().first().expect("Sketch2 line");
    let a = g.point(line.endpoints[0]).expect("p0").position;
    let b = g.point(line.endpoints[1]).expect("p1").position;
    let len_mm = (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0;
    assert!((len_mm - 20.0).abs() < 1e-3, "expected 20 mm, got {len_mm}");
}

#[then("the source value returns to 10 and its line shortens")]
fn source_returns_to_10(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let g = h::sketch_geometry(world, "Sketch2");
    let line = g.lines().first().expect("Sketch2 line");
    let a = g.point(line.endpoints[0]).expect("p0").position;
    let b = g.point(line.endpoints[1]).expect("p1").position;
    let len_mm = (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0;
    assert!((len_mm - 10.0).abs() < 1e-3, "expected 10 mm, got {len_mm}");
}

#[when("the user press Ctrl+Y twice")]
fn press_ctrl_y_twice(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
    world.redo();
    world.pump(Vec::new());
}

#[then("the source 20 value and finished isolated projection state return")]
fn source_20_and_finished_projection_return(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_none());
    assert!(!h::sketch_visible(world, "Sketch2"));
    let g = h::sketch_geometry(world, "Sketch3");
    let line = g.lines().first().expect("projected line");
    let a = g.point(line.endpoints[0]).expect("p0").position;
    let b = g.point(line.endpoints[1]).expect("p1").position;
    let len_mm = (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0;
    assert!((len_mm - 20.0).abs() < 1e-3, "expected 20 mm, got {len_mm}");
}

// --- Scenario 09 & 10: Break Link + Undo/Redo ---

#[given("destination Sketch3 reports Fully Constrained")]
fn dest_sketch3_fully_constrained(world: &mut ApplicationWorld) {
    world.expect_status("Fully Constrained");
}

#[when("the user right-click the projected line and choose Break Link")]
#[given("the user chooses Break Link on the projected line in this session")]
fn right_click_projected_line_break_link(world: &mut ApplicationWorld) {
    let mid = h::projected_line_midpoint(world, "Sketch3");
    let plane = h::sketch_plane(world, "Sketch3");
    let px = h::sketch_point_pixel(world, plane, mid);
    world.right_click(px);
    world.pump(Vec::new());
    let btn = diagnostics::pointer_pixels(world.run("Break Link").center());
    world.click(btn);
    world.pump(Vec::new());
}

#[then("the line remains at its recorded location and becomes purple")]
fn line_remains_at_location_and_becomes_purple(world: &mut ApplicationWorld) {
    let expected = h::PROJECT_MEM
        .with(|m| m.borrow().projected_line_pos)
        .expect("recorded line pos");
    let g = h::sketch_geometry(world, "Sketch3");
    let line = g.lines().first().expect("line");
    let a = g.point(line.endpoints[0]).expect("p0").position;
    let b = g.point(line.endpoints[1]).expect("p1").position;
    assert!((a[0] - expected[0][0]).abs() < 1e-4 && (a[1] - expected[0][1]).abs() < 1e-4);
    assert!((b[0] - expected[1][0]).abs() < 1e-4 && (b[1] - expected[1][1]).abs() < 1e-4);
    let states = h::entity_states(world, "Sketch3");
    assert_eq!(
        states.get(&line.id),
        Some(&SketchEntityConstraintState::UnderConstrained)
    );
}

#[then("the arc remains yellow")]
fn arc_remains_yellow(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world, "Sketch3");
    let arc = g.arcs().first().expect("arc");
    let states = h::entity_states(world, "Sketch3");
    assert_eq!(
        states.get(&arc.id),
        Some(&SketchEntityConstraintState::Projected)
    );
}

#[then("the status reports 4 dimensions needed")]
fn status_reports_4_dimensions_needed(world: &mut ApplicationWorld) {
    world.expect_status("4 dimensions needed");
}

#[given("the line is purple")]
fn given_line_is_purple(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world, "Sketch3");
    let line = g.lines().first().expect("line");
    let states = h::entity_states(world, "Sketch3");
    assert_eq!(
        states.get(&line.id),
        Some(&SketchEntityConstraintState::UnderConstrained)
    );
}

#[then("the line becomes yellow and the sketch reports Fully Constrained")]
fn line_becomes_yellow_and_fully_constrained(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let g = h::sketch_geometry(world, "Sketch3");
    let line = g.lines().first().expect("line");
    let states = h::entity_states(world, "Sketch3");
    assert_eq!(
        states.get(&line.id),
        Some(&SketchEntityConstraintState::Projected)
    );
    world.expect_status("Fully Constrained");
}

#[then("the purple line and 4 dimensions needed state return")]
fn purple_line_and_4_dims_return(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    given_line_is_purple(world);
    world.expect_status("4 dimensions needed");
}

#[then("the linked state is restored for the retained fixture")]
fn linked_state_restored(world: &mut ApplicationWorld) {
    line_becomes_yellow_and_fully_constrained(world);
}

// --- Scenario 11: Cancel Replace Reference ---

#[given("the linked line context menu offers Replace Reference")]
fn linked_line_context_menu_offers_replace_reference(world: &mut ApplicationWorld) {
    let mid = h::projected_line_midpoint(world, "Sketch3");
    let plane = h::sketch_plane(world, "Sketch3");
    let px = h::sketch_point_pixel(world, plane, mid);
    world.right_click(px);
    world.pump(Vec::new());
    world.expect_text("Replace Reference");
}

#[when("the user choose Replace Reference")]
fn choose_replace_reference(world: &mut ApplicationWorld) {
    if !world.text().contains("ReplaceReference") {
        // Scenario 14 invokes Replace Reference on the projected Z Axis.
        let axis_id = h::PROJECT_MEM
            .with(|m| m.borrow().projected_axis_id)
            .expect("projected axis id");
        let g = h::sketch_geometry(world, "Sketch3");
        let line = g.line(axis_id).expect("projected axis line");
        let a = g.point(line.endpoints[0]).expect("a").position;
        let b = g.point(line.endpoints[1]).expect("b").position;
        let pick = [a[0] + (b[0] - a[0]) * 0.75, a[1] + (b[1] - a[1]) * 0.75];
        let plane = h::sketch_plane(world, "Sketch3");
        let px = h::sketch_point_pixel(world, plane, pick);
        world.right_click(px);
        world.pump(Vec::new());
    }
    let btn = diagnostics::pointer_pixels(world.run("Replace Reference").center());
    world.click(btn);
    world.pump(Vec::new());
}

#[then("the prompt asks for an edge or curve to replace the reference with")]
fn prompt_asks_for_replacement_curve(world: &mut ApplicationWorld) {
    world.expect_status("Select an edge or curve to replace the reference with");
}

#[when("the user press Escape before choosing another curve")]
fn escape_before_choosing_curve(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the projected line remains yellow and Sketch3 remains Fully Constrained")]
fn projected_line_remains_yellow_fully_constrained(world: &mut ApplicationWorld) {
    line_becomes_yellow_and_fully_constrained(world);
}

// --- Scenario 12: Retain projections across saved reopening ---

#[given("the projected references are present in Sketch3")]
fn projected_references_present_sketch3(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world, "Sketch3");
    assert_eq!(g.arcs().len(), 1);
    assert_eq!(g.lines().len(), 1);
}

#[when("the user finishes Sketch3 and saves the working native document")]
fn finish_sketch3_and_save(world: &mut ApplicationWorld) {
    h::finish_active_sketch(world);
    h::save_writable_document(world);
}

#[when("the user closes and reopens that document")]
fn close_and_reopen_document(world: &mut ApplicationWorld) {
    h::close_and_reopen_writable_document(world);
}

#[then("the yellow projected arc and line remain visible with the source hidden")]
fn yellow_projected_arc_and_line_persist(world: &mut ApplicationWorld) {
    assert!(!h::sketch_visible(world, "Sketch2"));
    let g = h::sketch_geometry(world, "Sketch3");
    assert_eq!(g.arcs().len(), 1);
    assert_eq!(g.lines().len(), 1);
    let states = h::entity_states(world, "Sketch3");
    assert_eq!(
        states.get(&g.arcs()[0].id),
        Some(&SketchEntityConstraintState::Projected)
    );
    assert_eq!(
        states.get(&g.lines()[0].id),
        Some(&SketchEntityConstraintState::Projected)
    );
}

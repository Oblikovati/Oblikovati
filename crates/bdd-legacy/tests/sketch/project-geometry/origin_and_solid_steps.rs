// SPDX-License-Identifier: GPL-2.0-only
//! BDD step bindings for `features/sketch/project-geometry` Scenarios 13–17.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use crate::HeadWindow;
use cucumber::{given, then, when};
use oblikovati_model::{origin_visibility::OriginItem, sketch::SketchEntityConstraintState};
use oblikovati_viewport::ViewportPhysicalKey;

// --- Scenario 13: Origin work features from browser ---

#[given("the user finishes Sketch3, saves the working native document, closes it and reopens it")]
fn finish_save_close_reopen_sketch3(world: &mut ApplicationWorld) {
    h::finish_active_sketch(world);
    h::save_writable_document(world);
    h::close_and_reopen_writable_document(world);
}

#[given("Sketch3 is being edited")]
fn sketch3_is_being_edited(world: &mut ApplicationWorld) {
    h::edit_sketch_by_name(world, "Sketch3");
}

#[when("the user expand Origin using the Right arrow key")]
fn expand_origin_with_right_arrow(world: &mut ApplicationWorld) {
    let origin = diagnostics::pointer_pixels(world.run("Origin").center());
    world.click(origin);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::RightArrow, false);
    world.pump(Vec::new());
    world.expect_text("Z Axis");
    world.expect_text("Center Point");
}

#[when("the user invoke Project Geometry and select Z Axis")]
fn invoke_project_select_z_axis(world: &mut ApplicationWorld) {
    h::start_project_geometry(world);
    let before: Vec<_> = h::sketch_geometry(world, "Sketch3")
        .lines()
        .iter()
        .map(|l| l.id)
        .collect();
    let z_axis = diagnostics::pointer_pixels(world.run("Z Axis").center());
    world.click(z_axis);
    world.pump(Vec::new());
    let g = h::sketch_geometry(world, "Sketch3");
    if let Some(new_line) = g.lines().iter().find(|l| !before.contains(&l.id)) {
        let a = g.point(new_line.endpoints[0]).expect("a").position;
        let b = g.point(new_line.endpoints[1]).expect("b").position;
        h::PROJECT_MEM.with(|m| {
            let mut mem = m.borrow_mut();
            mem.projected_axis_id = Some(new_line.id);
            mem.projected_axis_pos = Some([a, b]);
        });
    }
}

#[when("the user select Center Point")]
fn select_center_point_in_browser(world: &mut ApplicationWorld) {
    let cp = diagnostics::pointer_pixels(world.run("Center Point").center());
    world.click(cp);
    world.pump(Vec::new());
}

#[then("a yellow horizontal axis reference remains through the origin")]
fn yellow_axis_reference_through_origin(world: &mut ApplicationWorld) {
    let axis_id = h::PROJECT_MEM
        .with(|m| m.borrow().projected_axis_id)
        .expect("projected Z Axis line");
    let g = h::sketch_geometry(world, "Sketch3");
    assert!(g.line(axis_id).is_ok());
    let states = h::entity_states(world, "Sketch3");
    assert_eq!(
        states.get(&axis_id),
        Some(&SketchEntityConstraintState::Projected)
    );
}

#[then("the sketch remains Fully Constrained")]
fn sketch_remains_fully_constrained(world: &mut ApplicationWorld) {
    world.expect_status("Fully Constrained");
}

#[when("the user exit selection and dismiss the canvas menu")]
fn exit_selection_and_dismiss_menu(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the axis reference remains visible and the status is Ready")]
fn axis_reference_visible_and_ready(world: &mut ApplicationWorld) {
    yellow_axis_reference_through_origin(world);
    world.expect_ready();
}

// --- Scenario 14: Attempt replacement with source sketch curves ---

#[given("the user edits Sketch2, creates a separate horizontal source line, and finishes Sketch2")]
fn create_horizontal_source_line_in_sketch2(world: &mut ApplicationWorld) {
    h::edit_sketch_by_name(world, "Sketch2");
    let doc = h::active_doc(world);
    let sketch2 = h::sketch_id_by_name(world, "Sketch2");
    let line_id = world
        .app()
        .owner
        .document_commands(doc)
        .run("Add horizontal line", |snapshot, ids| {
            let mut g = snapshot
                .sketches
                .get(sketch2)
                .map_err(|e| e.to_string())?
                .geometry()
                .clone();
            let p0 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let p1 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let lid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            g.add_defining_point(p0, [-2.0, -1.5])
                .map_err(|e| e.to_string())?;
            g.add_defining_point(p1, [2.0, -1.5])
                .map_err(|e| e.to_string())?;
            g.add_line(lid, [p0, p1]).map_err(|e| e.to_string())?;
            snapshot
                .sketches
                .replace_geometry(sketch2, g)
                .map_err(|e| e.to_string())?;
            Ok::<_, String>(lid)
        })
        .expect("add horizontal source line in Sketch2");
    h::PROJECT_MEM.with(|m| m.borrow_mut().extra_source_line_id = Some(line_id));
    world.pump(Vec::new());
    h::finish_active_sketch(world);
}

#[given(
    "the user edits Sketch3, projects the Sketch2 arc and dimensioned line and projects Origin Z Axis"
)]
fn edit_sketch3_project_arc_line_and_z_axis(world: &mut ApplicationWorld) {
    h::edit_sketch_by_name(world, "Sketch3");
    h::project_arc_and_line_into_sketch3(world);
    invoke_project_select_z_axis(world);
    world.escape();
    world.pump(Vec::new());
}

#[given("the source Sketch2 remains visible and Project Geometry is exited")]
fn source_sketch2_visible_and_exited(world: &mut ApplicationWorld) {
    assert!(h::sketch_visible(world, "Sketch2"));
    assert!(world.state().sketch_project_geometry.is_none());
}

#[when("the user click the separate horizontal source line twice")]
fn click_horizontal_source_line_twice(world: &mut ApplicationWorld) {
    h::click_sketch_curve_in(world, "Sketch2", [0.0, -1.5]);
    h::click_sketch_curve_in(world, "Sketch2", [0.0, -1.5]);
}

#[when("the user click the dimensioned oblique line and browser Y Axis")]
fn click_oblique_line_and_browser_y_axis(world: &mut ApplicationWorld) {
    h::click_sketch_curve_in(world, "Sketch2", [0.3, 0.4]);
    let y_axis = diagnostics::pointer_pixels(world.run("Y Axis").center());
    world.click(y_axis);
    world.pump(Vec::new());
}

#[then("no visible replacement occurs in that selection sequence")]
fn no_visible_replacement_occurs(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_project_geometry,
        Some(oblikovati_gui::GuiSketchProjectGeometryMode::ReplaceReference),
        "Replace Reference should remain active after invalid selections"
    );
    world.expect_status("Fully Constrained");
}

#[when("the user press Escape and hide Sketch2")]
fn press_escape_and_hide_sketch2(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    h::set_sketch_visibility(world, "Sketch2", false);
}

#[then("the original horizontal yellow reference remains")]
fn original_horizontal_yellow_reference_remains(world: &mut ApplicationWorld) {
    yellow_axis_reference_through_origin(world);
    world.expect_status("Fully Constrained");
}

// --- Scenario 15: Replace Reference with visible alternate work axis ---

#[given("the user projects Origin Z Axis into Sketch3 and exits Project Geometry")]
fn given_project_z_axis_and_exit(world: &mut ApplicationWorld) {
    invoke_project_select_z_axis(world);
    world.escape();
    world.pump(Vec::new());
}

#[given("Origin Y Axis is visible in the canvas")]
fn origin_y_axis_visible_in_canvas(world: &mut ApplicationWorld) {
    h::set_origin_item_visibility(world, OriginItem::YAxis, true);
}

#[when("the user choose Replace Reference on the projected horizontal axis")]
fn replace_reference_on_projected_axis(world: &mut ApplicationWorld) {
    let axis_id = h::PROJECT_MEM
        .with(|m| m.borrow().projected_axis_id)
        .expect("projected axis");
    let g = h::sketch_geometry(world, "Sketch3");
    let line = g.line(axis_id).expect("axis line");
    let a = g.point(line.endpoints[0]).expect("a").position;
    let b = g.point(line.endpoints[1]).expect("b").position;
    let pick = [a[0] + (b[0] - a[0]) * 0.75, a[1] + (b[1] - a[1]) * 0.75];
    let plane = h::sketch_plane(world, "Sketch3");
    let px = h::sketch_point_pixel(world, plane, pick);
    world.right_click(px);
    world.pump(Vec::new());
    let btn = diagnostics::pointer_pixels(world.run("Replace Reference").center());
    world.click(btn);
    world.pump(Vec::new());
}

#[when("the user click the visible vertical Y Axis")]
fn click_visible_vertical_y_axis(world: &mut ApplicationWorld) {
    let px = h::model_point_pixel(world, [0.0, 2.5, 0.0]);
    world.sketch_click(px);
    world.pump(Vec::new());
}

#[then("the command returns Ready with 4 dimensions needed")]
fn command_returns_ready_with_4_dims(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_project_geometry.is_none());
    world.expect_ready();
    world.expect_status("4 dimensions needed");
}

#[then("the horizontal yellow geometry remains in its recorded position")]
fn horizontal_yellow_remains_recorded_pos(world: &mut ApplicationWorld) {
    let (axis_id, expected) = h::PROJECT_MEM.with(|m| {
        let mem = m.borrow();
        (
            mem.projected_axis_id.expect("axis id"),
            mem.projected_axis_pos.expect("axis pos"),
        )
    });
    let g = h::sketch_geometry(world, "Sketch3");
    let line = g.line(axis_id).expect("axis line");
    let a = g.point(line.endpoints[0]).expect("a").position;
    let b = g.point(line.endpoints[1]).expect("b").position;
    assert!((a[0] - expected[0][0]).abs() < 1e-4 && (a[1] - expected[0][1]).abs() < 1e-4);
    assert!((b[0] - expected[1][0]).abs() < 1e-4 && (b[1] - expected[1][1]).abs() < 1e-4);
    let states = h::entity_states(world, "Sketch3");
    assert_eq!(
        states.get(&axis_id),
        Some(&SketchEntityConstraintState::Projected)
    );
}

#[then("Fully Constrained returns")]
#[then("the constrained fixture is restored")]
fn fully_constrained_returns(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.expect_status("Fully Constrained");
}

#[when("the user redo it")]
fn user_redo_it(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}

#[then("4 dimensions needed returns")]
fn four_dims_needed_returns(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.expect_status("4 dimensions needed");
}

// --- Scenario 16 & 17: Solid edge and separate vertex ---

#[given("a writable copy of `fixtures/cad/project-cut-edges/rectangular-section-10mm.opd` is open")]
fn open_rect_section_10mm(world: &mut ApplicationWorld) {
    h::open_writable_fixture(
        world,
        "fixtures/cad/project-cut-edges/rectangular-section-10mm.opd",
    );
}

#[given(
    "a writable copy of `fixtures/cad/project-cut-edges/rectangular-section-10mm.opd` is open with its XY Sketch1 being edited"
)]
fn open_rect_section_10mm_sketch1(world: &mut ApplicationWorld) {
    open_rect_section_10mm(world);
    h::edit_sketch_by_name(world, "Sketch1");
}

#[given("its native part contains a rectangular profile extruded 10 mm with zero taper")]
fn verify_extruded_rectangular_part(world: &mut ApplicationWorld) {
    let bodies = world
        .state()
        .browser
        .as_ref()
        .map(|b| b.bodies.len())
        .unwrap_or(0);
    assert!(
        bodies >= 1,
        "expected Solid1 in rectangular-section-10mm.opd"
    );
}

#[given("the empty destination Sketch1 on XY Plane is being edited")]
fn empty_sketch1_xy_edited(world: &mut ApplicationWorld) {
    h::edit_sketch_by_name(world, "Sketch1");
    let g = h::sketch_geometry(world, "Sketch1");
    assert!(g.lines().is_empty());
}

#[when("the user invoke Project Geometry and select the left model edge")]
fn invoke_project_select_left_model_edge(world: &mut ApplicationWorld) {
    h::start_project_geometry(world);
    let bounds = world
        .app()
        .window
        .presentation_bounds()
        .expect("solid presentation bounds");
    let left_x = bounds[0][0];
    let mid_y = (bounds[0][1] + bounds[1][1]) * 0.5;
    let top_z = bounds[1][2];
    let px = h::model_point_pixel(world, [left_x, mid_y, top_z]);
    world.sketch_click(px);
    world.pump(Vec::new());
    let g = h::sketch_geometry(world, "Sketch1");
    assert_eq!(
        g.lines().len(),
        1,
        "expected projected left model edge line"
    );
    h::PROJECT_MEM.with(|m| m.borrow_mut().solid_edge_id = Some(g.lines()[0].id));
}

#[when("the user select the lower-right model vertex")]
fn select_lower_right_model_vertex(world: &mut ApplicationWorld) {
    let bounds = world
        .app()
        .window
        .presentation_bounds()
        .expect("solid presentation bounds");
    let right_x = bounds[1][0];
    let bottom_y = bounds[0][1];
    let top_z = bounds[1][2];
    let px = h::model_point_pixel(world, [right_x, bottom_y, top_z]);
    world.sketch_click(px);
    world.pump(Vec::new());
    let g = h::sketch_geometry(world, "Sketch1");
    let last_pt = g.points().last().expect("projected vertex point").id;
    h::PROJECT_MEM.with(|m| m.borrow_mut().solid_vertex_id = Some(last_pt));
}

#[when("the user finish selection with marking-menu OK")]
fn finish_selection_marking_menu_ok(world: &mut ApplicationWorld) {
    world.right_click([900, 500]);
    world.pump(Vec::new());
    let ok = diagnostics::pointer_pixels(world.run("OK").center());
    world.click(ok);
    world.pump(Vec::new());
    assert!(world.state().sketch_project_geometry.is_none());
}

#[when("the user hide Solid1")]
fn hide_solid1(world: &mut ApplicationWorld) {
    h::set_solid1_visibility(world, false);
}

#[then("a yellow vertical line and the separate selected vertex remain")]
fn yellow_vertical_line_and_vertex_remain(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world, "Sketch1");
    assert_eq!(g.lines().len(), 1, "expected 1 projected vertical line");
    let line = g.lines()[0];
    let a = g.point(line.endpoints[0]).expect("a").position;
    let b = g.point(line.endpoints[1]).expect("b").position;
    assert!(
        (a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() > 1e-3,
        "expected vertical projected line, got {a:?}..{b:?}"
    );
    let states = h::entity_states(world, "Sketch1");
    assert_eq!(
        states.get(&line.id),
        Some(&SketchEntityConstraintState::Projected)
    );
    let v_id = h::PROJECT_MEM
        .with(|m| m.borrow().solid_vertex_id)
        .expect("projected vertex id");
    assert_eq!(
        states.get(&v_id),
        Some(&SketchEntityConstraintState::Projected)
    );
}

#[given(
    "the user projects a solid edge and separate vertex, exits Project Geometry and hides Solid1"
)]
fn given_project_solid_edge_and_vertex_hide_solid1(world: &mut ApplicationWorld) {
    invoke_project_select_left_model_edge(world);
    select_lower_right_model_vertex(world);
    finish_selection_marking_menu_ok(world);
    hide_solid1(world);
}

#[given("Solid1 is hidden and its projected references remain visible")]
fn solid1_hidden_and_projected_visible(world: &mut ApplicationWorld) {
    yellow_vertical_line_and_vertex_remain(world);
}

#[when("the user finishes Sketch1 and saves the working native document")]
fn finish_sketch1_and_save(world: &mut ApplicationWorld) {
    h::finish_active_sketch(world);
    h::save_writable_document(world);
}

#[then("the saved document retains the isolated reference display")]
fn saved_document_retains_isolated_reference_display(world: &mut ApplicationWorld) {
    h::close_and_reopen_writable_document(world);
    let g = h::sketch_geometry(world, "Sketch1");
    assert_eq!(g.lines().len(), 1);
    assert!(g.points().len() >= 3);
    let states = h::entity_states(world, "Sketch1");
    assert_eq!(
        states.get(&g.lines()[0].id),
        Some(&SketchEntityConstraintState::Projected)
    );
}

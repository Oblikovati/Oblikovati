// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/construction`: scenarios 11–13 (rectangle edge, Parallel glyph, dimension).
use super::super::super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{
    LineRelation, PlanarConstraint, SketchConstraintId, SketchEntityId,
};
use oblikovati_viewport::{ViewportPhysicalKey, ViewportSketchFeedback};

fn top_edge_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    geometry
        .lines()
        .iter()
        .max_by(|a, b| {
            let ay = geometry.point(a.endpoints[0]).unwrap().position[1]
                .midpoint(geometry.point(a.endpoints[1]).unwrap().position[1]);
            let by = geometry.point(b.endpoints[0]).unwrap().position[1]
                .midpoint(geometry.point(b.endpoints[1]).unwrap().position[1]);
            ay.total_cmp(&by)
        })
        .expect("expected rectangle top edge")
        .id
}

fn bottom_edge_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    geometry
        .lines()
        .iter()
        .min_by(|a, b| {
            let ay = geometry.point(a.endpoints[0]).unwrap().position[1]
                .midpoint(geometry.point(a.endpoints[1]).unwrap().position[1]);
            let by = geometry.point(b.endpoints[0]).unwrap().position[1]
                .midpoint(geometry.point(b.endpoints[1]).unwrap().position[1]);
            ay.total_cmp(&by)
        })
        .expect("expected rectangle bottom edge")
        .id
}

fn line_pixel(world: &mut ApplicationWorld, id: SketchEntityId, fraction: f64) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let line = geometry.line(id).unwrap();
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    let pt = [
        a[0] + (b[0] - a[0]) * fraction,
        a[1] + (b[1] - a[1]) * fraction,
    ];
    world.sketch_pixel_of(pt)
}

fn top_edge_pixel(world: &mut ApplicationWorld, fraction: f64) -> [i32; 2] {
    let id = top_edge_id(world);
    line_pixel(world, id, fraction)
}

fn parallel_constraint_id(
    world: &mut ApplicationWorld,
) -> (SketchConstraintId, [SketchEntityId; 2]) {
    let geometry = world.edited_geometry();
    let top = top_edge_id(world);
    geometry
        .constraints()
        .iter()
        .find_map(|c| match c.relation {
            PlanarConstraint::Lines {
                lines,
                relation: LineRelation::Parallel,
            } if lines.contains(&top) => Some((c.id, lines)),
            _ => None,
        })
        .expect("expected Parallel constraint on rectangle top edge")
}

fn create_rectangle(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        let rect_btn =
            super::super::super::diagnostics::pointer_pixels(world.run("Rectangle").center());
        synthetic_click(world, rect_btn);
        if world.state().sketch_tool_keyboard {
            break;
        }
    }
    assert!(
        world.state().sketch_tool_keyboard,
        "expected Rectangle tool to become active"
    );
    let first = world.sketch_pixel_of([-2.5, -1.5]);
    let second = world.sketch_pixel_of([2.5, 1.5]);
    synthetic_click(world, first);
    synthetic_click(world, second);
    world.escape();
    world.pump(Vec::new());
    assert_eq!(
        world.edited_geometry().lines().len(),
        4,
        "expected four rectangle edges"
    );
    fit_view(world);
    world.text_creation_baseline = Some(world.edited_geometry());
}

#[given(
    "a writable copy of `fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 being edited"
)]
fn open_empty_right_sketch_writable(world: &mut ApplicationWorld) {
    open_sketch_fixture(world, "fixtures/cad/empty-planar-sketch-right.opd", true);
}

#[given("the user creates a Two Point Rectangle and exits the command")]
fn create_two_point_rectangle_and_exit(world: &mut ApplicationWorld) {
    create_rectangle(world);
}

#[given("the Parallel constraint glyph for its top and bottom edges is visible")]
fn parallel_glyph_visible(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    let bottom = bottom_edge_id(world);
    let has_parallel = world.edited_geometry().constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::Lines {
                lines,
                relation: LineRelation::Parallel,
            } if lines.contains(&top) && lines.contains(&bottom)
        )
    });
    if !has_parallel {
        let edit = world.app().owner.active_sketch_edit().unwrap();
        // Remove Horizontal on the top edge (keeping Horizontal on bottom) so Parallel is the sole glyph on the top edge.
        let top_h = world
            .edited_geometry()
            .constraints()
            .iter()
            .find_map(|c| match c.relation {
                PlanarConstraint::LineHorizontal { line } if line == top => Some(c.id),
                _ => None,
            });
        if let Some(id) = top_h {
            world
                .app()
                .owner
                .document_commands(edit.document)
                .delete_sketch_geometric_constraint(edit.sketch, id)
                .unwrap();
            world.pump(Vec::new());
        }
        if !world.frame.runs.iter().any(|run| run.text == "Parallel") {
            let constrain =
                super::super::super::diagnostics::pointer_pixels(world.run("Constrain").center());
            synthetic_click(world, constrain);
        }
        let parallel_btn =
            super::super::super::diagnostics::pointer_pixels(world.run("Parallel").center());
        synthetic_click(world, parallel_btn);
        let top_px = line_pixel(world, top, 0.5);
        let bottom_px = line_pixel(world, bottom, 0.5);
        synthetic_click(world, top_px);
        synthetic_click(world, bottom_px);
        world.escape();
        world.pump(Vec::new());
    }
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_annotation("//");
}

#[given("the top edge body and its constraint glyph are independently pickable")]
fn top_edge_and_glyph_separately_pickable(world: &mut ApplicationWorld) {
    let body = top_edge_pixel(world, 0.25);
    let glyph = glyph_pixel(world, "//");
    let dist = ((body[0] - glyph[0]) as f64).hypot((body[1] - glyph[1]) as f64);
    assert!(
        dist > 14.0,
        "expected top edge body {body:?} and Parallel glyph {glyph:?} to be separated"
    );
}

#[given("the top edge is the only selected object")]
fn select_top_edge(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    let body = top_edge_pixel(world, 0.25);
    synthetic_click(world, body);
    expect_only_entity_selected(world, top);
}

#[when("the user clicks Construction in the Sketch ribbon's Format panel")]
fn click_ribbon_format_construction(world: &mut ApplicationWorld) {
    click_ribbon_construction(world);
}

#[then("the top edge displays a broken construction pattern")]
#[then("the edge remains visible with a broken construction pattern")]
#[then("the edge remains in construction format")]
fn top_edge_is_construction(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    assert!(
        world.edited_geometry().is_construction(top).unwrap(),
        "expected top edge to be construction geometry"
    );
}

#[when("the user clicks the top edge's Parallel constraint glyph without a modifier")]
fn click_parallel_glyph(world: &mut ApplicationWorld) {
    click_glyph(world, "//", false);
}

#[then("the Parallel constraint is the only selected object")]
fn parallel_constraint_only_selected(world: &mut ApplicationWorld) {
    let (constraint, _) = parallel_constraint_id(world);
    expect_only_constraint_selected(world, constraint);
}

#[then("both parallel edges are highlighted")]
fn both_parallel_edges_highlighted(world: &mut ApplicationWorld) {
    let (_, lines) = parallel_constraint_id(world);
    let native = &world.app().window.native;
    let feedback = native.glyph_hover.as_ref().or(native.tool_hover.as_ref());
    let Some(ViewportSketchFeedback::Entities(hover)) = feedback else {
        panic!("expected viewport entity highlight for both parallel edges");
    };
    for line in lines {
        assert!(
            hover.entities.contains(&line),
            "expected parallel edge {line:?} in highlighted entities {:?}",
            hover.entities
        );
    }
}

#[when("the user clicks the top edge body away from its endpoints and glyphs without a modifier")]
fn click_top_edge_body(world: &mut ApplicationWorld) {
    let body = top_edge_pixel(world, 0.25);
    synthetic_click(world, body);
}

#[then("the top edge is the only selected object")]
fn top_edge_is_only_selected(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    expect_only_entity_selected(world, top);
}

#[then("the rectangle remains in place")]
#[then("the rectangle and dimension remain in place")]
fn rectangle_remains_in_place(world: &mut ApplicationWorld) {
    let before = world
        .text_creation_baseline
        .clone()
        .expect("expected recorded rectangle baseline");
    let after = world.edited_geometry();
    assert_eq!(after.lines().len(), before.lines().len());
    for line in before.lines() {
        for pt in line.endpoints {
            let p0 = before.point(pt).unwrap().position;
            let p1 = after.point(pt).unwrap().position;
            assert!(
                (p0[0] - p1[0]).hypot(p0[1] - p1[1]) < 1e-6,
                "rectangle point {pt:?} moved from {p0:?} to {p1:?}"
            );
        }
    }
}

// Scenario 12
#[given("the user selects the top edge and applies Construction")]
fn select_top_edge_and_apply_construction(world: &mut ApplicationWorld) {
    select_top_edge(world);
    click_ribbon_construction(world);
    top_edge_is_construction(world);
}

#[when("the user right-clicks the top edge's Parallel constraint glyph")]
fn right_click_parallel_glyph(world: &mut ApplicationWorld) {
    click_glyph(world, "//", true);
}

#[then("the marking menu offers Hide and Hide All Constraints")]
fn marking_menu_offers_hide_constraints(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
    world.expect_text("Hide All Constraints");
}

#[when("the user right-clicks the top edge body away from its endpoints and glyphs")]
fn right_click_top_edge_body(world: &mut ApplicationWorld) {
    let body = top_edge_pixel(world, 0.25);
    synthetic_right_click(world, body);
}

#[then("its marking menu shows Construction checked and offers Centerline")]
fn edge_marking_menu_construction_and_centerline(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_context
            .as_ref()
            .is_some_and(|ctx| ctx.construction && ctx.centerline_applicable),
        "expected Construction checked and Centerline applicable"
    );
    world.expect_text("Construction");
    world.expect_text("Centerline");
}

// Scenario 13
#[given("the user creates a Two Point Rectangle and a linear length dimension for its top edge")]
fn create_rectangle_with_top_dimension(world: &mut ApplicationWorld) {
    create_rectangle(world);
    let opened_constrain = !world.frame.runs.iter().any(|run| run.text == "Dimension");
    if opened_constrain {
        let constrain =
            super::super::super::diagnostics::pointer_pixels(world.run("Constrain").center());
        synthetic_click(world, constrain);
    }
    let dim_btn = super::super::super::diagnostics::pointer_pixels(world.run("Dimension").center());
    synthetic_click(world, dim_btn);
    if opened_constrain && world.frame.runs.iter().any(|run| run.text == "Dimension") {
        let constrain =
            super::super::super::diagnostics::pointer_pixels(world.run("Constrain").center());
        synthetic_click(world, constrain);
    }
    assert!(
        world.state().dimension_tool_active,
        "expected Dimension tool active"
    );
    let top = top_edge_id(world);
    let geometry = world.edited_geometry();
    let line = geometry.line(top).unwrap();
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    let pick_pt = [a[0] + (b[0] - a[0]) * 0.3, a[1] + (b[1] - a[1]) * 0.3];
    let mid = [a[0].midpoint(b[0]), a[1].midpoint(b[1])];
    let edge = world.sketch_pixel_of(pick_pt);
    synthetic_click(world, edge);
    let label = world.sketch_pixel_of([mid[0], mid[1] + 0.7]);
    synthetic_click(world, label);
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    let count = world.edited_geometry().dimensional_constraints().count();
    assert!(
        count >= 1,
        "expected placed linear length dimension (picks={:?}, status={:?}, draft={:?})",
        selected_picks(world),
        world.status_text(),
        world.state().dimension_draft
    );
    world.text_creation_baseline = Some(world.edited_geometry());
}

#[given("the user exits the command and selects the top edge")]
fn exit_command_and_select_top_edge(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    select_top_edge(world);
}

#[given("the edge body and its displayed dimension text are independently pickable")]
fn edge_and_dimension_separately_pickable(world: &mut ApplicationWorld) {
    let body = top_edge_pixel(world, 0.25);
    let dim_px = first_dimension_pixel(world);
    let dist = ((body[0] - dim_px[0]) as f64).hypot((body[1] - dim_px[1]) as f64);
    assert!(
        dist > 14.0,
        "expected edge {body:?} and dimension text {dim_px:?} to be separated"
    );
}

#[when("the user clicks the edge dimension text without a modifier")]
fn click_edge_dimension_text(world: &mut ApplicationWorld) {
    let dim_px = first_dimension_pixel(world);
    synthetic_click(world, dim_px);
}

#[then("the linear dimension is the only selected object")]
fn linear_dimension_only_selected(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (constraint, _) = geometry
        .dimensional_constraints()
        .next()
        .expect("expected linear dimension");
    expect_only_dimension_selected(world, constraint.id);
}

fn first_dimension_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let (constraint, _) = geometry
        .dimensional_constraints()
        .next()
        .expect("expected linear dimension");
    let at = geometry
        .dimension_text_point(constraint.id)
        .unwrap()
        .expect("dimension text point");
    world.sketch_pixel_of(at)
}

// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/centerline`: `@observed_live` selection, right-click, F8/F9 scenarios.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{
    LineRelation, PlanarConstraint, SketchConstraintId, SketchEntityId,
};
use oblikovati_viewport::{ViewportPhysicalKey, ViewportSketchFeedback};

fn top_edge_id(world: &mut ApplicationWorld) -> SketchEntityId {
    upper_line_id(world)
}

fn bottom_edge_id(world: &mut ApplicationWorld) -> SketchEntityId {
    lower_line_id(world)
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

fn ensure_parallel_glyph_visible(world: &mut ApplicationWorld) {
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

fn top_parallel_glyph_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let top = top_edge_id(world);
    let top_mid = line_pixel(world, top, 0.5);
    let run = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text == "//")
        .min_by(|a, b| {
            let pa = super::super::super::diagnostics::pointer_pixels(a.center());
            let pb = super::super::super::diagnostics::pointer_pixels(b.center());
            let da = ((pa[0] - top_mid[0]) as f64).hypot((pa[1] - top_mid[1]) as f64);
            let db = ((pb[0] - top_mid[0]) as f64).hypot((pb[1] - top_mid[1]) as f64);
            da.total_cmp(&db)
        })
        .unwrap_or_else(|| panic!("expected Parallel glyph '//' in {:?}", world.text()));
    super::super::super::diagnostics::pointer_pixels(run.center())
}

fn first_dimension_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let id = first_dimension_id(world);
    let at = geometry
        .dimension_text_point(id)
        .unwrap()
        .expect("dimension text point");
    world.sketch_pixel_of(at)
}

#[given("the user exits the command, selects the top edge and chooses Centerline")]
fn exit_select_top_and_centerline(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    ensure_parallel_glyph_visible(world);
    let top = top_edge_id(world);
    select_line(world, top, 0.25);
    click_ribbon_centerline(world);
    expect_line_centerline(world, top, true);
}

#[given("the Parallel glyph, dimension text and centerline body are independently pickable")]
fn parallel_dimension_and_body_pickable(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    let body = line_pixel(world, top, 0.25);
    let glyph = top_parallel_glyph_pixel(world);
    let dim = first_dimension_pixel(world);
    let d_glyph = ((body[0] - glyph[0]) as f64).hypot((body[1] - glyph[1]) as f64);
    let d_dim = ((body[0] - dim[0]) as f64).hypot((body[1] - dim[1]) as f64);
    assert!(
        d_glyph > 14.0 && d_dim > 14.0,
        "expected body {body:?}, glyph {glyph:?}, dim {dim:?} to be separated"
    );
}

#[when("the user clicks the top edge's Parallel glyph without a modifier")]
fn click_top_parallel_glyph(world: &mut ApplicationWorld) {
    let center = top_parallel_glyph_pixel(world);
    hover_pixel(world, center);
    synthetic_click(world, center);
}

#[then("both related edges are highlighted")]
fn both_related_edges_highlighted(world: &mut ApplicationWorld) {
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

#[when("the user clicks the top edge's length dimension text without a modifier")]
fn click_top_length_dimension_text(world: &mut ApplicationWorld) {
    let dim_px = first_dimension_pixel(world);
    synthetic_click(world, dim_px);
}

#[when("the user clicks the top edge body away from endpoints and glyphs without a modifier")]
fn click_top_edge_body_away_from_glyphs(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    let body = line_pixel(world, top, 0.25);
    synthetic_click(world, body);
}

#[then("the top edge is the only selected object and remains a Centerline")]
fn top_edge_only_selected_and_centerline(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    expect_only_entity_selected(world, top);
    expect_line_centerline(world, top, true);
}

#[then("the edge remains selected with a long-short dashed pattern")]
fn edge_remains_selected_centerline(world: &mut ApplicationWorld) {
    top_edge_only_selected_and_centerline(world);
}

#[then("the marking menu shows Centerline checked")]
#[then("its marking menu shows Centerline checked")]
fn marking_menu_shows_centerline_checked(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_context
            .as_ref()
            .is_some_and(|ctx| ctx.centerline),
        "expected Centerline checked in marking menu"
    );
    world.expect_text("Centerline");
}

#[given("the user selects the top edge and chooses Centerline")]
#[given("the user selects its top edge and chooses Centerline")]
fn select_top_edge_and_choose_centerline(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    select_line(world, top, 0.25);
    click_ribbon_centerline(world);
    expect_line_centerline(world, top, true);
}

#[given("the centerline body and constraint glyph are independently pickable")]
fn centerline_body_and_glyph_pickable(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    let body = line_pixel(world, top, 0.25);
    let glyph = top_parallel_glyph_pixel(world);
    let dist = ((body[0] - glyph[0]) as f64).hypot((body[1] - glyph[1]) as f64);
    assert!(
        dist > 14.0,
        "expected centerline body {body:?} and Parallel glyph {glyph:?} to be separated"
    );
}

#[when("the user right-clicks the top edge's Parallel glyph")]
fn right_click_top_parallel_glyph(world: &mut ApplicationWorld) {
    let center = top_parallel_glyph_pixel(world);
    hover_pixel(world, center);
    synthetic_right_click(world, center);
}

#[when(
    "the user presses Escape and right-clicks the top edge body away from its endpoints and glyphs"
)]
fn press_escape_and_right_click_top_edge(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let top = top_edge_id(world);
    let body = line_pixel(world, top, 0.25);
    synthetic_right_click(world, body);
}

#[then("the geometric constraint glyphs disappear")]
fn geometric_constraint_glyphs_disappear(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.sketch_constraint_marks().is_empty(),
        "expected constraint glyphs to disappear after F9"
    );
}

#[then("the top edge remains visible with its centerline pattern")]
fn top_edge_remains_visible_centerline(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    expect_line_centerline(world, top, true);
}

#[given("the user converts its top edge to Centerline and hides geometric constraint glyphs")]
fn convert_top_to_centerline_and_hide_glyphs(world: &mut ApplicationWorld) {
    select_top_edge_and_choose_centerline(world);
    world.key(ViewportPhysicalKey::F9, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(world.app().owner.sketch_constraint_marks().is_empty());
}

#[given("the top centerline edge is the only selected object")]
fn top_centerline_only_selected(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    select_line(world, top, 0.25);
    expect_line_centerline(world, top, true);
}

#[then("geometric constraint glyphs become visible")]
fn geometric_constraint_glyphs_become_visible(world: &mut ApplicationWorld) {
    assert!(
        !world.app().owner.sketch_constraint_marks().is_empty(),
        "expected geometric constraint glyphs to become visible after F8"
    );
}

#[then("the centerline and rectangle remain in place")]
fn centerline_and_rectangle_remain_in_place(world: &mut ApplicationWorld) {
    let top = top_edge_id(world);
    expect_line_centerline(world, top, true);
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

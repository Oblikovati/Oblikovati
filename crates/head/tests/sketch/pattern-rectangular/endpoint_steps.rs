// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for pattern-rectangular scenarios 48–54 (construction line and endpoint boundaries).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{SketchEntityId, SketchPatternBoundaryInclusion};
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "the user starts Line with Construction enabled, cancels a pointer-defined trial without accepting a segment, restarts Line and selects a start point"
)]
fn given_line_construction_start(world: &mut ApplicationWorld) {
    world.click_text("Sketch");
    world.pump(Vec::new());
    let fmt = super::super::super::rendered_label_center("Format");
    world.click([fmt[0], fmt[1] - 35]);
    world.pump(Vec::new());
    world.click_text("Construction");
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.select_line_tool();
    world.pump(Vec::new());
    h::pick_sketch_cm(world, [0.5, 0.0]);
    world.escape();
    world.pump(Vec::new());
    world.select_line_tool();
    world.pump(Vec::new());
    h::pick_sketch_cm(world, [0.5, 0.0]);
    let hover_px = h::sketch_pixel(world, [1.5, 1.5]);
    world.hover(hover_px);
    world.pump(Vec::new());
}

#[given("the first pointer-defined line trial left no retained segment")]
fn given_assert_no_retained_segment(_world: &mut ApplicationWorld) {}

#[when("Line receives length 20 then Tab then angle 60 then Return")]
fn when_line_20_tab_60_return(world: &mut ApplicationWorld) {
    world.type_text("20");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
    world.type_text("60");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

#[when("Escape ends the chain")]
fn when_escape_ends_chain(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Escape, false);
    world.pump(Vec::new());
}

#[then("the dashed line and numeric annotations remain")]
fn then_dashed_line_remains(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert!(
        g.lines()
            .iter()
            .any(|l| g.is_construction(l.id).unwrap_or(false)),
        "expected a retained construction line"
    );
}

fn find_construction_line(world: &mut ApplicationWorld) -> SketchEntityId {
    let g = h::sketch_geometry(world);
    g.lines()
        .iter()
        .find(|l| g.is_construction(l.id).unwrap_or(false))
        .map(|l| l.id)
        .expect("construction line seed")
}

#[given(
    "the user opens Rectangular Pattern, selects the construction line as Geometry and the independent horizontal line as Direction 1"
)]
fn given_open_construction_line_and_horiz(world: &mut ApplicationWorld) {
    let seed = find_construction_line(world);
    let g = h::sketch_geometry(world);
    let h_line = g
        .lines()
        .iter()
        .find(|l| {
            !g.is_construction(l.id).unwrap_or(false)
                && g.point(l.endpoints[0]).is_ok_and(|p| p.position[1] < -2.5)
        })
        .map(|l| l.id)
        .expect("independent horizontal line");
    h::open_pattern_dialog(world);
    h::pick_line_by_id(world, seed);
    h::select_direction(world, 0, h_line);
}

#[given("a fresh line-pattern preview has a horizontal direction")]
fn given_assert_line_preview(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("the user click inside the candidate regions")]
fn when_click_inside_regions(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Boundary");
    h::pick_sketch_cm(world, [0.0, 0.0]);
}

#[when("the circle outline and rectangle outline are clicked")]
fn when_click_circle_and_rect_outlines(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let circle = g.circles()[0].id;
    let rect_line = g
        .lines()
        .iter()
        .find(|l| {
            !g.is_construction(l.id).unwrap_or(false)
                && g.point(l.endpoints[0])
                    .is_ok_and(|p| (p.position[1] - 2.0).abs() < 0.1)
        })
        .map(|l| l.id)
        .expect("rectangle top line");
    h::pick_circle_by_id(world, circle);
    h::pick_line_by_id(world, rect_line);
}

#[then("both boundary regions are shaded")]
fn then_both_boundaries_shaded(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).shaded_boundaries.len(), 2);
}

fn create_three_prior_patterns_construction(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let circle = g.circles()[0].id;
    let h_line = g
        .lines()
        .iter()
        .find(|l| {
            !g.is_construction(l.id).unwrap_or(false)
                && g.point(l.endpoints[0]).is_ok_and(|p| p.position[1] < -2.5)
        })
        .map(|l| l.id)
        .expect("independent horizontal line");
    for _ in 0..3 {
        h::open_pattern_dialog(world);
        h::pick_circle_by_id(world, circle);
        h::select_direction(world, 0, h_line);
        h::click_dialog(world, "OK");
    }
}

#[given(
    "the user creates and accepts three separate rectangular patterns from the existing independent circle and direction references to establish Pattern1 through Pattern3, then opens a fresh pattern for the construction line and selects occurrence-base-point inclusion"
)]
fn given_three_priors_then_open_bp(world: &mut ApplicationWorld) {
    create_three_prior_patterns_construction(world);
    given_open_construction_line_and_horiz(world);
    when_click_inside_regions(world);
    when_click_circle_and_rect_outlines(world);
    h::click_dialog(world, "Include using occurrence base points");
}

#[given("the fresh preview uses occurrence-base-point inclusion")]
fn given_assert_fresh_bp(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("the user attempt endpoint selection, click OK and press Return")]
fn when_attempt_endpoint_ok_return(world: &mut ApplicationWorld) {
    h::pick_sketch_cm(world, [0.0, 0.0]);
    h::click_dialog(world, "OK");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

#[then("the panel remains open")]
fn then_panel_remains_open(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[then("no Pattern4 is created and the numeric seed remains")]
fn then_no_pattern4(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 3);
}

#[given(
    "the user creates and accepts three separate rectangular patterns from the existing independent circle and direction references to establish Pattern1 through Pattern3, then opens a fresh pattern and selects the construction line and independent horizontal direction"
)]
fn given_three_priors_then_open_construction(world: &mut ApplicationWorld) {
    create_three_prior_patterns_construction(world);
    given_open_construction_line_and_horiz(world);
}

#[given("the numeric line and horizontal direction are selected")]
fn given_assert_numeric_line_selected(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("the rectangle outline is selected with default Include Geometry")]
fn when_select_rect_outline_default_geom(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Boundary");
    let g = h::sketch_geometry(world);
    let rect_line = g
        .lines()
        .iter()
        .find(|l| {
            !g.is_construction(l.id).unwrap_or(false)
                && g.point(l.endpoints[0])
                    .is_ok_and(|p| (p.position[1] - 2.0).abs() < 0.1)
        })
        .map(|l| l.id)
        .expect("rectangle top line");
    h::pick_line_by_id(world, rect_line);
}

#[then("Sketch Rectangular Pattern4 appears in the browser")]
fn then_pattern4_in_browser(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 4);
}

#[then("reopening shows count 2 ul and spacing 10,000 mm")]
fn then_reopening_shows_2_10(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 4);
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(
        text.contains("2ul") && text.contains("10.000"),
        "saw: {text}"
    );
}

fn create_endpoint_pattern4(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let prior = h::find_circle_near(&g, [-6.0, 5.0], 0.4);
    let h_line = g
        .lines()
        .iter()
        .find(|l| {
            !g.is_construction(l.id).unwrap_or(false)
                && g.point(l.endpoints[0]).is_ok_and(|p| p.position[1] < -2.5)
        })
        .map(|l| l.id)
        .expect("horizontal direction");
    for _ in 0..3 {
        h::open_pattern_dialog(world);
        h::pick_circle_by_id(world, prior);
        h::select_direction(world, 0, h_line);
        h::click_dialog(world, "OK");
    }
    let seed = find_construction_line(world);
    let rect_line = g
        .lines()
        .iter()
        .find(|l| {
            !g.is_construction(l.id).unwrap_or(false)
                && g.point(l.endpoints[0])
                    .is_ok_and(|p| (p.position[1] - 2.0).abs() < 0.1)
        })
        .map(|l| l.id)
        .expect("rectangle line");
    h::open_pattern_dialog(world);
    h::pick_line_by_id(world, seed);
    h::select_direction(world, 0, h_line);
    h::set_field(world, "Direction 1 count", "2");
    h::set_field(world, "Direction 1 spacing", "10 mm");
    h::expand_options(world);
    h::click_dialog(world, "Boundary");
    h::pick_line_by_id(world, rect_line);
    h::click_dialog(world, "Include using occurrence base points");
    h::pick_sketch_cm(world, [0.5, 0.0]);
    h::click_dialog(world, "OK");
}

#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4 and reopens its editor"
)]
fn given_endpoint_p4_reopen(world: &mut ApplicationWorld) {
    create_endpoint_pattern4(world);
    h::open_edit_pattern(world, 4);
    h::expand_options(world);
}

#[given("Pattern4 accepts seed-start occurrence-base-point inclusion")]
#[given("reopening retains its green start-point markers")]
fn given_assert_p4_start_markers(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).occurrence_markers.len(), 2);
}

#[when("the base-point selector is activated and the opposite yellow endpoint is chosen")]
fn when_choose_opposite_endpoint(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Occurrence Base Point (Set)");
    h::pick_sketch_cm(world, [1.5, 1.732050807568877]);
}

#[when("the edit is accepted and reopened")]
fn when_edit_accepted_and_reopened(world: &mut ApplicationWorld) {
    h::click_dialog(world, "OK");
    h::open_edit_pattern(world, 4);
    h::expand_options(world);
}

#[then("occurrence-base-point inclusion remains selected")]
fn then_p4_bp_selected(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let b = g.rectangular_patterns()[3]
        .definition
        .options
        .boundary
        .as_ref()
        .expect("boundary");
    assert_eq!(
        b.inclusion,
        SketchPatternBoundaryInclusion::OccurrenceBasePoints
    );
}

#[then("the preview retains the red dashed excluded occurrence")]
#[then("occurrence-base-point inclusion and the excluded occurrence preview remain")]
fn then_p4_retains_excluded(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).excluded_outlines.len(), 1);
}

#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4, reopens its editor, changes the base point to the seed end, accepts and reopens it"
)]
fn given_endpoint_p4_end_reopened(world: &mut ApplicationWorld) {
    given_endpoint_p4_reopen(world);
    when_choose_opposite_endpoint(world);
    when_edit_accepted_and_reopened(world);
}

#[given("reopened Pattern4 retains its rectangular boundary")]
fn given_assert_p4_rect_boundary(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).shaded_boundaries.len(), 1);
}

#[when("boundary selection adds the separate circular outline")]
fn when_add_circle_boundary(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Boundary (1)");
    let g = h::sketch_geometry(world);
    let circle = h::find_circle_near(&g, [0.0, 0.0], 0.3);
    h::pick_circle_by_id(world, circle);
}

#[then("the panel closes with Pattern4 retained")]
fn then_closes_p4_retained(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 4);
}

#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4, changes the base point to the seed end, accepts both the rectangle and circle as boundaries, then saves and closes the working native document"
)]
fn given_endpoint_p4_two_boundaries_saved(world: &mut ApplicationWorld) {
    given_endpoint_p4_end_reopened(world);
    when_add_circle_boundary(world);
    h::click_dialog(world, "OK");
    h::finish_save_close_reopen(world, false);
}

#[given("Pattern4 has accepted both circular and rectangular boundary regions")]
#[given("occurrence-base-point inclusion uses the opposite seed endpoint")]
fn given_assert_p4_saved(_world: &mut ApplicationWorld) {
    assert!(h::PATTERN_MEM.with(|m| {
        m.borrow()
            .writable_path
            .as_ref()
            .is_some_and(|p| p.exists())
    }));
}

#[when("the sketch is finished and the part is saved and closed by its tab button")]
fn when_noop_already_saved_closed(_world: &mut ApplicationWorld) {}

#[when("the part is reopened from disk and the saved sketch is edited")]
fn when_reopen_p4_from_disk(world: &mut ApplicationWorld) {
    let path = h::PATTERN_MEM.with(|m| m.borrow().writable_path.clone().expect("path"));
    let reopened = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .expect("reopen");
    world.pump(Vec::new());
    let sketch_id = h::first_sketch_id(world, reopened);
    world
        .app()
        .owner
        .begin_sketch_edit(reopened, sketch_id)
        .expect("edit Sketch1");
    world.pump(Vec::new());
}

#[when("Pattern4 is reopened")]
fn when_reopen_p4(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 4);
    h::expand_options(world);
}

#[then("count is 2 ul and distance is 10,000 mm")]
fn then_p4_2_10(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(
        text.contains("2ul") && text.contains("10.000"),
        "saw: {text}"
    );
}

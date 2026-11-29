// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/construction`: scenarios 14–16 (construction ellipse, Horizontal glyph, Dimension).
use super::super::super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, SketchConstraintId, SketchEntityId};
use oblikovati_viewport::{ViewportPhysicalKey, ViewportSketchFeedback};

fn first_ellipse_id(world: &mut ApplicationWorld) -> SketchEntityId {
    world
        .edited_geometry()
        .ellipses()
        .first()
        .expect("expected an ellipse in sketch")
        .id()
}

fn ellipse_center_id(world: &mut ApplicationWorld) -> SketchEntityId {
    world
        .edited_geometry()
        .ellipses()
        .first()
        .expect("expected an ellipse")
        .center()
}

fn ellipse_center_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let center = geometry.point(ellipse_center_id(world)).unwrap().position;
    world.sketch_pixel_of(center)
}

fn ellipse_perimeter_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let ellipse = geometry.ellipses().first().copied().expect("ellipse");
    let center = geometry.point(ellipse.center()).unwrap().position;
    let [u, v] = ellipse.major_axis();
    let [_, minor_r] = ellipse.radii();
    // Pick minor-axis vertex (away from major-axis Horizontal glyph and center).
    let pt = [center[0] - v * minor_r, center[1] + u * minor_r];
    world.sketch_pixel_of(pt)
}

fn horizontal_ellipse_constraint_id(world: &mut ApplicationWorld) -> SketchConstraintId {
    let ellipse = first_ellipse_id(world);
    world
        .edited_geometry()
        .constraints()
        .iter()
        .find_map(|c| match c.relation {
            PlanarConstraint::EllipseAxisAlignment {
                ellipse: id,
                vertical: false,
                ..
            } if id == ellipse => Some(c.id),
            _ => None,
        })
        .expect("expected Horizontal major-axis constraint on ellipse")
}

#[given(
    "a writable copy of `fixtures/cad/ellipse/horizontal-selection-candidate.opd` is open with Sketch1 being edited"
)]
fn open_horizontal_ellipse_writable(world: &mut ApplicationWorld) {
    open_sketch_fixture(
        world,
        "fixtures/cad/ellipse/horizontal-selection-candidate.opd",
        true,
    );
    world.text_creation_baseline = Some(world.edited_geometry());
}

#[given("the ellipse's Horizontal major-axis constraint glyph is visible")]
fn ellipse_horizontal_glyph_visible(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_annotation("H");
}

#[given("its perimeter, center and constraint glyph are independently pickable")]
fn ellipse_targets_independently_pickable(world: &mut ApplicationWorld) {
    let perimeter = ellipse_perimeter_pixel(world);
    let center = ellipse_center_pixel(world);
    let glyph = glyph_pixel(world, "H");
    for (a, b) in [(perimeter, center), (perimeter, glyph), (center, glyph)] {
        let dist = ((a[0] - b[0]) as f64).hypot((a[1] - b[1]) as f64);
        assert!(
            dist > 14.0,
            "expected ellipse targets {a:?} and {b:?} to be separated"
        );
    }
}

#[given("the ellipse is the only selected object")]
fn select_ellipse_only(world: &mut ApplicationWorld) {
    let ellipse = first_ellipse_id(world);
    let at = ellipse_perimeter_pixel(world);
    synthetic_click(world, at);
    expect_only_entity_selected(world, ellipse);
}

#[when("the user clicks the Horizontal constraint glyph without a modifier")]
fn click_horizontal_glyph(world: &mut ApplicationWorld) {
    click_glyph(world, "H", false);
}

#[then("the Horizontal constraint is the only selected object")]
fn horizontal_constraint_only_selected(world: &mut ApplicationWorld) {
    let constraint = horizontal_ellipse_constraint_id(world);
    expect_only_constraint_selected(world, constraint);
}

#[when("the user clicks the ellipse center without a modifier")]
fn click_ellipse_center(world: &mut ApplicationWorld) {
    let at = ellipse_center_pixel(world);
    synthetic_click(world, at);
}

#[then("the center point is the only selected object")]
fn center_point_only_selected(world: &mut ApplicationWorld) {
    let center = ellipse_center_id(world);
    expect_only_entity_selected(world, center);
}

#[then("a nearby pick cue identifies a point in Sketch1")]
fn nearby_pick_cue_identifies_point(world: &mut ApplicationWorld) {
    let cue = world
        .state()
        .sketch_pick_cue
        .expect("expected active pick cue");
    assert!(
        cue.text.contains("Point") && cue.text.contains("Sketch1"),
        "expected point pick cue in Sketch1, got {:?}",
        cue.text
    );
}

#[when("the user clicks the ellipse perimeter without a modifier")]
fn click_ellipse_perimeter(world: &mut ApplicationWorld) {
    let at = ellipse_perimeter_pixel(world);
    synthetic_click(world, at);
}

#[then("the ellipse is the only selected object")]
fn ellipse_only_selected(world: &mut ApplicationWorld) {
    let ellipse = first_ellipse_id(world);
    expect_only_entity_selected(world, ellipse);
}

#[then("the ellipse remains in construction format")]
fn ellipse_remains_construction(world: &mut ApplicationWorld) {
    let ellipse = first_ellipse_id(world);
    assert!(world.edited_geometry().is_construction(ellipse).unwrap());
}

#[then("its position and shape remain unchanged")]
#[then("the ellipse remains in place")]
#[then("the construction ellipse remains in place")]
fn ellipse_remains_in_place(world: &mut ApplicationWorld) {
    let before = world
        .text_creation_baseline
        .clone()
        .expect("expected recorded ellipse baseline");
    let after = world.edited_geometry();
    let e0 = before.ellipses()[0];
    let e1 = after.ellipses()[0];
    assert_eq!(e0.id(), e1.id());
    assert_eq!(e0.radii(), e1.radii());
    assert_eq!(e0.major_axis(), e1.major_axis());
    assert_eq!(
        before.point(e0.center()).unwrap().position,
        after.point(e1.center()).unwrap().position
    );
}

// Scenario 15
#[given("the ellipse is selected and has Construction enabled")]
fn ellipse_selected_and_construction_enabled(world: &mut ApplicationWorld) {
    select_ellipse_only(world);
    click_ribbon_construction(world);
    ellipse_remains_construction(world);
}

#[when("the user right-clicks the Horizontal constraint glyph")]
fn right_click_horizontal_glyph(world: &mut ApplicationWorld) {
    click_glyph(world, "H", true);
}

#[then("the ellipse and its major-axis indicator are highlighted")]
fn ellipse_highlighted_for_horizontal_glyph(world: &mut ApplicationWorld) {
    let ellipse = first_ellipse_id(world);
    let native = &world.app().window.native;
    let feedback = native.glyph_hover.as_ref().or(native.tool_hover.as_ref());
    let Some(ViewportSketchFeedback::Entities(hover)) = feedback else {
        panic!("expected viewport entity highlight for ellipse");
    };
    assert!(
        hover.entities.contains(&ellipse),
        "expected ellipse {ellipse:?} highlighted, got {:?}",
        hover.entities
    );
}

#[when("the user presses Escape and right-clicks the ellipse center")]
fn escape_and_right_click_ellipse_center(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let at = ellipse_center_pixel(world);
    synthetic_right_click(world, at);
}

#[then("its marking menu offers Center Point and Finish 2D Sketch")]
fn center_marking_menu_offers_center_point_and_finish(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    world.expect_text("Finish 2D Sketch");
}

#[when("the user presses Escape and right-clicks the ellipse perimeter")]
fn escape_and_right_click_ellipse_perimeter(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let at = ellipse_perimeter_pixel(world);
    synthetic_right_click(world, at);
}

#[then("its marking menu shows Construction checked")]
fn marking_menu_shows_construction_checked(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_context
            .as_ref()
            .is_some_and(|ctx| ctx.construction),
        "expected Construction checked in marking menu"
    );
    world.expect_text("Construction");
}

#[then("its context list offers Display Curvature")]
fn context_list_offers_display_curvature(world: &mut ApplicationWorld) {
    world.expect_text("Display Curvature");
}

// Scenario 16
#[given(
    "a writable copy of `fixtures/cad/ellipse/rotated-measured.opd` is open with Sketch1 being edited"
)]
fn open_rotated_ellipse_writable(world: &mut ApplicationWorld) {
    open_sketch_fixture(world, "fixtures/cad/ellipse/rotated-measured.opd", true);
    world.text_creation_baseline = Some(world.edited_geometry());
}

#[given("the user selects the ellipse, enables Construction and clears the selection")]
fn select_ellipse_construction_and_clear(world: &mut ApplicationWorld) {
    select_ellipse_only(world);
    click_ribbon_construction(world);
    ellipse_remains_construction(world);
    clear_selection(world);
}

#[when("the user starts General Dimension")]
fn start_general_dimension(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    assert!(world.state().dimension_tool_active);
}

#[when("the user clicks the ellipse perimeter")]
fn click_ellipse_perimeter_for_dimension(world: &mut ApplicationWorld) {
    let at = ellipse_perimeter_pixel(world);
    synthetic_click(world, at);
    hover_pixel(world, [at[0] + 45, at[1] - 35]);
}

#[then("the construction ellipse is accepted as a dimension target")]
fn construction_ellipse_accepted_as_dimension_target(world: &mut ApplicationWorld) {
    assert!(world.state().dimension_tool_active);
    let ellipse = first_ellipse_id(world);
    expect_only_entity_selected(world, ellipse);
}

#[then("a temporary dimension guide and value appear at the pointer")]
fn temporary_dimension_guide_appears(world: &mut ApplicationWorld) {
    let has_preview = world
        .state()
        .dimension_labels
        .iter()
        .any(|label| label.role == oblikovati_gui::GuiDimensionLabelRole::Preview);
    assert!(
        has_preview || world.text().contains('='),
        "expected temporary dimension preview annotation at pointer"
    );
}

#[when("the user presses Escape before placing the dimension")]
fn escape_before_placing_dimension(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the temporary dimension guide disappears and the sketch returns to Ready")]
fn dimension_guide_disappears_and_ready(world: &mut ApplicationWorld) {
    assert!(!world.state().dimension_tool_active);
    world.expect_ready();
}

#[then("no new dimension is placed")]
fn no_new_dimension_placed(world: &mut ApplicationWorld) {
    let before_count = world
        .text_creation_baseline
        .as_ref()
        .expect("expected baseline")
        .dimensional_constraints()
        .count();
    assert_eq!(
        world.edited_geometry().dimensional_constraints().count(),
        before_count
    );
}

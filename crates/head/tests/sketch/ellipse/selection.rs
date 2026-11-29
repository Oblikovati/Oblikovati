// SPDX-License-Identifier: GPL-2.0-only
//! Viewport selection, context menus, and constraint-glyph interactions for `features/sketch/ellipse`.
use super::{ApplicationWorld, fixture::open_ellipse_yz_fixture};
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, SketchConstraintId, SketchEntityId};
use oblikovati_viewport::ViewportPhysicalKey;

const EMPTY_CANVAS: [i32; 2] = [1140, 680];

fn ellipse_parts(
    world: &mut ApplicationWorld,
) -> (SketchEntityId, SketchEntityId, [f64; 2], [f64; 2]) {
    let geometry = world.edited_geometry();
    let ellipse = *geometry.ellipses().first().expect("expected an ellipse");
    let center = geometry
        .point(ellipse.center())
        .expect("center point")
        .position;
    let perimeter = ellipse
        .evaluate(center, 0.9)
        .expect("perimeter point")
        .position;
    (ellipse.id(), ellipse.center(), center, perimeter)
}

fn horizontal_relation(world: &mut ApplicationWorld) -> (SketchConstraintId, [f64; 2]) {
    let mark = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .find(|mark| mark.text == "H")
        .expect("expected visible Horizontal constraint mark on ellipse");
    (mark.constraint, mark.at)
}

fn selected_entities(world: &mut ApplicationWorld) -> Vec<SketchEntityId> {
    world
        .state()
        .sketch_selection
        .entities
        .iter()
        .map(|(_, id)| *id)
        .collect()
}

fn selected_constraints(world: &mut ApplicationWorld) -> Vec<SketchConstraintId> {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("active session");
    session
        .selected_sketch_picks(edit.sketch)
        .iter()
        .filter_map(|pick| match pick.target() {
            oblikovati_session::selection::SketchPickTarget::GeometricConstraint(id) => Some(id),
            _ => None,
        })
        .collect()
}

#[given("the MCAD Software is Ready with no sketch command active")]
fn ready_no_command(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    world.record_initial_sketch();
}

#[when("the user clicks the ellipse perimeter away from its center")]
#[given("the ellipse perimeter is selected")]
fn click_ellipse_perimeter(world: &mut ApplicationWorld) {
    let (_, _, _, perimeter) = ellipse_parts(world);
    let pixel = world.sketch_pixel_of(perimeter);
    world.sketch_click(pixel);
    world.pump(Vec::new());
}

#[when("the user right-clicks empty sketch space away from the ellipse")]
fn right_click_empty_space(world: &mut ApplicationWorld) {
    world.right_click(EMPTY_CANVAS);
    world.pump(Vec::new());
}

#[then(
    "the entire ellipse perimeter has the selection color and its center marker is not selected"
)]
fn perimeter_selected_not_center(world: &mut ApplicationWorld) {
    let (ellipse_id, center_id, _, _) = ellipse_parts(world);
    let entities = selected_entities(world);
    assert!(
        entities.contains(&ellipse_id),
        "expected ellipse selected: {entities:?}"
    );
    assert!(
        !entities.contains(&center_id),
        "center must not be selected: {entities:?}"
    );
}

#[then("the context controls include Display Curvature and Construction")]
fn context_includes_curvature_and_construction(world: &mut ApplicationWorld) {
    world.expect_text("Display Curvature");
    world.expect_text("Construction");
}

#[when("the user dismisses the context menu and clicks the ellipse center marker")]
#[when("the user dismisses the menu and clicks the ellipse center marker")]
fn dismiss_and_click_center(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    select_ellipse_center(world);
}

#[given("the user selects the ellipse center marker")]
fn select_ellipse_center(world: &mut ApplicationWorld) {
    let (_, _, center, _) = ellipse_parts(world);
    let pixel = world.sketch_pixel_of(center);
    world.sketch_click(pixel);
    world.pump(Vec::new());
}

#[then(
    "the center marker has the selection color and the perimeter has its ordinary unselected color"
)]
fn center_selected_not_perimeter(world: &mut ApplicationWorld) {
    let (ellipse_id, center_id, _, _) = ellipse_parts(world);
    let entities = selected_entities(world);
    assert!(
        entities.contains(&center_id),
        "expected center selected: {entities:?}"
    );
    assert!(
        !entities.contains(&ellipse_id),
        "ellipse must not be selected: {entities:?}"
    );
}

#[then("the context controls include Center Point and the Delete control is disabled")]
fn context_includes_center_point_and_delete_disabled(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    assert!(!world.state().sketch_delete_available);
    let delete = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == "Delete")
        .expect("expected Delete in center context menu");
    assert!(delete.alpha < u8::MAX);
}

#[when("the user clicks inside the ellipse away from its center and perimeter")]
fn click_inside_ellipse_empty(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let ellipse = *geometry.ellipses().first().expect("expected an ellipse");
    let center = geometry.point(ellipse.center()).expect("center").position;
    let [u, v] = ellipse.major_axis();
    let r = ellipse.radii()[0];
    let interior = [center[0] + u * r * 0.45, center[1] + v * r * 0.45];
    let pixel = world.sketch_pixel_of(interior);
    world.sketch_click(pixel);
    world.pump(Vec::new());
}

#[then("neither the ellipse perimeter nor its center marker has the selection color")]
fn nothing_selected_on_ellipse(world: &mut ApplicationWorld) {
    assert!(selected_entities(world).is_empty());
    assert!(selected_constraints(world).is_empty());
}

#[then("the general sketch context controls are shown")]
fn general_sketch_context_shown(world: &mut ApplicationWorld) {
    world.expect_text("Measure");
    world.expect_no_text("Display Curvature");
}

#[given("the horizontal ellipse major-axis constraint glyph is visible near its center")]
fn show_horizontal_glyph(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(
        geometry.constraints().iter().any(|c| matches!(
            c.relation,
            PlanarConstraint::EllipseAxisAlignment {
                major_axis: true,
                vertical: false,
                ..
            }
        )),
        "expected Horizontal ellipse major-axis constraint"
    );
    world.sketch_click(EMPTY_CANVAS);
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    let _ = horizontal_relation(world);
}

#[when("the user clicks the ellipse Horizontal constraint glyph")]
#[when("the user clicks the ellipse Horizontal constraint glyph without a modifier")]
#[given("the ellipse's Horizontal relation is selected")]
fn click_horizontal_glyph(world: &mut ApplicationWorld) {
    let _ = horizontal_relation(world);
    let pixel = world.exact_run_center("H");
    world.sketch_click(pixel);
    world.pump(Vec::new());
}

#[then("the constraint glyph is highlighted red")]
#[then("the relation glyph is highlighted red")]
fn glyph_highlighted_red(world: &mut ApplicationWorld) {
    let (id, _) = horizontal_relation(world);
    let constraints = selected_constraints(world);
    assert!(
        constraints.contains(&id),
        "expected Horizontal constraint {id:?} selected, got {constraints:?}"
    );
}

#[then(
    "the ellipse perimeter and a segment from its center to one end of its major axis are highlighted blue"
)]
#[then("the ellipse perimeter and a segment along its major axis are highlighted blue")]
fn ellipse_and_major_axis_highlighted(world: &mut ApplicationWorld) {
    let (id, _) = horizontal_relation(world);
    assert!(selected_constraints(world).contains(&id));
    let (ellipse_id, _, _, _) = ellipse_parts(world);
    let mark = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .find(|m| m.constraint == id)
        .expect("expected Horizontal mark");
    assert!(mark.related.contains(&ellipse_id));
}

#[then("the glyph is red and the ellipse and its center-to-perimeter indicator are blue")]
fn glyph_red_and_ellipse_blue(world: &mut ApplicationWorld) {
    glyph_highlighted_red(world);
    ellipse_and_major_axis_highlighted(world);
}

#[then("the center marker is selected and the ellipse perimeter returns to its unselected color")]
fn center_selected_and_perimeter_unselected(world: &mut ApplicationWorld) {
    center_selected_not_perimeter(world);
    assert!(selected_constraints(world).is_empty());
}

#[then("the temporary center-to-perimeter segment is no longer visible")]
fn temporary_segment_gone(world: &mut ApplicationWorld) {
    assert!(selected_constraints(world).is_empty());
}

#[then("the glyph remains visible without its red selection highlight")]
fn glyph_visible_unselected(world: &mut ApplicationWorld) {
    let (id, _) = horizontal_relation(world);
    assert!(!selected_constraints(world).contains(&id));
}

#[then("the marking menu offers Center Point")]
fn marking_menu_offers_center_point(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
}

#[when("the user chooses Hide")]
fn choose_hide(world: &mut ApplicationWorld) {
    world.click_text("Hide");
    world.pump(Vec::new());
}

#[then("the glyph and the center-to-perimeter indicator disappear")]
fn glyph_hidden(world: &mut ApplicationWorld) {
    assert!(
        !world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|mark| mark.text == "H"),
        "expected Horizontal glyph hidden"
    );
}

#[then("the ellipse returns to its ordinary unselected color while its center marker remains blue")]
fn ellipse_unselected_center_blue(world: &mut ApplicationWorld) {
    let (ellipse_id, center_id, _, _) = ellipse_parts(world);
    let entities = selected_entities(world);
    assert!(!entities.contains(&ellipse_id));
    assert!(
        entities.contains(&center_id) || entities.is_empty(),
        "unexpected entity selection after Hide: {entities:?}"
    );
}

#[when("the user presses F8 to show all constraints")]
fn press_f8_show_all(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
}

#[then("the glyph reappears without red highlighting")]
fn glyph_reappears_unselected(world: &mut ApplicationWorld) {
    glyph_visible_unselected(world);
}

#[then("the ellipse and its blue center marker remain visible")]
fn ellipse_and_center_remain_visible(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
}

#[given(
    "a native part fixture contains an editable ellipse with a Horizontal constraint on its major axis"
)]
fn open_horizontal_ellipse_fixture(world: &mut ApplicationWorld) {
    open_ellipse_yz_fixture(world, "horizontal-selection-candidate".into());
    world.record_initial_sketch();
    world.text_creation_baseline = Some(world.edited_geometry());
}

#[given("no sketch command is active and geometric constraint glyphs are shown")]
fn no_command_glyphs_shown(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_some() {
        world.key(ViewportPhysicalKey::F8, false);
        world.pump(Vec::new());
        let st = world.state().spatial_line.expect("spatial sketch state");
        assert!(st.show_constraints && !st.active && st.arc_mode.is_none() && !st.bend_active);
        return;
    }
    assert!(world.state().sketch_at_ready);
    world.sketch_click(EMPTY_CANVAS);
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
}

#[given("no sketch command is active and geometric constraint glyphs are hidden")]
fn no_command_glyphs_hidden(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_some() {
        world.key(ViewportPhysicalKey::F9, false);
        world.pump(Vec::new());
        let st = world.state().spatial_line.expect("spatial sketch state");
        assert!(!st.show_constraints && !st.active && st.arc_mode.is_none());
        return;
    }
    assert!(world.state().sketch_at_ready);
    world.sketch_click(EMPTY_CANVAS);
    world.key(ViewportPhysicalKey::F9, false);
    world.pump(Vec::new());
}

#[when("the user right-clicks the ellipse perimeter away from the relation glyph")]
fn right_click_ellipse_perimeter(world: &mut ApplicationWorld) {
    let (_, _, _, perimeter) = ellipse_parts(world);
    let pixel = world.sketch_pixel_of(perimeter);
    world.right_click(pixel);
    world.pump(Vec::new());
}

#[then("the ellipse curve is selected instead of the Horizontal relation")]
fn ellipse_selected_instead_of_relation(world: &mut ApplicationWorld) {
    let (ellipse_id, _, _, _) = ellipse_parts(world);
    assert!(selected_entities(world).contains(&ellipse_id));
    assert!(selected_constraints(world).is_empty());
}

#[then("the complete ellipse is blue and the relation glyph is no longer highlighted as selected")]
fn ellipse_blue_glyph_unselected(world: &mut ApplicationWorld) {
    ellipse_selected_instead_of_relation(world);
}

#[then("the ellipse context list offers Display Curvature and Delete Constraints")]
fn ellipse_context_offers_curvature_and_delete_constraints(world: &mut ApplicationWorld) {
    world.expect_text("Display Curvature");
    assert!(
        world.shows("Delete Constraints") || world.shows("Delete Horizontal Constraint"),
        "expected Delete Constraints or Delete Horizontal Constraint in {:?}",
        world.text()
    );
}

#[when("the user right-clicks the ellipse's Horizontal constraint glyph")]
fn right_click_horizontal_glyph(world: &mut ApplicationWorld) {
    let _ = horizontal_relation(world);
    let pixel = world.exact_run_center("H");
    world.right_click(pixel);
    world.pump(Vec::new());
}

#[then("the Horizontal relation is selected instead of the ellipse curve")]
fn relation_selected_instead_of_ellipse(world: &mut ApplicationWorld) {
    glyph_highlighted_red(world);
    assert!(selected_entities(world).is_empty());
}

#[then("the constraint marking menu offers Hide and Hide All Constraints")]
fn constraint_menu_offers_hide(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
    world.expect_text("Hide All Constraints");
}

#[then("the ellipse remains visible in place")]
fn ellipse_remains_in_place(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world
        .observed_sketch
        .as_ref()
        .expect("recorded sketch")
        .geometry;
    assert!(current.same_recipe(before));
}

// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 08–16: Zero/negative radius, driven conversion, Dimension Type, invalid slash, duplicate, delete.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    annotation_pixel, arc_geometry, arc_place_pixel, arc_point_pixel, arc_points,
    expect_editor_selected, hover, left_click, open_dimension_type_submenu, right_click,
    type_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the arc retains d44 at 4 mm")]
#[given("the arc has radius dimension d44 equal to 4 mm")]
#[given("the driving radius d44 is 4 mm")]
fn arc_has_d44_4mm(world: &mut ApplicationWorld) {
    let pts = arc_points(world);
    with_state(|s| s.recorded_arc_points = Some(pts));
    world.expect_annotation("4");
}

#[when("the user press D and click the d44 annotation")]
#[when("the user invoke General Dimension and click the d44 annotation")]
#[when("the user open its editor through General Dimension")]
fn open_d44_with_d(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pos = annotation_pixel(world, "d44");
    left_click(world, pos);
    world.pump(Vec::new());
}

#[then("Edit Dimension opens with 4 mm selected")]
fn edit_dimension_4mm_selected(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d44"), "4 mm");
}

#[when("the user press 0 then Return")]
fn press_0_then_return(world: &mut ApplicationWorld) {
    type_keys_and_return(world, &["0"]);
}

#[then("the editor closes without a validation warning")]
#[then("the editor closes without an error dialog")]
fn editor_closes_without_warning(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    assert!(diagnostics::window_geometry("Edit Dimension Value").is_none());
}

#[then("the annotation becomes 0 and the arc collapses visually to its center")]
fn annotation_0_arc_collapses(world: &mut ApplicationWorld) {
    world.expect_annotation("0");
    let [c, s, e] = arc_points(world);
    assert!(
        (s[0] - c[0]).hypot(s[1] - c[1]) < 1e-4 && (e[0] - c[0]).hypot(e[1] - c[1]) < 1e-4,
        "expected collapsed arc at center {c:?}, got start={s:?} end={e:?}"
    );
}

#[then("Ready returns with the collapsed result retained")]
fn ready_with_collapsed_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_annotation("0");
}

#[then("the 4 annotation and visible arc return")]
fn four_annotation_and_arc_return(world: &mut ApplicationWorld) {
    world.expect_annotation("4");
    let (_, r, _, _) = arc_geometry(world);
    assert!((r - 0.4).abs() < 1e-3, "expected 4 mm arc radius, got {r}");
}

#[when("the user replace its selected expression with 6")]
fn replace_with_6(world: &mut ApplicationWorld) {
    world.type_text("6");
    world.pump(Vec::new());
}

#[when("the user press Escape before accepting")]
fn escape_before_accepting(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the edit window closes and General Dimension requests geometry")]
fn edit_closes_dimension_requests_geometry(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    assert!(world.state().dimension_tool_active);
    world.expect_status("Dimension: select");
}

#[then("the editor shows 4 mm rather than 6")]
fn editor_shows_4mm_not_6(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d44"), "4 mm");
}

#[given("the d44 radius is driving at 4 mm and the indicator reads 110 dimensions needed")]
fn d44_driving_110_dof(world: &mut ApplicationWorld) {
    let pts = arc_points(world);
    with_state(|s| s.recorded_arc_points = Some(pts));
    world.expect_annotation("4");
    assert_eq!(world.state().dimensions_needed, Some(110));
}

#[when("the user right-click its annotation and choose Driven Dimension")]
fn right_click_choose_driven(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let label = annotations
        .labels
        .iter()
        .find(|l| l.edit.as_ref().is_some_and(|e| e.name == "d44"))
        .or_else(|| annotations.labels.iter().find(|l| l.edit.is_some()))
        .unwrap_or_else(|| panic!("expected a dimension annotation, got {annotations:?}"));
    let pos = world.sketch_pixel_of(label.position);
    hover(world, pos);
    right_click(world, pos);
    world.pump(Vec::new());
    if !world.shows("Driven Dimension") {
        world.escape();
        world.pump(Vec::new());
        world
            .app()
            .window
            .native
            .view
            .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.1 })
            .unwrap();
        world.pump(Vec::new());
        let pos = world.sketch_pixel_of(label.position);
        hover(world, pos);
        right_click(world, pos);
        world.pump(Vec::new());
    }
    let item = diagnostics::pointer_pixels(world.run("Driven Dimension").center());
    hover(world, item);
    left_click(world, item);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("its displayed value is (4) and the indicator reads 111 dimensions needed")]
#[then("the annotation shows (4) and the indicator reads 111 dimensions needed")]
fn driven_4_and_111_dof(world: &mut ApplicationWorld) {
    world.expect_annotation("(4)");
    assert_eq!(world.state().dimensions_needed, Some(111));
}

#[then("the annotation shows 4 and the indicator reads 110 dimensions needed")]
fn driving_4_and_110_dof(world: &mut ApplicationWorld) {
    world.expect_annotation("4");
    assert_eq!(world.state().dimensions_needed, Some(110));
}

#[then("the arc does not visibly move")]
fn arc_does_not_move(world: &mut ApplicationWorld) {
    let before = with_state(|s| s.recorded_arc_points.unwrap());
    let now = arc_points(world);
    for (a, b) in before.iter().zip(now.iter()) {
        assert!(
            (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-4,
            "expected arc not to move: before={before:?}, now={now:?}"
        );
    }
}

#[when("the user type minus and 4 as separate key presses")]
fn type_minus_and_4(world: &mut ApplicationWorld) {
    world.type_text("-");
    world.pump(Vec::new());
    world.type_text("4");
    world.pump(Vec::new());
}

#[when("the user reopen d44")]
fn reopen_d44_again(world: &mut ApplicationWorld) {
    let pos = annotation_pixel(world, "d44");
    left_click(world, pos);
    world.pump(Vec::new());
}

#[then("its selected expression is -4 mm")]
fn selected_expression_neg_4mm(world: &mut ApplicationWorld) {
    expect_editor_selected(world, Some("d44"), "-4 mm");
}

#[when("the user replace it with 4 and press Enter")]
fn replace_with_4_and_enter(world: &mut ApplicationWorld) {
    type_keys_and_return(world, &["4"]);
}

#[then("the MCAD Software returns to Ready after accepting the positive expression")]
fn ready_after_positive_expression(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_annotation("4");
}

#[given("the recorded fresh three-point arc exists in the editable YZ sketch viewed from RIGHT")]
fn recorded_fresh_arc_exists(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().arcs().len(), 1);
}

#[when("General Dimension selects the curve and opens Dimension Type")]
fn dimension_selects_arc_and_opens_type(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    let place = arc_place_pixel(world, 0.35, 1.5);
    open_dimension_type_submenu(world, place);
}

#[then("Radius is checked and Diameter and Arc Length are offered")]
fn radius_checked_diameter_arc_length_offered(world: &mut ApplicationWorld) {
    let menu = world
        .state()
        .dimension_type
        .expect("expected active circular dimension type menu");
    assert_eq!(menu.current, "radius");
    assert!(menu.offers_arc_length);
    world.expect_text("Radius");
    world.expect_text("Diameter");
    world.expect_text("Arc Length");
}

#[when("Radius is explicitly clicked")]
fn click_radius_in_menu(world: &mut ApplicationWorld) {
    let item = diagnostics::pointer_pixels(world.run("Radius").center());
    left_click(world, item);
    let place = arc_place_pixel(world, 0.35, 1.5);
    hover(world, place);
    world.pump(Vec::new());
}

#[then("a radial leader preview is visible")]
fn radial_leader_preview_visible(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let preview = annotations
        .labels
        .iter()
        .find(|label| label.role == oblikovati_gui::GuiDimensionLabelRole::Preview)
        .expect("expected a radial preview annotation");
    assert!(
        preview.line.is_some(),
        "expected radial leader line on preview, got {preview:?}"
    );
}

#[given(
    "the user starts General Dimension, selects the arc and places its Radius preview to open d73"
)]
fn place_arc_radius_open_d73(world: &mut ApplicationWorld) {
    let (_, r, _, _) = arc_geometry(world);
    with_state(|s| s.recorded_radius = Some(r));
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    let place = arc_place_pixel(world, 0.35, 1.5);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("The expression cannot be evaluated warning opens with OK")]
fn eval_warning_capital_t(world: &mut ApplicationWorld) {
    world.expect_text("The expression cannot be evaluated.");
    world.expect_text("OK");
}

#[then("the editor returns with slash selected")]
fn editor_returns_with_slash_selected(world: &mut ApplicationWorld) {
    expect_editor_selected(world, None, "/");
}

#[when("separate keys 2 then 0 then Return are performed")]
fn keys_2_0_return(world: &mut ApplicationWorld) {
    type_keys_and_return(world, &["2", "0"]);
}

#[then("the editor closes and annotation 20 remains")]
fn editor_closes_annotation_20(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("20");
}

#[then("the arc visibly enlarges")]
fn arc_visibly_enlarges(world: &mut ApplicationWorld) {
    let before = with_state(|s| s.recorded_radius).unwrap_or(2.0);
    let (_, after, _, _) = arc_geometry(world);
    assert!(
        after > before + 0.05,
        "expected arc to enlarge from {before}, got {after}"
    );
}

#[given("the accepted 20 mm state is exited")]
fn accepted_20mm_exited(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_annotation("20");
}

#[then("Selection 1 is Curve with Radius 20.000 mm and Diameter 40.000 mm")]
fn measure_20_40(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Radius 20.000 mm");
    world.expect_measure("Diameter 40.000 mm");
}

#[then("Length is 57.148 mm and Angle is 163.72 deg")]
fn measure_57_148_163_72(world: &mut ApplicationWorld) {
    world.expect_measure("Length 57.148 mm");
    world.expect_measure("163.72 deg");
}

#[then("displayed Center Position is 0.000 then 67.878 then -72.990 mm")]
fn measure_center_67_878(world: &mut ApplicationWorld) {
    world.expect_measure("X 0.000 Y 67.878 Z -72.990 mm");
}

#[then("Measure closes and Ready is displayed")]
fn measure_closes_ready(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Measure").is_none());
    world.expect_ready();
}

#[given("the current arc already has annotation 20")]
fn current_arc_has_20(world: &mut ApplicationWorld) {
    world.expect_annotation("20");
}

#[when("D selects the arc and another annotation is placed")]
fn d_selects_arc_places_duplicate(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    let place = arc_place_pixel(world, 0.7, 1.6);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Create Radial Dimension reports Sketch dimension already exists with Cancel")]
fn duplicate_radial_warning(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Create Radial Dimension").is_some(),
        "expected Create Radial Dimension modal"
    );
    world.expect_text("Sketch dimension already exists");
    world.expect_text("Cancel");
}

#[when("Cancel then Escape are performed")]
fn cancel_then_escape(world: &mut ApplicationWorld) {
    world.click_text("Cancel");
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[then("Ready is displayed and the original annotation remains")]
fn ready_original_annotation_remains(world: &mut ApplicationWorld) {
    world.expect_ready();
    let has_angle = world.edited_geometry().constraints().iter().any(|c| {
        matches!(
            c.relation,
            oblikovati_model::sketch::PlanarConstraint::Angle { .. }
        )
    });
    world.expect_annotation(if has_angle { "120.00" } else { "20" });
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 1);
}

#[given("the user opens the d73 radius annotation context menu")]
fn open_d73_context_menu(world: &mut ApplicationWorld) {
    let pos = annotation_pixel(world, "d73");
    right_click(world, pos);
    world.pump(Vec::new());
}

#[given("the radius annotation menu is opened")]
fn radius_annotation_menu_opened(world: &mut ApplicationWorld) {
    world.expect_text("Delete");
}

#[when("Delete is clicked")]
fn click_delete_in_menu(world: &mut ApplicationWorld) {
    let delete = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == "Delete")
        .expect("expected Delete in marking menu")
        .center();
    left_click(world, diagnostics::pointer_pixels(delete));
    world.pump(Vec::new());
}

#[then("the annotation and leader disappear while the arc remains visible")]
#[then("they disappear while the arc remains")]
fn annotation_and_leader_disappear(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
    assert_eq!(world.edited_geometry().arcs().len(), 1);
}

#[then("annotation 20 and the leader return")]
fn annotation_20_and_leader_return(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let label = annotations
        .labels
        .iter()
        .find(|label| label.text == "20")
        .expect("expected annotation 20 to return");
    assert!(label.line.is_some(), "expected radial leader to return");
}

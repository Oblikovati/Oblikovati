// SPDX-License-Identifier: GPL-2.0-only
//! Placement, sector previews, cancellation, duplicate refusal, and over-constraint steps.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    expect_editor_selected, hover, line_dir, open_measure_and_select_both, place_sector_annotation,
    record_sloping_orientation, sector_point, select_both_lines_in_dimension, sloping_line_index,
    type_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the sloping line and horizontal reference are available")]
#[given("the horizontal reference and sloping line permit angle change")]
#[given("the midpoint line and another sloping line are available")]
fn lines_available(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 2);
}

#[given("an oblique line has aligned length 10 mm and vertical component 4 mm")]
fn oblique_line_constrained(world: &mut ApplicationWorld) {
    let count = world.edited_geometry().dimensional_constraints().count();
    assert_eq!(count, 2, "expected aligned and vertical dimensions");
}

#[given("a separate horizontally constrained line exists")]
fn separate_horizontal_line(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 2);
}

#[given("the curve pair already has annotation 120.00")]
fn already_has_120(world: &mut ApplicationWorld) {
    world.expect_annotation("120.00");
}

#[given("General Dimension has selected the sloping and horizontal references")]
#[given("General Dimension has selected both references")]
fn given_selected_both_references(world: &mut ApplicationWorld) {
    select_both_lines_in_dimension(world);
    let pt = sector_point(world, true);
    let px = world.sketch_pixel_of(pt);
    hover(world, px);
    world.pump(Vec::new());
}

#[given("an angular preview is visible")]
fn given_angular_preview_visible(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    assert!(
        annotations
            .labels
            .iter()
            .any(|l| l.role == oblikovati_gui::GuiDimensionLabelRole::Preview),
        "expected an angular preview label"
    );
}

#[given(
    "the user selects both lines and places the supplementary angle, opening d72 at 145.3314419 degrees"
)]
fn given_place_supplementary_d72(world: &mut ApplicationWorld) {
    select_both_lines_in_dimension(world);
    place_sector_annotation(world, false);
    expect_editor_selected(world, "d72", "145.3314419 deg");
}

#[when("the user invoke General Dimension, select both curves and place the acute annotation")]
#[when("General Dimension selects both curves and places the acute annotation")]
fn invoke_and_place_acute(world: &mut ApplicationWorld) {
    record_sloping_orientation(world);
    select_both_lines_in_dimension(world);
    place_sector_annotation(world, true);
}

#[when("the user select the sloping and horizontal curves in General Dimension")]
#[when("the user select the oblique and horizontal curves in General Dimension")]
#[when("D selects both curves")]
fn select_both_curves_in_dim(world: &mut ApplicationWorld) {
    record_sloping_orientation(world);
    select_both_lines_in_dimension(world);
    let pt = sector_point(world, true);
    let px = world.sketch_pixel_of(pt);
    hover(world, px);
    world.pump(Vec::new());
}

#[when("place the annotation inside the acute sector")]
fn place_inside_acute_sector(world: &mut ApplicationWorld) {
    place_sector_annotation(world, true);
}

#[when("General Dimension selects both lines and the angular annotation is placed")]
fn select_both_and_place_midpoint_angle(world: &mut ApplicationWorld) {
    select_both_lines_in_dimension(world);
    place_sector_annotation(world, false);
}

#[when("the user move the pointer between the angular sectors")]
#[when("the pointer moves between sectors")]
fn move_pointer_between_sectors(world: &mut ApplicationWorld) {
    let acute_pt = sector_point(world, true);
    let acute_px = world.sketch_pixel_of(acute_pt);
    hover(world, acute_px);
    world.pump(Vec::new());
    let acute_text = preview_label_text(world);
    let supp_pt = sector_point(world, false);
    let supp_px = world.sketch_pixel_of(supp_pt);
    hover(world, supp_px);
    world.pump(Vec::new());
    let supp_text = preview_label_text(world);
    with_state(|state| {
        state.saw_acute_preview = acute_text
            .as_deref()
            .and_then(|t| t.parse::<f64>().ok())
            .is_some_and(|v| v < 90.0);
        state.saw_supplementary_preview = supp_text.as_deref() == Some("145.33");
    });
}

fn preview_label_text(world: &mut ApplicationWorld) -> Option<String> {
    crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner)
        .unwrap()
        .labels
        .into_iter()
        .find(|l| l.role == oblikovati_gui::GuiDimensionLabelRole::Preview)
        .map(|l| l.text)
}

#[then("the preview changes from an acute sector to supplementary 145.33")]
#[then("an acute preview changes to supplementary 145.33")]
fn then_preview_changes_to_145_33(world: &mut ApplicationWorld) {
    let (acute, supp) = with_state(|s| (s.saw_acute_preview, s.saw_supplementary_preview));
    assert!(acute, "expected acute sector preview before moving");
    assert!(supp, "expected supplementary 145.33 preview after moving");
    assert_eq!(preview_label_text(world).as_deref(), Some("145.33"));
}

#[when("Escape cancels the preview and General Dimension is invoked again")]
fn escape_and_reinvoke(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    assert!(world.state().dimension_tool_active);
}

#[when("the same curves are selected and the supplementary annotation is placed")]
fn select_same_and_place_supplementary(world: &mut ApplicationWorld) {
    select_both_lines_in_dimension(world);
    place_sector_annotation(world, false);
}

#[then("d72 opens with 22.6026594 deg selected")]
fn d72_opens_acute(world: &mut ApplicationWorld) {
    expect_editor_selected(world, "d72", "22.6026594 deg");
}

#[then("d72 opens with 145.3314419 deg selected")]
fn d72_opens_supplementary(world: &mut ApplicationWorld) {
    expect_editor_selected(world, "d72", "145.3314419 deg");
}

#[then("Edit Dimension opens with the current acute angle selected")]
fn editor_opens_acute(world: &mut ApplicationWorld) {
    expect_editor_selected(world, "d72", "22.6026594 deg");
}

#[then("Edit Dimension d17 opens with 127.910725 degrees selected")]
fn d17_opens_selected(world: &mut ApplicationWorld) {
    expect_editor_selected(world, "d17", "127.910725 deg");
}

#[when("separate keys 3 then 0 then Return are performed")]
#[when("the user type 3 then 0 and press Enter")]
fn type_30_return(world: &mut ApplicationWorld) {
    type_keys_and_return(world, &["3", "0"]);
}

#[when("separate keys 1 then 2 then 0 then Return are performed")]
fn type_120_return(world: &mut ApplicationWorld) {
    type_keys_and_return(world, &["1", "2", "0"]);
}

#[when("exit General Dimension")]
fn exit_general_dimension(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[when("1 then Escape are performed")]
fn type_1_then_escape(world: &mut ApplicationWorld) {
    world.type_text("1");
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[when("Return accepts the displayed value")]
fn return_accepts_displayed(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("annotation 30.00 is displayed")]
fn annotation_30_displayed(world: &mut ApplicationWorld) {
    world.expect_annotation("30.00");
}

#[then("annotation 30.00 is displayed and the line rotates")]
#[then("the annotation reads 30.00 and the sloping line rotates")]
fn annotation_30_and_rotates(world: &mut ApplicationWorld) {
    world.expect_annotation("30.00");
    let before = with_state(|s| s.recorded_sloping_dir).expect("recorded orientation");
    let idx = sloping_line_index(world);
    let after = line_dir(world, idx);
    let dot = (before[0] * after[0] + before[1] * after[1]).abs();
    assert!(dot < 0.999, "expected sloping line to rotate, dot={dot}");
}

#[then("the editor closes and the original 145.33 annotation remains")]
fn editor_closes_145_33_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("145.33");
}

#[then("the unaccepted 1 is not committed")]
fn unaccepted_1_not_committed(world: &mut ApplicationWorld) {
    world.expect_annotation("145.33");
}

#[then("the preview disappears and Ready is displayed with both curves retained")]
#[then("the preview disappears and Ready is displayed with the curves retained")]
fn preview_disappears_ready(world: &mut ApplicationWorld) {
    assert!(preview_label_text(world).is_none());
    world.expect_ready();
    assert_eq!(world.edited_geometry().lines().len(), 2);
}

#[then("an angular preview with extension lines appears")]
fn angular_preview_with_extensions(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let preview = annotations
        .labels
        .iter()
        .find(|l| l.role == oblikovati_gui::GuiDimensionLabelRole::Preview)
        .expect("expected angular preview");
    assert!(preview.line.is_some(), "expected angular preview line");
    assert!(
        preview.witnesses.is_some(),
        "expected angular preview extension lines"
    );
}

#[then("Create Angular Dimension reports that it will over-constrain the sketch")]
fn overconstrain_dialog_opens(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.expect_text("Create Angular Dimension");
    world.expect_text("over-constrain");
}

#[then("offers Accept to create a Driven Dimension")]
fn offers_accept_driven(world: &mut ApplicationWorld) {
    world.expect_text("Accept");
    world.expect_text("Driven Dimension");
}

#[then("the dialog closes without a new angular annotation")]
fn dialog_closes_no_angle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry("Create Angular Dimension").is_none());
    let has_angle = world.edited_geometry().constraints().iter().any(|c| {
        matches!(
            c.relation,
            oblikovati_model::sketch::PlanarConstraint::Angle { .. }
        )
    });
    assert!(!has_angle, "expected no new angular annotation");
}

#[then("General Dimension remains active")]
fn general_dimension_remains_active(world: &mut ApplicationWorld) {
    assert!(world.state().dimension_tool_active);
}

#[then("the sketch returns to Ready with both lines and prior dimensions retained")]
fn returns_ready_with_prior_dims(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().lines().len(), 2);
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 2);
}

#[when("D selects the same curves and another annotation is placed")]
fn select_same_and_place_duplicate(world: &mut ApplicationWorld) {
    select_both_lines_in_dimension(world);
    place_sector_annotation(world, false);
}

#[then("Create Angular Dimension reports Sketch dimension already exists with Cancel")]
fn duplicate_angular_dialog(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.expect_text("Create Angular Dimension");
    world.expect_text("Sketch dimension already exists");
    world.expect_text("Cancel");
}

#[then("General Dimension remains active and the annotation displays 127.92")]
fn general_dim_active_and_127_91(world: &mut ApplicationWorld) {
    assert!(world.state().dimension_tool_active);
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let shown = annotations
        .labels
        .iter()
        .find(|l| l.role == oblikovati_gui::GuiDimensionLabelRole::Driving)
        .map(|l| l.text.as_str());
    assert!(
        matches!(shown, Some("127.91") | Some("127.92")),
        "expected ~127.91/127.92 annotation, got {shown:?}"
    );
}

#[when("Measure selects both curves")]
#[when("Measure selects the sloping and horizontal curves")]
fn measure_selects_both(world: &mut ApplicationWorld) {
    open_measure_and_select_both(world);
}

#[then("Angle is 30.00 deg")]
#[then("Measure reports Angle 30.00 deg")]
fn angle_is_30(world: &mut ApplicationWorld) {
    world.expect_measure("Angle 30.00 deg");
}

#[then("Angle is 120.00 deg")]
fn angle_is_120(world: &mut ApplicationWorld) {
    world.expect_measure("Angle 120.00 deg");
}

#[then("both selections are Curve and Angle is 120.00 deg")]
fn both_curve_and_120(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Selection 2: Curve");
    world.expect_measure("Angle 120.00 deg");
}

#[then("the sloping Curve Length is 45.000 mm")]
fn sloping_length_45(world: &mut ApplicationWorld) {
    world.expect_measure("Length 45.000 mm");
}

#[then("the horizontal Curve Length is 35.746 mm")]
fn horizontal_length_35_746(world: &mut ApplicationWorld) {
    world.expect_measure("Length 35.746 mm");
}

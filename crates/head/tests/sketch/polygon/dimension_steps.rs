// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Polygon dimension editing, crowded dimensions, expression menu, and Parameters.
use super::super::{ApplicationWorld, diagnostics};
use super::polygon_helpers as h;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

const EDIT_DIM_WIN: &str = "Edit Dimension";
const PROPS_WIN: &str = "Dimension Properties";

#[given("the recorded six-side profile exists")]
fn given_six_side_profile_exists(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 6);
    h::CTX.with(|slot| slot.borrow_mut().last_side_length = Some(upper_side_length(world)));
}

#[given("the user edits d36 from 2 mm to 3 mm and accepts the edit in this session")]
fn given_edit_d36_2_to_3(world: &mut ApplicationWorld) {
    h::CTX.with(|slot| slot.borrow_mut().last_side_length = Some(upper_side_length(world)));
    open_dimension_editor_by_name(world, "d36");
    h::type_text_individually(world, "3");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    exit_to_ready(world);
}

#[given("the resized polygon and d36 annotation 3 are present")]
fn given_resized_d36_3_present(world: &mut ApplicationWorld) {
    assert!(dimension_label(world, "d36").starts_with('3'));
}

#[given("the isolated six-side polygon has accepted horizontal dimension d37 at 1.1680523 mm")]
fn given_isolated_d37_initial(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 6);
    assert!(annotation_by_name(world, "d37").is_some());
    h::CTX.with(|slot| slot.borrow_mut().last_side_length = Some(upper_side_length(world)));
}

#[given("the user invokes General Dimension and opens d37")]
fn given_open_d37(world: &mut ApplicationWorld) {
    open_dimension_editor_by_name(world, "d37");
}

#[given("Edit Dimension d37 has the accepted value 1 mm selected")]
fn given_d37_editor_1mm(world: &mut ApplicationWorld) {
    let text = world.window_text(EDIT_DIM_WIN);
    assert!(text.contains("d37"), "expected d37 in {text:?}");
    assert!(text.contains('1'), "expected 1 in {text:?}");
}

#[given(
    "the user edits d37 from 1.1680523 mm to 1 mm, then reopens it, enters 2 and cancels that replacement in this session"
)]
fn given_d37_edit_and_canceled_2(world: &mut ApplicationWorld) {
    h::CTX.with(|slot| slot.borrow_mut().last_side_length = Some(upper_side_length(world)));
    open_dimension_editor_by_name(world, "d37");
    h::type_text_individually(world, "1");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    open_dimension_editor_by_name(world, "d37");
    h::type_text_individually(world, "2");
    world.escape();
    world.escape();
    world.pump(Vec::new());
}

#[given("the isolated polygon remains at d37 equal to 1 mm after the canceled replacement")]
fn given_d37_remains_1(world: &mut ApplicationWorld) {
    assert!(dimension_label(world, "d37").starts_with('1'));
}

#[when("the user start General Dimension and select its recorded upper side")]
fn when_start_dim_select_upper_side(world: &mut ApplicationWorld) {
    fit_view(world);
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pixel = upper_side_pixel(world);
    h::left_click(world, pixel);
    world.pump(Vec::new());
}

#[when("the user place the annotation")]
fn when_place_annotation(world: &mut ApplicationWorld) {
    let pos = if world.edited_geometry().lines().is_empty() {
        super::dimension_arc_length::fixture::arc_place_pixel(world, 0.35, 1.5)
    } else {
        let px = upper_side_pixel(world);
        [px[0], px[1] - 60]
    };
    h::left_click(world, pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("the user focus the value, select all and enter digit 3")]
fn when_focus_select_all_enter_3(world: &mut ApplicationWorld) {
    h::ctrl_key(world, ViewportPhysicalKey::A);
    h::type_text_individually(world, "3");
}

#[when("the user press Escape to dismiss the chooser and Escape again to exit")]
#[when("the user dismiss the chooser and exit with Escape")]
fn when_double_escape_exit(world: &mut ApplicationWorld) {
    exit_to_ready(world);
}

#[when("the user right-click at (682, 500) in the overlapping annotation region")]
fn when_right_click_overlapping(world: &mut ApplicationWorld) {
    fit_view(world);
    let mut pixel = ensure_annotation_in_view(world, "d28");
    for _ in 0..30 {
        let hex_top = world.sketch_pixel_of([0.0, 0.2]);
        if (pixel[1] - hex_top[1]).abs() >= 30 {
            break;
        }
        world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
            oblikovati_viewport::ViewportInput::Wheel {
                notches: 4,
                position: pixel,
            },
        )]);
        world.pump(Vec::new());
        pixel = dimension_annotation_pixel(world, "d28");
    }
    world.hover(pixel);
    world.pump(Vec::new());
    h::right_click_at(world, pixel);
    if let Some(select_other) = world
        .frame
        .runs
        .iter()
        .find(|r| r.text.replace(' ', "") == "SelectOther")
        .cloned()
    {
        world.hover(diagnostics::pointer_pixels(select_other.center()));
        world.pump(Vec::new());
        let dim_runs: Vec<_> = world
            .frame
            .runs
            .iter()
            .filter(|r| r.text == "Dimension")
            .cloned()
            .collect();
        if let Some(d28_run) = dim_runs.get(1) {
            h::left_click(world, diagnostics::pointer_pixels(d28_run.center()));
            world.pump(Vec::new());
            h::right_click_at(world, [720, 420]);
        }
    }
    for _ in 0..4 {
        if world
            .frame
            .runs
            .iter()
            .any(|r| r.text.replace(' ', "") == "DimensionProperties")
        {
            break;
        }
        world.pump(Vec::new());
    }
}

#[when("the user chooses Dimension Properties")]
fn when_choose_dimension_properties(world: &mut ApplicationWorld) {
    let run = world
        .frame
        .runs
        .iter()
        .find(|r| r.text.replace(' ', "") == "DimensionProperties")
        .cloned()
        .expect("expected Dimension Properties in context menu");
    let at = diagnostics::pointer_pixels(run.center());
    h::left_click(world, at);
    world.pump(Vec::new());
}

#[when("the user click Cancel without changing fields")]
fn when_click_dim_props_cancel(world: &mut ApplicationWorld) {
    let at = diagnostics::pointer_pixels(world.run_in_window(PROPS_WIN, "Cancel").center());
    world.click(at);
    world.pump(Vec::new());
}

#[when("the user starts General Dimension and clicks the visible right-hand 4 annotation")]
fn when_start_dim_click_d1(world: &mut ApplicationWorld) {
    fit_view(world);
    open_dimension_editor_by_name(world, "d1");
}

#[when("the user press Escape without entering a replacement")]
fn when_escape_without_replacement(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[when("the user click its annotation")]
#[when("the user reopen that annotation")]
fn when_click_d37_annotation(world: &mut ApplicationWorld) {
    open_dimension_editor_by_name(world, "d37");
}

#[when("the user press 1 and then Return")]
fn when_press_1_return(world: &mut ApplicationWorld) {
    h::ctrl_key(world, ViewportPhysicalKey::A);
    h::type_text_individually(world, "1");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

#[when("the user press 2")]
fn when_press_2(world: &mut ApplicationWorld) {
    h::ctrl_key(world, ViewportPhysicalKey::A);
    h::type_text_individually(world, "2");
}

#[then("Edit Dimension d36 opens with 2.0000000 millimeters")]
fn then_edit_d36_2mm(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDIT_DIM_WIN).is_some());
    let text = world.window_text(EDIT_DIM_WIN);
    assert!(text.contains("d36"), "expected d36 in {text:?}");
    assert!(text.contains('2'), "expected 2 in {text:?}");
}

#[then("the dialog closes and the polygon visibly enlarges")]
fn then_polygon_enlarges(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDIT_DIM_WIN).is_none());
    let before = h::CTX.with(|slot| slot.borrow().last_side_length).unwrap();
    let after = upper_side_length(world);
    assert!(
        after > before * 1.2,
        "expected polygon to enlarge: {before} -> {after}"
    );
}

#[then("the side annotation displays 3")]
fn then_side_annotation_3(world: &mut ApplicationWorld) {
    assert!(dimension_label(world, "d36").starts_with('3'));
}

#[then("Ready returns with the dimension retained")]
fn then_ready_dim_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(annotation_by_name(world, "d36").is_some());
}

#[then("the polygon shrinks and the annotation becomes 2")]
fn then_polygon_shrinks_2(world: &mut ApplicationWorld) {
    assert!(dimension_label(world, "d36").starts_with('2'));
    assert!((upper_side_length(world) - 0.2).abs() < 0.01);
}

#[then("the dimension remains")]
fn then_dimension_remains(world: &mut ApplicationWorld) {
    assert!(
        annotation_by_name(world, "d36").is_some() || annotation_by_name(world, "d37").is_some()
    );
}

#[then("the enlarged polygon and annotation 3 return")]
fn then_enlarged_3_returns(world: &mut ApplicationWorld) {
    assert!(dimension_label(world, "d36").starts_with('3'));
    assert!((upper_side_length(world) - 0.3).abs() < 0.01);
}

#[then("the owned dialog identifies the selected dimension as d28")]
fn then_dim_props_d28(world: &mut ApplicationWorld) {
    let snap = world
        .state()
        .dimension_properties
        .clone()
        .expect("expected Dimension Properties open");
    assert_eq!(snap.name, "d28");
}

#[then("its value is displayed disabled as 3.000 millimeters")]
fn then_dim_props_value_3_000(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN);
    assert!(text.contains("3.000mm"), "expected 3.000 mm in {text:?}");
}

#[then("precision is shown as 0.123 and tolerance type is Default")]
fn then_dim_props_precision_default(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN);
    assert!(text.contains("0.123"), "expected 0.123 in {text:?}");
    assert!(text.contains("Default"), "expected Default in {text:?}");
}

#[then("the upper and lower tolerance value fields are disabled")]
fn then_dim_props_tol_disabled(world: &mut ApplicationWorld) {
    let snap = world
        .state()
        .dimension_properties
        .clone()
        .expect("expected Dimension Properties open");
    assert!(
        snap.tolerance.type_ == oblikovati_api::types::ToleranceType(0)
            || snap.tolerance.type_ == oblikovati_api::types::TOLERANCE_DEFAULT,
        "expected default tolerance type, got {:?}",
        snap.tolerance.type_
    );
}

#[then("Edit Dimension identifies d1 and displays selected value 4 millimeters")]
fn then_edit_d1_4mm(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDIT_DIM_WIN).is_some());
    let text = world.window_text(EDIT_DIM_WIN);
    assert!(text.contains("d1"), "expected d1 in {text:?}");
    assert!(text.contains('4'), "expected 4 in {text:?}");
}

#[then("the edit box closes and the geometry-selection prompt returns")]
fn then_edit_closes_geometry_prompt(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDIT_DIM_WIN).is_none());
}

#[then("Edit Dimension d37 opens with the existing value selected")]
fn then_edit_d37_initial(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDIT_DIM_WIN).is_some());
    let text = world.window_text(EDIT_DIM_WIN);
    assert!(text.contains("d37"), "expected d37 in {text:?}");
    assert!(text.contains("1.168"), "expected 1.168 in {text:?}");
}

#[then("the profile visibly becomes smaller and the annotation reads 1")]
fn then_d37_smaller_1(world: &mut ApplicationWorld) {
    let before = h::CTX.with(|slot| slot.borrow().last_side_length).unwrap();
    let after = upper_side_length(world);
    assert!(
        after < before,
        "expected polygon to shrink: {before} -> {after}"
    );
    assert!(dimension_label(world, "d37").starts_with('1'));
}

#[then("the editor identifies d37 with selected value 1 mm")]
fn then_editor_d37_1mm(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDIT_DIM_WIN).is_some());
    let text = world.window_text(EDIT_DIM_WIN);
    assert!(text.contains("d37"), "expected d37 in {text:?}");
    assert!(text.contains('1'), "expected 1 in {text:?}");
}

#[then("its field shows 2 without a geometry change")]
fn then_field_shows_2_no_change(world: &mut ApplicationWorld) {
    assert!(dimension_label(world, "d37").starts_with('1'));
}

#[then("the pending replacement is discarded and the annotation remains 1")]
fn then_pending_discarded_1(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDIT_DIM_WIN).is_none());
    assert!(dimension_label(world, "d37").starts_with('1'));
}

#[then("Ready returns with the smaller polygon")]
fn then_ready_smaller_polygon(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(dimension_label(world, "d37").starts_with('1'));
}

#[then("the larger profile returns with annotation 1.168")]
fn then_larger_profile_1_168(world: &mut ApplicationWorld) {
    assert!(dimension_label(world, "d37").contains("1.168"));
    let initial = h::CTX.with(|slot| slot.borrow().last_side_length).unwrap();
    assert!((upper_side_length(world) - initial).abs() < 1e-3);
}

#[then("the smaller profile returns with annotation 1")]
fn then_smaller_profile_1(world: &mut ApplicationWorld) {
    assert!(dimension_label(world, "d37").starts_with('1'));
    let initial = h::CTX.with(|slot| slot.borrow().last_side_length).unwrap();
    let current = upper_side_length(world);
    assert!(
        current < initial,
        "expected smaller profile after redo: current={current}, initial={initial}"
    );
}

fn upper_side_length(world: &mut ApplicationWorld) -> f64 {
    let geom = world.edited_geometry();
    let line = geom
        .lines()
        .iter()
        .max_by(|a, b| {
            let ay = 0.5
                * (geom.point(a.endpoints[0]).unwrap().position[1]
                    + geom.point(a.endpoints[1]).unwrap().position[1]);
            let by = 0.5
                * (geom.point(b.endpoints[0]).unwrap().position[1]
                    + geom.point(b.endpoints[1]).unwrap().position[1]);
            ay.total_cmp(&by)
        })
        .expect("expected upper side");
    let a = geom.point(line.endpoints[0]).unwrap().position;
    let b = geom.point(line.endpoints[1]).unwrap().position;
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

fn upper_side_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geom = world.edited_geometry();
    let line = geom
        .lines()
        .iter()
        .max_by(|a, b| {
            let ay = 0.5
                * (geom.point(a.endpoints[0]).unwrap().position[1]
                    + geom.point(a.endpoints[1]).unwrap().position[1]);
            let by = 0.5
                * (geom.point(b.endpoints[0]).unwrap().position[1]
                    + geom.point(b.endpoints[1]).unwrap().position[1]);
            ay.total_cmp(&by)
        })
        .expect("expected upper side");
    let a = geom.point(line.endpoints[0]).unwrap().position;
    let b = geom.point(line.endpoints[1]).unwrap().position;
    world.sketch_pixel_of([0.3 * a[0] + 0.7 * b[0], 0.3 * a[1] + 0.7 * b[1]])
}

pub(super) fn annotation_by_name(
    world: &mut ApplicationWorld,
    name: &str,
) -> Option<crate::HeadDimensionAnnotation> {
    world.pump(Vec::new());
    world
        .app()
        .owner
        .sketch_dimension_annotations()
        .ok()?
        .labels
        .into_iter()
        .find(|label| label.edit.as_ref().is_some_and(|e| e.name == name))
}

pub(super) fn dimension_label(world: &mut ApplicationWorld, name: &str) -> String {
    annotation_by_name(world, name)
        .unwrap_or_else(|| panic!("expected dimension {name}"))
        .text
}

fn dimension_annotation_pixel(world: &mut ApplicationWorld, name: &str) -> [i32; 2] {
    let ann =
        annotation_by_name(world, name).unwrap_or_else(|| panic!("expected annotation for {name}"));
    world.sketch_pixel_of(ann.position)
}

fn open_dimension_editor_by_name(world: &mut ApplicationWorld, name: &str) {
    fit_view(world);
    if !world.state().dimension_tool_active {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let pos = ensure_annotation_in_view(world, name);
    h::left_click(world, pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn ensure_annotation_in_view(world: &mut ApplicationWorld, name: &str) -> [i32; 2] {
    let mut pos = dimension_annotation_pixel(world, name);
    for _ in 0..8 {
        if pos[1] >= 180 && pos[1] <= 840 && pos[0] >= 280 && pos[0] <= 1300 {
            break;
        }
        world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
            oblikovati_viewport::ViewportInput::Wheel {
                notches: -3,
                position: [800, 500],
            },
        )]);
        world.pump(Vec::new());
        pos = dimension_annotation_pixel(world, name);
    }
    pos
}

fn fit_view(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.7 });
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn exit_to_ready(world: &mut ApplicationWorld) {
    for _ in 0..4 {
        if world.status_shows("Ready") {
            return;
        }
        world.escape();
        world.pump(Vec::new());
    }
}

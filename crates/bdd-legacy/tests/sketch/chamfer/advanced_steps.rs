// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `sketch/chamfer` scenarios: chamfer-10, 11, 12, 13, 14, 15.
use super::super::{ApplicationWorld, diagnostics};
use super::chamfer_helpers::{
    CHAMFER_WIN, CornerPos, EdgeSide, annotations, chamfer_status, click_chamfer_button,
    click_corner, click_edge, diagonals, fit_view, hover, left_click, open_chamfer,
    open_param_editor, param_expression, redo, replace_chamfer_field, undo,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("Chamfer is open with distance 1 mm and the upper-left option unhighlighted")]
fn given_chamfer_1mm_dims_off(world: &mut ApplicationWorld) {
    open_chamfer(world);
    click_chamfer_button(world, "Equal Distance");
    replace_chamfer_field(world, "Distance", "1 mm");
    if chamfer_status(world).create_dimensions {
        click_chamfer_button(world, "Dimensions");
    }
    assert!(!chamfer_status(world).create_dimensions);
}

#[when("the user select the left edge followed by the bottom edge")]
fn when_select_left_then_bottom(world: &mut ApplicationWorld) {
    click_edge(world, EdgeSide::Left);
    click_edge(world, EdgeSide::Bottom);
}

#[then("the lower-left corner is replaced by a diagonal without visible new distance annotations")]
fn then_lower_left_diagonal_no_annotations(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 1);
    assert!(annotations(world).is_empty(), "expected no new annotations");
}

#[when(
    "the user highlight the upper-left option and select the left edge followed by the top edge"
)]
fn when_enable_dims_select_left_top(world: &mut ApplicationWorld) {
    if !chamfer_status(world).create_dimensions {
        click_chamfer_button(world, "Dimensions");
    }
    assert!(chamfer_status(world).create_dimensions);
    click_edge(world, EdgeSide::Left);
    click_edge(world, EdgeSide::Top);
}

#[then("another diagonal is created with distance annotations including fx:1")]
fn then_second_diagonal_with_fx1(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 2);
    world.expect_annotation("fx:1");
}

#[then("the first diagonal remains")]
fn then_first_diagonal_remains(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 2);
}

#[then("both diagonals remain and the dialog closes")]
fn then_both_diagonals_remain_dialog_closes(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CHAMFER_WIN).is_none());
    assert_eq!(diagonals(world).len(), 2);
}

#[given("the upper-left diagonal has a dimension d54 with expression d53 and value 1 mm")]
fn given_d54_expr_d53(world: &mut ApplicationWorld) {
    assert_eq!(param_expression(world, "d54"), "d53");
    world.expect_annotation("fx:1");
}

#[when("the user invoke Dimension and click fx:1")]
fn when_invoke_dim_click_fx1(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    world.open_dimension_label("fx:1");
}

#[then("Edit Dimension identifies d54 with expression d53")]
fn then_edit_dim_d54_d53(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(text.contains("d54"), "expected d54 in {text:?}");
    assert!(text.contains("d53"), "expected d53 in {text:?}");
}

#[when("the user replace that expression with 2 and press Return")]
fn when_replace_expr_with_2_return(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.type_text("2");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.opened_value = Some("2".into());
}

#[then("the upper endpoint of the diagonal shifts to the right and the annotation shows 2")]
fn then_upper_endpoint_shifts_right_shows_2(world: &mut ApplicationWorld) {
    let diags = diagonals(world);
    assert_eq!(diags.len(), 1);
    let (a, b, _) = diags[0];
    let upper_x = if a[1] > b[1] { a[0] } else { b[0] };
    assert!(
        (upper_x - 0.2).abs() < 1e-3,
        "expected upper endpoint X=0.2 cm (2 mm), got {upper_x}"
    );
    world.expect_annotation("2");
}

#[then("Edit Dimension shows d54 with value 2 mm")]
fn then_edit_dim_d54_2mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(text.contains("d54"), "expected d54 in {text:?}");
    assert!(
        text.contains("2mm") || text.contains("2"),
        "expected 2 mm in {text:?}"
    );
}

#[when("the user press Escape to close the editor and Escape to exit Dimension")]
fn when_escape_editor_and_dimension(world: &mut ApplicationWorld) {
    world.escape();
    world.escape();
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
}

#[then("the edited Chamfer remains")]
fn then_edited_chamfer_remains(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 1);
    world.expect_annotation("2");
}

#[when("the user enter 20 and select the right edge followed by the bottom edge")]
fn when_enter_20_select_right_bottom(world: &mut ApplicationWorld) {
    replace_chamfer_field(world, "Distance", "20");
    click_edge(world, EdgeSide::Right);
    click_edge(world, EdgeSide::Bottom);
}

#[then("extended geometry and 20 annotations appear without a warning")]
fn then_extended_geometry_and_20_annotations(world: &mut ApplicationWorld) {
    assert!(chamfer_status(world).warning.is_none());
    let diags = diagonals(world);
    assert_eq!(diags.len(), 1);
    assert!(
        diags[0].2 > 2.5,
        "expected extended diagonal > 25 mm, got {}",
        diags[0].2
    );
    world.expect_annotation("20");
}

#[when("the user close the dialog and zoom out")]
fn when_close_dialog_and_zoom_out(world: &mut ApplicationWorld) {
    click_chamfer_button(world, "OK");
    assert!(diagnostics::window_geometry(CHAMFER_WIN).is_none());
    fit_view(world, 0.8);
}

#[then("the long diagonal and extended source segments are visible")]
fn then_long_diagonal_visible(world: &mut ApplicationWorld) {
    let diags = diagonals(world);
    assert_eq!(diags.len(), 1);
    assert!(diags[0].2 > 2.5);
}

#[when("the user undo and then redo the operation")]
fn when_undo_then_redo(world: &mut ApplicationWorld) {
    undo(world);
    assert!(
        diagonals(world).is_empty(),
        "expected original small corner on undo"
    );
    redo(world);
}

#[then("the small corner and extended result appear respectively")]
fn then_extended_result_restored(world: &mut ApplicationWorld) {
    let diags = diagonals(world);
    assert_eq!(diags.len(), 1);
    assert!(diags[0].2 > 2.5);
}

#[given(regex = r"^the user creates a single-distance ([0-9]+) mm chamfer and undoes it$")]
fn given_create_and_undo_single_chamfer(world: &mut ApplicationWorld, dist: String) {
    open_chamfer(world);
    click_chamfer_button(world, "Equal Distance");
    replace_chamfer_field(world, "Distance", &format!("{dist} mm"));
    click_edge(world, EdgeSide::Top);
    click_edge(world, EdgeSide::Left);
    assert_eq!(diagonals(world).len(), 1);
    click_chamfer_button(world, "OK");
    undo(world);
    assert!(diagonals(world).is_empty());
}

#[given("Chamfer is reopened in the same session")]
fn given_chamfer_reopened(world: &mut ApplicationWorld) {
    open_chamfer(world);
}

#[when("the user open the distance dropdown")]
fn when_open_distance_dropdown(world: &mut ApplicationWorld) {
    click_chamfer_button(world, "v");
}

#[then("it contains Parameters and recent values 20, 1, and 2 mm")]
fn then_dropdown_has_params_and_recent(world: &mut ApplicationWorld) {
    let recent = chamfer_status(world).recent_distances;
    assert_eq!(recent.first().map(String::as_str), Some("20 mm"));
    assert_eq!(recent.get(1).map(String::as_str), Some("1 mm"));
    assert_eq!(recent.get(2).map(String::as_str), Some("2 mm"));
    assert!(
        world.frame.runs.iter().any(|r| r.text == "Parameters"),
        "expected Parameters item in distance dropdown"
    );
}

#[when("the user choose Parameters")]
fn when_choose_parameters(world: &mut ApplicationWorld) {
    let run = world
        .frame
        .runs
        .iter()
        .rfind(|r| r.text == "Parameters")
        .expect("Parameters menu item")
        .clone();
    left_click(world, diagnostics::pointer_pixels(run.center()));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Parameters window opens")]
fn then_parameters_window_opens(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Parameters").is_some(),
        "expected Parameters window to open"
    );
}

#[when("the user click Done without editing a parameter")]
fn when_click_done_parameters(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Parameters", "Done").center();
    left_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

#[then("the user return to Chamfer with distance 20")]
fn then_return_chamfer_distance_20(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Parameters").is_none());
    assert!(diagnostics::window_geometry(CHAMFER_WIN).is_some());
    assert!(chamfer_status(world).distance.contains("20"));
}

#[when("the user reopen the dropdown and select 1")]
fn when_reopen_dropdown_select_1(world: &mut ApplicationWorld) {
    click_chamfer_button(world, "v");
    let run = world
        .frame
        .runs
        .iter()
        .rfind(|r| r.text == "1mm" || r.text == "1")
        .expect("1 mm recent item")
        .clone();
    left_click(world, diagnostics::pointer_pixels(run.center()));
    world.pump(Vec::new());
}

#[then("the distance field contains 1")]
fn then_distance_field_contains_1(world: &mut ApplicationWorld) {
    assert!(chamfer_status(world).distance.contains("1"));
}

#[then("Chamfer closes without new geometry")]
fn then_chamfer_closes_no_geometry(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CHAMFER_WIN).is_none());
    assert!(diagonals(world).is_empty());
}

#[given("Chamfer is open with distance 1 mm and the lower-left control off")]
fn given_chamfer_1mm_link_off(world: &mut ApplicationWorld) {
    open_chamfer(world);
    click_chamfer_button(world, "Equal Distance");
    replace_chamfer_field(world, "Distance", "1 mm");
    if !chamfer_status(world).create_dimensions {
        click_chamfer_button(world, "Dimensions");
    }
    if chamfer_status(world).equal_distance_link {
        click_chamfer_button(world, "Equal");
    }
}

#[when("the user click its two upper corner points in one invocation")]
fn when_click_two_upper_corners(world: &mut ApplicationWorld) {
    click_corner(world, CornerPos::UpperLeft);
    click_corner(world, CornerPos::UpperRight);
}

#[then("both corners are replaced by annotated diagonals")]
fn then_both_upper_corners_replaced(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 2);
    assert!(annotations(world).len() >= 4);
}

#[when("the user close Chamfer and edit right driver d57 to 2")]
fn when_close_chamfer_edit_d57_to_2(world: &mut ApplicationWorld) {
    click_chamfer_button(world, "OK");
    open_param_editor(world, "d57");
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.type_text("2");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("only the right diagonal enlarges")]
fn then_only_right_diagonal_enlarges(world: &mut ApplicationWorld) {
    let mut diags = diagonals(world);
    assert_eq!(diags.len(), 2);
    diags.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let left_len = diags[0].2;
    let right_len = diags[1].2;
    assert!(
        (left_len - 0.1 * 2.0_f64.sqrt()).abs() < 1e-3,
        "expected left diagonal ~1.414 mm, got {left_len}"
    );
    assert!(
        (right_len - 0.2 * 2.0_f64.sqrt()).abs() < 1e-3,
        "expected right diagonal ~2.828 mm, got {right_len}"
    );
}

#[when("the user inspect left driver d55")]
fn when_inspect_d55(world: &mut ApplicationWorld) {
    open_param_editor(world, "d55");
}

#[then("its editor shows 1 mm")]
fn then_editor_shows_1mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("1mm") || text.contains("1"),
        "expected 1 mm in {text:?}"
    );
    world.escape();
}

#[given("Chamfer is open with distance 1 mm")]
fn given_chamfer_1mm(world: &mut ApplicationWorld) {
    open_chamfer(world);
    click_chamfer_button(world, "Equal Distance");
    replace_chamfer_field(world, "Distance", "1 mm");
    if !chamfer_status(world).create_dimensions {
        click_chamfer_button(world, "Dimensions");
    }
}

#[when("the user enable the lower-left control and click both lower corner points")]
fn when_enable_link_click_lower_corners(world: &mut ApplicationWorld) {
    if !chamfer_status(world).equal_distance_link {
        click_chamfer_button(world, "Equal");
    }
    assert!(chamfer_status(world).equal_distance_link);
    click_corner(world, CornerPos::LowerLeft);
    click_corner(world, CornerPos::LowerRight);
}

#[then("both lower chamfers appear")]
fn then_both_lower_chamfers_appear(world: &mut ApplicationWorld) {
    assert_eq!(diagonals(world).len(), 2);
    click_chamfer_button(world, "OK");
}

#[when("the user inspect the lower-right dimensions")]
fn when_inspect_lower_right_dims(world: &mut ApplicationWorld) {
    let _ = annotations(world);
}

#[then("d62 contains expression d61 and d61 contains expression d59")]
fn then_d62_d61_d59_chain(world: &mut ApplicationWorld) {
    assert_eq!(param_expression(world, "d62"), "d61");
    assert_eq!(param_expression(world, "d61"), "d59");
}

#[when("the user select the separate lower-left annotation confirmed as d59")]
fn when_select_d59(world: &mut ApplicationWorld) {
    open_param_editor(world, "d59");
    let text = world.window_text("Edit Dimension");
    assert!(text.contains("d59"), "expected d59 in {text:?}");
}

#[when("the user replace 1 mm with 2 and accept")]
fn when_replace_1mm_with_2_accept(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.type_text("2");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("both lower chamfers enlarge and dependent annotations show fx:2")]
fn then_both_lower_enlarge_fx2(world: &mut ApplicationWorld) {
    let sketch = super::chamfer_helpers::active_sketch(world);
    let created: Vec<f64> = sketch
        .lines()
        .iter()
        .filter(|l| l.id.0 > 9)
        .map(|l| {
            let a = sketch.point(l.endpoints[0]).expect("p0").position;
            let b = sketch.point(l.endpoints[1]).expect("p1").position;
            (b[0] - a[0]).hypot(b[1] - a[1])
        })
        .collect();
    assert_eq!(created.len(), 2);
    for len in created {
        assert!(
            len > 0.22,
            "expected enlarged diagonal (> 2.2 mm, up from 1.414 mm), got {len}"
        );
    }
    world.expect_annotation("fx:2");
    let _ = hover;
}

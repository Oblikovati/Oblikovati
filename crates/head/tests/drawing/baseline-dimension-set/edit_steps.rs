// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber steps for Baseline Dimension Set editing: Make Origin, Options, Precision, and Format Text.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::DrawingToleranceMethod;

#[given("the user edits one set member, selects Reference on Precision and Tolerance and accepts")]
fn given_edit_one_member_reference(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    right_click_sheet_mm(world, dims[0].text_position_mm);
    click_text_wayland(world, "Edit");
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_label_in_window(world, EDIT_DIM_WIN, "Precision and Tolerance");
    world.pump(Vec::new());
    click_combo_beside_label(world, EDIT_DIM_WIN, "Tolerance Method", "Reference");
    click_label_in_window(world, EDIT_DIM_WIN, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("one member is displayed as a reference dimension")]
fn given_one_member_reference(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    assert!(
        dims.iter()
            .any(|d| d.tolerance_method == DrawingToleranceMethod::Reference),
        "expected a reference dimension member"
    );
}

#[when("I right-click that member and choose Make Origin")]
fn when_right_click_make_origin(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    let ref_dim = dims
        .iter()
        .find(|d| d.tolerance_method == DrawingToleranceMethod::Reference)
        .expect("reference member");
    // Record summed Y text positions (scaled x100) to verify layout change after Make Origin.
    let layout_sig: usize = dims
        .iter()
        .map(|d| (d.text_position_mm[1].abs() * 100.0) as usize)
        .sum();
    world.observed_counts.push(layout_sig);
    right_click_sheet_mm(world, ref_dim.text_position_mm);
    click_text_wayland(world, "Make Origin");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the set dimensions recalculate and their layout changes")]
fn then_set_recalculates_layout_changes(world: &mut ApplicationWorld) {
    let before_sig = world.observed_counts.last().copied().unwrap_or(0);
    let dims = set_dimensions(world);
    let after_sig: usize = dims
        .iter()
        .map(|d| (d.text_position_mm[1].abs() * 100.0) as usize)
        .sum();
    assert_ne!(
        before_sig, after_sig,
        "expected Make Origin to recalculate and change dimension layout"
    );
}

#[then("the reference member remains parenthesized")]
fn then_reference_remains_parenthesized(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let dims = set_dimensions(world);
    let ref_dim = dims
        .iter()
        .find(|d| d.tolerance_method == DrawingToleranceMethod::Reference)
        .expect("reference member");
    let style = doc.resolve_dimension_style(ref_dim.style_name.as_deref());
    let text = ref_dim.format(&style).primary_text;
    assert!(
        text.starts_with('(') && text.ends_with(')'),
        "expected reference member to remain parenthesized, got {text:?}"
    );
    world.expect_text(&text);
}

#[then("no separate origin-selection prompt is shown")]
fn then_no_origin_selection_prompt(world: &mut ApplicationWorld) {
    assert!(
        !status_contains(world, "origin") && !status_contains(world, "Select"),
        "expected no separate origin-selection prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[given("the user enables Arrowheads Inside for the set if it is not already enabled")]
#[given("a placed baseline dimension set has both arrowheads inside")]
fn given_set_arrowheads_inside(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    assert!(
        dims.iter()
            .all(|d| d.first_arrowhead_inside && d.second_arrowhead_inside),
        "expected baseline set arrowheads inside"
    );
}

#[when("I open its context menu and expand Options")]
#[when("I reopen Options")]
fn when_open_set_context_menu_options(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    right_click_sheet_mm(world, dims[0].text_position_mm);
    hover_label(world, "Options");
}

#[then("Arrowheads Inside, 1st Arrowhead Inside and 2nd Arrowhead Inside are unchecked")]
fn then_arrowheads_options_unchecked(world: &mut ApplicationWorld) {
    for label in [
        "Arrowheads Inside",
        "1st Arrowhead Inside",
        "2nd Arrowhead Inside",
    ] {
        world.expect_text(label);
    }
    let dims = set_dimensions(world);
    assert!(
        dims.iter()
            .all(|d| !d.first_arrowhead_inside && !d.second_arrowhead_inside),
        "expected all set members to have arrowheads outside"
    );
}

#[given(
    "the user places a separate general dimension outside the set with a nonzero decimal precision"
)]
fn given_place_standalone_dim(world: &mut ApplicationWorld) {
    place_standalone_general_dimension(world);
}

#[given("a placed baseline dimension set displays decimal values")]
fn given_set_displays_decimal_values(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    for dim in set_dimensions(world) {
        let style = doc.resolve_dimension_style(dim.style_name.as_deref());
        assert!(dim.effective_precision(&style) > 0);
    }
}

#[when("I choose zero decimal places from the set context menu Precision submenu")]
fn when_choose_zero_precision_on_set(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    right_click_sheet_mm(world, dims[0].text_position_mm);
    hover_label(world, "Precision");
    click_text_wayland(world, "0");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("all visible members of the set display zero decimal places")]
fn then_all_set_members_zero_decimals(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    for dim in set_dimensions(world) {
        let style = doc.resolve_dimension_style(dim.style_name.as_deref());
        assert_eq!(dim.effective_precision(&style), 0);
        let text = dim.format(&style).primary_text;
        assert!(!text.contains('.'), "expected zero decimals, got {text:?}");
        world.expect_text(&text);
    }
}

#[then("dimensions outside the set keep their previous precision")]
fn then_outside_dims_keep_precision(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let outside: Vec<_> = active_dimensions(world)
        .into_iter()
        .filter(|d| d.baseline_set_id.is_none())
        .collect();
    assert!(
        !outside.is_empty(),
        "expected standalone dimension outside set"
    );
    for dim in outside {
        let style = doc.resolve_dimension_style(dim.style_name.as_deref());
        assert!(dim.effective_precision(&style) > 0);
    }
}

#[given(
    "the user starts Baseline Set, selects the block left vertical edge as the baseline and selects the right vertical edge and the cylindrical circular edge"
)]
fn given_select_left_right_and_circle(world: &mut ApplicationWorld) {
    start_baseline_set(world);
    let view = first_view_name(world);
    let verts = find_vertical_edges_sorted_mm(world, &view);
    let circles = find_circular_edges_sorted_mm(world, &view);
    click_sheet_mm(world, verts[0]);
    click_sheet_mm(world, *verts.last().expect("right vertical edge"));
    click_sheet_mm(world, circles[0]);
}

#[given(
    "the user chooses Continue, places the horizontal dimension set below the view and ends the command"
)]
fn given_continue_place_below_view(world: &mut ApplicationWorld) {
    right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let view = first_view_name(world);
    let proj = active_projection(world);
    let [bmin, bmax] = proj
        .view_bounds_mm
        .get(&view)
        .copied()
        .expect("view bounds");
    click_sheet_mm(world, [0.5 * (bmin[0] + bmax[0]), bmin[1] - 20.0]);
    press_escape(world);
}

#[given("one member displays the measured value 28")]
fn given_one_member_displays_28(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    assert!(
        dims.iter().any(|d| (d.model_value_mm - 28.0).abs() < 0.05),
        "expected a member with measured value 28, got {:?}",
        dims.iter().map(|d| d.model_value_mm).collect::<Vec<_>>()
    );
}

#[when("I right-click that member and choose Text")]
fn when_right_click_28_and_choose_text(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    let dim_28 = dims
        .iter()
        .find(|d| (d.model_value_mm - 28.0).abs() < 0.05)
        .expect("28 mm member");
    right_click_sheet_mm(world, dim_28.text_position_mm);
    click_text_wayland(world, "Text");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Format Text dialog opens with a dimension-value placeholder")]
fn then_format_text_opens_with_placeholder(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(FORMAT_TEXT_WIN).is_some(),
        "expected Format Text dialog to open"
    );
    assert!(
        world.window_text(FORMAT_TEXT_WIN).contains("<<>>"),
        "expected <<>> placeholder in Format Text, got {:?}",
        world.window_text(FORMAT_TEXT_WIN)
    );
}

#[when("I add \" TYP\" after the placeholder and choose OK")]
fn when_add_typ_suffix_and_ok(world: &mut ApplicationWorld) {
    let (pos, size) = window_geometry(FORMAT_TEXT_WIN).expect("Format Text window");
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| {
            r.text.contains("<<>>")
                && (0..2).all(|a| r.center()[a] >= pos[a] && r.center()[a] < max[a])
        })
        .expect("<<>> run in Format Text");
    // Click right of <<>> so the caret lands after the placeholder.
    let after_placeholder = pointer_pixels([run.maximum[0] + 8.0, run.center()[1]]);
    click_wayland(world, after_placeholder);
    world.pump(Vec::new());
    type_text(world, " TYP");
    world.pump(Vec::new());
    click_label_in_window(world, FORMAT_TEXT_WIN, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the edited member displays \"28 TYP\"")]
fn then_edited_member_displays_28_typ(world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_none());
    let (_, doc) = active_drawing(world);
    let dims = set_dimensions(world);
    let dim_28 = dims
        .iter()
        .find(|d| (d.model_value_mm - 28.0).abs() < 0.05)
        .expect("28 mm member");
    assert_eq!(dim_28.text_template, "<<>> TYP");
    let style = doc.resolve_dimension_style(dim_28.style_name.as_deref());
    let rendered = dim_28.format(&style).primary_text;
    assert!(
        rendered == "28 TYP" || rendered == "28.00 TYP",
        "expected edited member to display 28 TYP, got {rendered:?}"
    );
    world.expect_text(&rendered);
}

#[then("the other visible members do not receive the suffix")]
fn then_other_members_no_suffix(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let dims = set_dimensions(world);
    let others: Vec<_> = dims
        .iter()
        .filter(|d| (d.model_value_mm - 28.0).abs() >= 0.05)
        .collect();
    assert!(!others.is_empty(), "expected other baseline set members");
    for dim in others {
        let style = doc.resolve_dimension_style(dim.style_name.as_deref());
        let rendered = dim.format(&style).primary_text;
        assert!(
            !rendered.contains("TYP"),
            "expected other member {} not to receive TYP suffix, got {rendered:?}",
            dim.name
        );
    }
}

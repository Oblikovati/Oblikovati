// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/geometry-properties`: scenarios 01–05 (selectors, color dialog, color/pattern/weight + undo).
use super::super::{ApplicationWorld, diagnostics};
use cucumber::{given, then, when};
use oblikovati_api::types::OVERRIDE_COLOR_SOURCE;

#[path = "color_steps.rs"]
mod color_steps;
#[path = "helpers.rs"]
mod helpers;

use helpers::*;

#[given("`fixtures/cad/geometry-properties/start.opd` is open with Sketch1 being edited")]
fn open_geometry_properties_start(world: &mut ApplicationWorld) {
    open_start_fixture(world);
}

// Scenario 01
#[when("the user expand Format and open the first Default selector")]
fn expand_format_and_open_first_selector(world: &mut ApplicationWorld) {
    open_format_selector(world, 0);
}

#[then("a scrollable list shows line-pattern names and samples")]
fn scrollable_line_pattern_list(world: &mut ApplicationWorld) {
    world.expect_text("Continuous");
    world.expect_text("Dashed");
}

#[when("the user press Escape and open the bottom Default selector")]
fn escape_and_open_bottom_selector(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    open_format_selector(world, 2);
}

#[then("a scrollable list shows line weights in millimeters")]
fn scrollable_line_weight_list(world: &mut ApplicationWorld) {
    world.expect_text("0.13 mm");
    world.expect_text("0.61 mm");
}

#[then("the selector still displays Default")]
fn selector_still_displays_default(world: &mut ApplicationWorld) {
    let texts = format_selector_texts(world);
    assert_eq!(
        texts[2], "Default",
        "expected bottom selector to stay Default"
    );
}

// Scenario 02
#[when("the user expand Format and open the color selector")]
fn expand_format_and_open_color_selector(world: &mut ApplicationWorld) {
    open_format_selector(world, 1);
}

#[when("the user choose Select")]
fn choose_select_from_color_selector(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Constraint Inference Scope").is_some() {
        let point = world
            .run_in_window("Constraint Inference Scope", "Select")
            .center();
        world.click(diagnostics::pointer_pixels(point));
        world.pump(Vec::new());
        return;
    }
    click_combo_item(world, "Select");
    world.pump(Vec::new());
}

#[then("the owned Color dialog shows basic and custom color palettes")]
fn color_dialog_shows_palettes(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(COLOR_WINDOW).is_some(),
        "expected Color dialog to open"
    );
    let text = world.window_text(COLOR_WINDOW);
    assert!(
        text.contains("Basiccolors"),
        "expected Basic colors in {text:?}"
    );
    assert!(
        text.contains("Customcolors"),
        "expected Custom colors in {text:?}"
    );
}

#[when("the user click Define Custom Colors")]
fn click_define_custom_colors(world: &mut ApplicationWorld) {
    click_color_dialog_button(world, "Define Custom Colors");
    world.pump(Vec::new());
}

#[then("the dialog expands to show the spectrum and HSL and RGB fields")]
fn dialog_expands_spectrum_hsl_rgb(world: &mut ApplicationWorld) {
    let (_, size) = diagnostics::window_geometry(COLOR_WINDOW).expect("expected Color dialog");
    assert!(
        size[0] > 500.,
        "expected expanded Color dialog, width={}",
        size[0]
    );
    let text = world.window_text(COLOR_WINDOW);
    for label in [
        "Hue",
        "Saturation",
        "Luminance",
        "Red",
        "Green",
        "Blue",
        "Preview",
    ] {
        assert!(text.contains(label), "expected {label} in {text:?}");
    }
}

#[then("the Color dialog closes without accepting a color")]
fn color_dialog_closes_without_accepting(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(COLOR_WINDOW).is_none(),
        "expected Color dialog to close"
    );
    assert!(
        world.edited_geometry().entity_format_overrides().is_empty(),
        "expected no color override accepted"
    );
}

// Scenario 03
#[when("the user select the top edge of the first rectangle away from constraint glyphs")]
#[when("the user select the top edge of the first rectangle")]
fn select_first_rect_top_edge(world: &mut ApplicationWorld) {
    let top = first_rect_top_edge(world);
    select_line_away_from_glyphs(world, top);
}

#[when("the user expand Format and choose Red from the color selector")]
fn expand_format_and_choose_red(world: &mut ApplicationWorld) {
    open_format_selector(world, 1);
    click_combo_item(world, "Red");
    world.pump(Vec::new());
}

#[when("the user clear selection with an empty-canvas click")]
#[when("the user clear selection")]
#[when("the user click OK and clear the edge selection")]
fn clear_or_ok_and_clear(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(COLOR_WINDOW).is_some() {
        click_color_dialog_button(world, "OK");
        world.pump(Vec::new());
    }
    clear_selection(world);
}

#[then("only that top edge is visibly red among the rectangle edges")]
fn only_top_edge_visibly_red(world: &mut ApplicationWorld) {
    let top = first_rect_top_edge(world);
    let other = first_rect_other_edge(world);
    let geometry = world.edited_geometry();
    let fmt = geometry
        .entity_format(top)
        .expect("top format")
        .expect("expected override on top edge");
    assert_eq!(fmt.override_color.source, OVERRIDE_COLOR_SOURCE);
    assert_eq!(
        [
            fmt.override_color.r,
            fmt.override_color.g,
            fmt.override_color.b
        ],
        [255, 0, 0]
    );
    assert!(
        geometry
            .entity_format(other)
            .expect("other format")
            .is_none()
    );
    assert_line_pixel_near_rgb(world, top, [255, 0, 0], "red top edge");
    let default_rgb = default_geometry_rgb(world);
    assert_line_pixel_near_rgb(world, other, default_rgb, "default other edge");
}

#[then("the top edge is purple again and both rectangles remain")]
#[then("the top edge returns to purple and both rectangles remain")]
fn top_edge_purple_again(world: &mut ApplicationWorld) {
    let top = first_rect_top_edge(world);
    assert!(
        world
            .edited_geometry()
            .entity_format(top)
            .expect("top")
            .is_none(),
        "expected top edge override to be undone"
    );
    let default_rgb = default_geometry_rgb(world);
    assert_line_pixel_near_rgb(world, top, default_rgb, "restored default top edge");
    assert_both_rectangles_remain(world);
}

// Scenario 04
#[when("the user expand Format and choose Dashed in its first selector")]
fn expand_format_and_choose_dashed(world: &mut ApplicationWorld) {
    open_format_selector(world, 0);
    click_combo_item(world, "Dashed");
    world.pump(Vec::new());
}

#[then("the top edge is visibly dashed and its other edges are continuous")]
fn top_edge_visibly_dashed(world: &mut ApplicationWorld) {
    let top = first_rect_top_edge(world);
    let other = first_rect_other_edge(world);
    let geometry = world.edited_geometry();
    let fmt = geometry
        .entity_format(top)
        .expect("top format")
        .expect("expected dashed override on top edge");
    assert_eq!(fmt.line_type.0.as_ref(), "dashed");
    assert!(geometry.entity_format(other).expect("other").is_none());
}

#[then("the top edge is continuous again")]
fn top_edge_continuous_again(world: &mut ApplicationWorld) {
    let top = first_rect_top_edge(world);
    assert!(
        world
            .edited_geometry()
            .entity_format(top)
            .expect("top")
            .is_none(),
        "expected dashed override to be undone"
    );
}

// Scenario 05
#[when("the user choose 0.61 mm in the Format line-weight selector")]
fn choose_061_mm_line_weight(world: &mut ApplicationWorld) {
    open_format_selector(world, 2);
    click_combo_item(world, "0.61 mm");
    world.pump(Vec::new());
}

#[when("the user reopen Format after applying the weight")]
fn reopen_format_after_weight(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    expand_format(world);
}

#[then("the selected edge's weight selector displays 0.61 mm")]
fn weight_selector_displays_061_mm(world: &mut ApplicationWorld) {
    let top = first_rect_top_edge(world);
    let geometry = world.edited_geometry();
    let fmt = geometry
        .entity_format(top)
        .expect("top")
        .expect("expected weight override");
    assert!((fmt.line_weight - 0.61).abs() < 1e-4);
    let texts = format_selector_texts(world);
    assert_eq!(
        texts[2], "0.61mm",
        "expected weight selector 0.61 mm, got {texts:?}"
    );
}

#[when("the user clear selection and press Control Z")]
fn clear_selection_and_undo(world: &mut ApplicationWorld) {
    clear_selection(world);
    world.undo();
    world.pump(Vec::new());
}

#[when("the user reselect the same edge and expand Format")]
fn reselect_top_edge_and_expand_format(world: &mut ApplicationWorld) {
    let top = first_rect_top_edge(world);
    select_line_away_from_glyphs(world, top);
    expand_format(world);
}

#[then("the weight selector displays Default")]
fn weight_selector_displays_default(world: &mut ApplicationWorld) {
    let texts = format_selector_texts(world);
    assert_eq!(
        texts[2], "Default",
        "expected Default weight, got {texts:?}"
    );
}

#[then("both rectangles remain")]
fn both_rectangles_remain(world: &mut ApplicationWorld) {
    assert_both_rectangles_remain(world);
}

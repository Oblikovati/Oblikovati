// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Rectangular Pattern scenarios (01..04, #3918).
mod setup;
mod steps_extents;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiRectangularPatternPreview;
use oblikovati_model::feature::rectangular_pattern::PatternDirectionRef;
use setup::{
    PATTERN_WINDOW, click_browser_row, click_pattern_control, collapse_section_if_open,
    create_base_emboss_pattern, double_click_pattern1, enter_labeled_field,
    frame_top_clear_of_panel, open_fixture_copy, open_rectangular_pattern_ribbon,
    preview_occurrence_count, select_origin_row,
};

#[given("the part contains a saved 1 mm raised Emboss1 from the circular top-face profile")]
fn verify_saved_emboss1(world: &mut ApplicationWorld) {
    frame_top_clear_of_panel(world);
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser
            .features
            .iter()
            .any(|f| f.name == "Emboss1" && f.kind == "Emboss"),
        "expected saved Emboss1 in browser, saw {:?}",
        browser.features
    );
}

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/chamfer-first-candidate.opd\" is open with Chamfer1"
)]
fn open_chamfer_seed_fixture(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/chamfer-first-candidate.opd");
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser
            .features
            .iter()
            .any(|f| f.name == "Chamfer1" && f.kind == "Chamfer"),
        "expected Chamfer1 in browser"
    );
}

#[when("the user opens Rectangular Pattern and selects Emboss1")]
fn open_pattern_select_emboss1(world: &mut ApplicationWorld) {
    open_rectangular_pattern_ribbon(world);
    click_browser_row(world, "Emboss1");
}

#[when("the user opens Rectangular Pattern and selects Chamfer1")]
fn open_pattern_select_chamfer1(world: &mut ApplicationWorld) {
    open_rectangular_pattern_ribbon(world);
    click_browser_row(world, "Chamfer1");
}

#[then("the input selector shows 1 Feature")]
fn input_selector_shows_one_feature(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(PATTERN_WINDOW));
    assert!(
        text.contains("1Feature"),
        "expected 1 Feature in Rectangular Pattern panel, saw {text}"
    );
}

#[when("the user selects an origin axis for Direction A")]
fn select_origin_axis_direction_a(world: &mut ApplicationWorld) {
    let is_chamfer = world.state().browser.as_ref().is_some_and(|b| {
        b.features.iter().any(|f| f.name == "Chamfer1")
            && !b.features.iter().any(|f| f.name == "Emboss1")
    });
    select_origin_row(world, if is_chamfer { "X Axis" } else { "Y Axis" });
}

#[then("a patterned occurrence and direction indicator are previewed")]
fn patterned_occurrence_and_direction_previewed(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .rectangular_pattern_preview
        .expect("expected rectangular pattern preview state");
    match preview.result {
        GuiRectangularPatternPreview::Ready {
            occurrence_count,
            directions,
        } => {
            assert!(occurrence_count >= 1, "expected at least 1 occurrence");
            assert!(
                directions[0].is_some(),
                "expected Direction A indicator preview"
            );
        }
        other => panic!("expected Ready preview, saw {other:?}"),
    }
    assert!(
        world.state().extrude_preview_active,
        "expected live 3D preview active in viewport"
    );
}

#[then("OK becomes available")]
fn ok_becomes_available(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
}

#[given("Rectangular Pattern is open with Emboss1 selected and two occurrences along the Y axis")]
fn pattern_open_emboss_two_along_y(world: &mut ApplicationWorld) {
    open_rectangular_pattern_ribbon(world);
    click_browser_row(world, "Emboss1");
    select_origin_row(world, "Y Axis");
    assert_eq!(preview_occurrence_count(world), Some(1));
}

#[when("the user reverses Direction A and enters 5 mm as the distance")]
fn reverse_direction_a_and_enter_5mm(world: &mut ApplicationWorld) {
    click_pattern_control(world, "Flip");
    enter_labeled_field(world, "Distance A", "5 mm");
    assert_eq!(preview_occurrence_count(world), Some(1));
}

#[then("a second raised circular occurrence appears below the original")]
fn second_raised_occurrence_below_original(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(PATTERN_WINDOW).is_none(),
        "expected Rectangular Pattern panel to close after Enter"
    );
    let has_second_boss = world.app().window.scene_triangles.iter().any(|tri| {
        tri.positions
            .iter()
            .any(|p| p[2] > 2.05 && p[1] < -1.55 && p[1] > -1.95)
    });
    assert!(
        has_second_boss,
        "expected second raised circular occurrence near Y=-1.75 cm, Z=2.1 cm"
    );
}

#[then("Rectangular Pattern1 appears in the browser")]
fn rectangular_pattern1_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser
            .features
            .iter()
            .any(|f| f.name == "Rectangular Pattern1" && f.kind == "Rectangular Pattern"),
        "expected Rectangular Pattern1 in browser, saw {:?}",
        browser.features
    );
}

#[given("a rectangular pattern using Chamfer1 and an origin axis is being configured")]
fn chamfer_pattern_being_configured(world: &mut ApplicationWorld) {
    open_rectangular_pattern_ribbon(world);
    click_browser_row(world, "Chamfer1");
    select_origin_row(world, "X Axis");
    assert_eq!(preview_occurrence_count(world), Some(1));
}

#[when("the user adds an irregular distance")]
fn user_adds_irregular_distance(world: &mut ApplicationWorld) {
    click_pattern_control(world, "+ Irregular A");
}

#[then("a row appears with Select Members and a distance field")]
fn row_shows_select_members_and_distance(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(PATTERN_WINDOW));
    assert!(
        text.contains("SelectMembers") && text.contains("Remove"),
        "expected Select Members row and distance field, saw {text}"
    );
    let preview = world
        .state()
        .rectangular_pattern_preview
        .expect("expected preview state");
    assert_eq!(preview.request.irregular[0].len(), 1);
}

#[when("the user removes the row and later edit the created pattern")]
fn remove_row_and_edit_created_pattern(world: &mut ApplicationWorld) {
    click_pattern_control(world, "Remove");
    let preview = world
        .state()
        .rectangular_pattern_preview
        .expect("expected preview state");
    assert!(preview.request.irregular[0].is_empty());
    click_pattern_control(world, "OK");
    assert!(super::super::diagnostics::window_geometry(PATTERN_WINDOW).is_none());
    double_click_pattern1(world);
}

#[then("Creation Method offers Optimized, Identical, and Adjust")]
fn creation_method_offers_three_options(world: &mut ApplicationWorld) {
    if super::super::diagnostics::window_geometry("Mirror").is_some() {
        let text = super::super::world::squeezed(&world.window_text("Mirror"));
        for expected in ["CreationMethod", "Optimized", "Identical", "Adjust"] {
            assert!(
                text.contains(expected),
                "expected {expected} in Mirror options, saw {text}"
            );
        }
        return;
    }
    collapse_section_if_open(world, "Direction A");
    collapse_section_if_open(world, "Direction B");
    collapse_section_if_open(world, "Extents");
    let row = world
        .run_in_window(PATTERN_WINDOW, "CreationMethod")
        .clone();
    let (origin, size) = super::super::diagnostics::window_geometry(PATTERN_WINDOW).unwrap();
    let combo = super::super::diagnostics::pointer_pixels([
        (row.maximum[0] + origin[0] + size[0] - 24.0) * 0.5,
        row.center()[1],
    ]);
    world.click(combo);
    world.pump(Vec::new());
    world.pump(Vec::new());
    let all = super::super::world::squeezed(&world.text());
    for opt in ["Optimized", "Identical", "Adjust"] {
        assert!(
            all.contains(opt),
            "expected Creation Method option {opt}, saw {all}"
        );
    }
    world.escape();
}

#[given(
    "the user creates Rectangular Pattern1 from Emboss1 with two occurrences at 5 mm along the reversed Y axis"
)]
fn given_creates_base_pattern1(world: &mut ApplicationWorld) {
    create_base_emboss_pattern(world);
}

#[given("Rectangular Pattern1 is open for editing")]
fn given_pattern1_open_for_editing(world: &mut ApplicationWorld) {
    double_click_pattern1(world);
}

#[when("the user sets Direction B to the X axis with two occurrences and 5 mm distance")]
pub(super) fn set_direction_b_x_2_5mm(world: &mut ApplicationWorld) {
    click_pattern_control(world, "Select Direction B");
    select_origin_row(world, "X Axis");
    enter_labeled_field(world, "Number B", "2");
    enter_labeled_field(world, "Distance B", "5 mm");
}

#[then("additional occurrences appear in the preview")]
#[then("the preview displays additional occurrences")]
fn additional_occurrences_in_preview(world: &mut ApplicationWorld) {
    let count = preview_occurrence_count(world).expect("expected Ready preview");
    assert!(
        count >= 3,
        "expected >= 3 patterned occurrences in preview, saw {count}"
    );
}

#[when("the user accepts and reopens the pattern")]
fn accept_and_reopen_pattern(world: &mut ApplicationWorld) {
    if super::solid_sketch_driven_pattern::accept_and_reopen_sdp_if_open(world) {
        return;
    }
    click_pattern_control(world, "OK");
    assert!(super::super::diagnostics::window_geometry(PATTERN_WINDOW).is_none());
    double_click_pattern1(world);
}

#[then("Direction B shows the X axis, two occurrences and 5 mm")]
fn direction_b_shows_x_2_5mm(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .rectangular_pattern_preview
        .expect("expected preview state");
    assert_eq!(
        preview.request.direction_axes[1],
        Some(PatternDirectionRef::OriginX)
    );
    assert_eq!(preview.request.counts[1].trim(), "2");
    assert_eq!(preview.request.distances[1].trim(), "5 mm");
}

// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/ordinate-dimension/ordinate-dimension.feature`.

use super::baseline_ui::{
    LOCATE, SELECT, assert_selected, circle_chords, click_edge, click_mm, left_edge, right_of_view,
};
use crate::{
    steps::{
        drawing::{
            helpers::{
                click_menu_item_live, ensure_drawing_document, ensure_oriented_base_view,
                list_annotations, list_dimensions, open_ribbon_tab, right_click_until_widget,
                set_model_reference, sheet_mm_to_screen,
            },
            state_polling::poll_state,
            view_ui::{middle, parent_view, view_corners_mm, wait_for_marks},
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::DrawingDimensionInfo;

const BLOCK_CIRCLE_FIXTURE: &str =
    "fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd";

/// The distances from the view to the labels of single ordinates, and to those of a set.
pub(super) const SINGLE_GAP_MM: f64 = 20.0;
const OPEN_MENU_GAP_MM: f64 = 90.0;
pub(super) const ORIGIN_MARK: &str = "Origin Indicator";
const HIDE: &str = "Hide Origin Indicator";
const MORE_OR_OK: &str = "Select additional geometry or right-click and choose OK";

/// The labels of the sheet, from the first to the last one.
pub(super) fn labels(world: &BddWorld) -> Vec<DrawingDimensionInfo> {
    let mut dims = list_dimensions(world);
    dims.retain(|dim| dim.type_ == "ordinate");
    dims
}

pub(super) fn wait_for_labels(world: &BddWorld, count: usize) -> Vec<DrawingDimensionInfo> {
    let found = poll_state(world, labels, |found| found.len() == count);
    assert_eq!(found.len(), count, "ordinate labels: {found:?}");
    found
}

/// The curves of the origin indicators that the sheet shows.
fn origin_curves(world: &BddWorld) -> i64 {
    let annotations = list_annotations(world).into_iter();
    let origins = annotations.filter(|item| item.kind == "ordinateOrigin");
    origins.map(|origin| origin.curve_count).sum()
}

fn assert_origin_shown(world: &BddWorld, is_shown: bool) {
    let curves = poll_state(world, origin_curves, |curves| (*curves > 0) == is_shown);
    assert_eq!(
        curves > 0,
        is_shown,
        "curves of the origin indicator: {curves}"
    );
}

pub(super) fn choose_beside_view(world: &mut BddWorld, row: &str) {
    let at = right_of_view(world, OPEN_MENU_GAP_MM);
    let at = sheet_mm_to_screen(world, at);
    right_click_until_widget(world, at, row);
    click_menu_item_live(world, row);
}

/// Open the menu of the label at the height of the origin.
fn open_label_menu(world: &mut BddWorld) {
    let corner = lower_left(world);
    let [x, _] = right_of_view(world, SINGLE_GAP_MM);
    let at = sheet_mm_to_screen(world, [x, corner[1]]);
    right_click_until_widget(world, at, "Options");
    click_menu_item_live(world, "Options");
}

/// Continue, and the place of the labels at a distance from the view.
pub(super) fn place_labels(world: &mut BddWorld, gap_mm: f64) {
    choose_beside_view(world, "Continue");
    expect::status(world, &[LOCATE]);
    let place = right_of_view(world, gap_mm);
    click_mm(world, place);
}

fn lower_left(world: &BddWorld) -> [f64; 2] {
    let [a, b] = left_edge(world);
    if a[1] < b[1] { a } else { b }
}

#[given(
    "the user places a top base view of `fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd`"
)]
fn given_place_top_block_circle_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, BLOCK_CIRCLE_FIXTURE);
    let view = ensure_oriented_base_view(world, "TopView", "top", 1.0, 120.0, 120.0);
    world.drawing.selected_view = Some(view);
}

#[given("the view shows a block corner and the cylindrical body's circular edge")]
fn given_view_shows_corner_and_circle(world: &mut BddWorld) {
    let (edge, circles) = (left_edge(world), circle_chords(world));
    assert!(
        edge[0][0] < circles[0][0][0],
        "left of the circle: {edge:?}, {circles:?}"
    );
}

#[when("I start Ordinate from the Annotate ribbon")]
fn when_start_ordinate(world: &mut BddWorld) {
    ensure_drawing_document(world);
    open_ribbon_tab(world, "Annotate");
    click_control(world, "Ordinate");
    expect::status(world, &["Select a view"]);
}

#[then("the status prompt asks me to select a view")]
fn then_prompt_select_view(world: &mut BddWorld) {
    expect::status(world, &["Select a view"]);
}

#[when("I select the view")]
fn when_select_view(world: &mut BddWorld) {
    let [low, high] = view_corners_mm(world, &parent_view(world).name);
    click_mm(world, [0, 1].map(|k| 0.5 * (low[k] + high[k])));
}

#[then("the status prompt asks for an origin location")]
fn then_prompt_origin_location(world: &mut BddWorld) {
    expect::status(world, &["Select origin location"]);
}

#[then("a quartered circular origin indicator follows the pointer")]
fn then_origin_indicator_follows_pointer(world: &mut BddWorld) {
    let mut places = Vec::new();
    for gap in [30.0, 60.0] {
        let at = right_of_view(world, gap);
        let at = sheet_mm_to_screen(world, at);
        world.hover_at(at).expect("move the pointer");
        std::thread::sleep(std::time::Duration::from_millis(300));
        let shown = wait_for_marks(world, ORIGIN_MARK, 1)[0];
        assert!((middle(shown)[0] - at[0]).abs() < 4, "{shown:?} at {at:?}");
        places.push(shown);
    }
    assert_ne!(places[0], places[1], "the indicator follows the pointer");
}

#[when("I select the view corner as the origin")]
fn when_select_view_corner_origin(world: &mut BddWorld) {
    let corner = lower_left(world);
    click_mm(world, corner);
    expect::status(world, &[SELECT]);
}

#[then("the indicator remains at the corner")]
fn then_indicator_remains_at_corner(world: &mut BddWorld) {
    let corner = lower_left(world);
    let at = sheet_mm_to_screen(world, corner);
    let shown = middle(wait_for_marks(world, ORIGIN_MARK, 1)[0]);
    let gap = (shown[0] - at[0]).abs().max((shown[1] - at[1]).abs());
    assert!(gap < 4, "the indicator {shown:?} at the corner {at:?}");
}

#[then("the status prompt asks for model or sketch geometry")]
fn then_prompt_select_geometry(world: &mut BddWorld) {
    expect::status(world, &[SELECT]);
}

#[when("I select the curved edge")]
fn when_select_curved_edge(world: &mut BddWorld) {
    let [circle, _] = circle_chords(world);
    click_edge(world, circle);
    assert_selected(world, 1);
}

#[then("the status prompt asks for a dimension location")]
fn then_prompt_dimension_location(world: &mut BddWorld) {
    expect::status(world, &[LOCATE]);
}

#[then("coordinate labels are previewed")]
fn then_coordinate_labels_previewed(world: &mut BddWorld) {
    let at = right_of_view(world, SINGLE_GAP_MM);
    let at = sheet_mm_to_screen(world, at);
    world.hover_at(at).expect("move the pointer");
    let _ = wait_for_marks(world, "Ordinate Leader", 2);
    let _ = wait_for_marks(world, "0.00", 1);
}

#[then("the ordinate labels are placed")]
fn then_ordinate_labels_placed(world: &mut BddWorld) {
    let _ = wait_for_labels(world, 2);
}

#[then("the status prompt offers additional points or completion")]
fn then_prompt_additional_or_completion(world: &mut BddWorld) {
    expect::status(world, &[MORE_OR_OK]);
}

#[when("I right-click and choose OK")]
fn when_right_click_ok(world: &mut BddWorld) {
    choose_beside_view(world, "OK");
    expect::status(world, &["Ready"]);
}

#[then("the command ends and the ordinate labels and origin indicator remain")]
fn then_command_ends_and_ordinates_remain(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    let _ = wait_for_labels(world, 2);
    assert_origin_shown(world, true);
}

#[given(
    "the user starts Ordinate, selects the view and its block corner as the origin, selects the circular edge, chooses Continue, places the dimensions to the right and finishes the command"
)]
fn given_place_ordinate_and_finish(world: &mut BddWorld) {
    when_start_ordinate(world);
    when_select_view(world);
    expect::status(world, &["Select origin location"]);
    when_select_view_corner_origin(world);
    when_select_curved_edge(world);
    place_labels(world, SINGLE_GAP_MM);
    expect::status(world, &[MORE_OR_OK]);
    when_right_click_ok(world);
}

#[given("ordinate dimensions and their origin indicator are visible")]
fn given_ordinates_and_origin_visible(world: &mut BddWorld) {
    let _ = wait_for_labels(world, 2);
    assert_origin_shown(world, true);
}

#[when("I right-click one ordinate and choose Hide Origin Indicator")]
fn when_right_click_ordinate_hide_origin(world: &mut BddWorld) {
    open_label_menu(world);
    click_menu_item_live(world, HIDE);
}

#[then("the origin indicator disappears and the ordinate labels remain")]
fn then_origin_disappears_labels_remain(world: &mut BddWorld) {
    assert_origin_shown(world, false);
    let _ = wait_for_labels(world, 2);
}

#[when("I reopen the ordinate context menu")]
fn when_reopen_ordinate_context_menu(world: &mut BddWorld) {
    open_label_menu(world);
}

#[then("Hide Origin Indicator is checked")]
fn then_hide_origin_indicator_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &[HIDE], true);
}

#[when("I choose Hide Origin Indicator again")]
fn when_choose_hide_origin_indicator_again(world: &mut BddWorld) {
    click_menu_item_live(world, HIDE);
}

#[then("the origin indicator is visible again")]
fn then_origin_indicator_visible_again(world: &mut BddWorld) {
    assert_origin_shown(world, true);
}

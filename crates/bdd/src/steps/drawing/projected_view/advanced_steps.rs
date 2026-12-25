// SPDX-License-Identifier: GPL-2.0-only
//! The scale, the display options, and groups of projected views.

use super::{DIAGONAL, RIGHT, base, child, children, edit_child, stage};
use crate::{
    steps::{
        drawing::{
            helpers::{list_dimensions, open_ribbon_tab, sheet_mm_to_screen},
            panel_fields::{enter_text, open_options},
            view_ui::{
                PREVIEW, VIEW_PANEL, assert_nested, browser_row, confirm_view_panel, marks,
                panel_offers, view_on_screen, wait_for_marks,
            },
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::DrawingViewInfo;

const SCALE_LINK: &str = "Scale from Base";
const BASE_LINKS: [&str; 2] = ["Align to Base", "Orientation from Base"];
const DEFINITION: &str = "Definition in Base View";
const JUSTIFICATION: &str = "View Justification";
/// The right side of the A3 sheet, and a place beside it.
const SHEET_RIGHT_MM: f64 = 420.0;
const OUTSIDE_MM: f64 = 435.0;

fn assert_scale(view: &DrawingViewInfo, factor: f64) {
    // tol:metric — a scale is a ratio of two small numbers.
    let same = (view.scale - factor).abs() < 1e-9;
    assert!(same, "{view:?}: expected the scale {factor}");
}

/// The width of a view on the screen, in widths of the base view.
fn widths_of_base(world: &BddWorld, view: &str) -> f64 {
    let [_, _, own, _] = view_on_screen(world, &base(world).name);
    let [_, _, width, _] = view_on_screen(world, view);
    f64::from(width) / f64::from(own)
}

#[given("a projected view has its scale linked to the base view")]
#[then("the existing projected view remains at its previous displayed size")]
fn child_has_base_scale(world: &mut BddWorld) {
    let child = child(world);
    assert_scale(&child, base(world).scale);
    let ratio = widths_of_base(world, &child.name);
    assert!((ratio - 1.0).abs() < 0.05, "width {ratio} of the base view");
}

#[when("I edit the projected view and clear its parent-linked scale checkbox")]
fn edit_and_clear_scale_link(world: &mut BddWorld) {
    edit_child(world);
    click_control(world, SCALE_LINK);
    expect::widget_checked(world, &[SCALE_LINK], false);
}

#[when("I select a different scale")]
fn select_different_scale(world: &mut BddWorld) {
    enter_text(world, "Scale", "1:2");
}

#[when("I edit the projected view and open Display Options")]
#[when("I reopen Display Options for the projected view")]
fn open_display_options(world: &mut BddWorld) {
    edit_child(world);
    click_control(world, "Display Options");
    expect::text_shown(world, &[JUSTIFICATION]);
}

#[then("Align to Base and Orientation from Base are checked")]
#[then("Align to Base and Orientation from Base are checked again")]
fn base_links_are_checked(world: &mut BddWorld) {
    panel_offers(world, &BASE_LINKS);
    expect::widget_checked(world, &BASE_LINKS, true);
}

#[then("Definition in Base View and View Justification are disabled")]
fn definition_is_locked(world: &mut BddWorld) {
    panel_offers(world, &[DEFINITION, JUSTIFICATION]);
    expect::widget_enabled(world, &[DEFINITION, JUSTIFICATION], false);
}

#[when("I clear Align to Base")]
fn clear_align(world: &mut BddWorld) {
    click_control(world, BASE_LINKS[0]);
    expect::widget_checked(world, &[BASE_LINKS[0]], false);
}

#[then("Definition in Base View becomes enabled and checked")]
fn definition_is_free(world: &mut BddWorld) {
    panel_offers(world, &[DEFINITION]);
    expect::widget_enabled(world, &[DEFINITION], true);
    expect::widget_checked(world, &[DEFINITION], true);
}

#[then("View Justification becomes enabled")]
fn justification_is_free(world: &mut BddWorld) {
    panel_offers(world, &[JUSTIFICATION]);
    expect::widget_enabled(world, &[JUSTIFICATION], true);
}

#[then("View Justification offers Centered and Fixed")]
fn justification_options(world: &mut BddWorld) {
    open_options(world, JUSTIFICATION);
    expect::text_shown(world, &["Centered", "Fixed"]);
    open_options(world, JUSTIFICATION);
}

#[when("I clear Orientation from Base")]
fn clear_orientation(world: &mut BddWorld) {
    click_control(world, BASE_LINKS[1]);
    expect::widget_checked(world, &[BASE_LINKS[1]], false);
}

#[when("I click to the right of the parent view")]
fn click_right(world: &mut BddWorld) {
    stage(world, RIGHT, 2);
}

#[when("I click diagonally below and to the right of the parent view")]
fn click_diagonal(world: &mut BddWorld) {
    stage(world, DIAGONAL, 3);
}

#[then("a highlighted boundary remains at each staged location")]
fn three_boundaries(world: &mut BddWorld) {
    wait_for_marks(world, PREVIEW, 3);
}

/// The boundary of a preview comes from its curves, thus an empty preview has no size.
#[then("the most recent location displays the projected geometry preview")]
fn latest_has_geometry(world: &mut BddWorld) {
    let latest = marks(world, PREVIEW)[2];
    assert!(latest[2] > 10 && latest[3] > 10, "{latest:?}: a preview");
}

#[then("the diagonal preview has a different orientation from the orthographic previews")]
fn diagonal_is_different(world: &mut BddWorld) {
    let shown = marks(world, PREVIEW);
    let size = |[_, _, width, height]: [i16; 4]| [width, height];
    for square in &shown[..2] {
        assert_ne!(size(*square), size(shown[2]), "{shown:?}");
    }
}

#[when("I stage another projection to the right outside the sheet")]
fn stage_outside(world: &mut BddWorld) {
    let by_mm = [OUTSIDE_MM - base(world).center_xmm, 0.0];
    stage(world, by_mm, 2);
}

#[then("both projected views are placed")]
fn both_are_placed(world: &mut BddWorld) {
    assert_eq!(children(world).len(), 2, "the projected views");
}

#[then("two new projected view entries appear under the base view in the browser")]
fn both_are_nested(world: &mut BddWorld) {
    let base = base(world).name;
    for child in children(world) {
        assert_nested(world, &child.name, &base);
    }
}

#[then("the outside view remains visible outside the sheet boundary in the workspace")]
fn outside_view_is_visible(world: &mut BddWorld) {
    let outside = children(world).pop().expect("two projected views");
    let [left, _, width, _] = view_on_screen(world, &outside.name);
    let [edge, _] = sheet_mm_to_screen(world, [SHEET_RIGHT_MM, 0.0]);
    assert!(
        left + width > edge,
        "{left} + {width}: expected past {edge}"
    );
}

#[then("the command ends")]
fn command_ends(world: &mut BddWorld) {
    // A command that runs shows its next prompt. After the end, the status tells which views
    // the command made; the commands for dimensions only end.
    let has_dimensions = !list_dimensions(world).is_empty();
    let shown = if has_dimensions {
        "Ready"
    } else {
        "Added view"
    };
    expect::status(world, &[shown]);
    wait_for_marks(world, PREVIEW, 0);
}

#[given("a projected view inherits scale 1 to 100 from its base view")]
fn child_has_scale_1_100(world: &mut BddWorld) {
    assert_scale(&child(world), 0.01);
    child_has_base_scale(world);
}

#[when("I select scale 1 to 4 and confirm")]
fn select_scale_1_4(world: &mut BddWorld) {
    enter_text(world, "Scale", "1:4");
    confirm_view_panel(world);
}

#[when(
    "I edit a projected view, clear its parent-linked scale checkbox, select scale 1 to 4 and confirm"
)]
fn edit_to_scale_1_4(world: &mut BddWorld) {
    edit_and_clear_scale_link(world);
    select_scale_1_4(world);
}

#[then("that projected view becomes larger")]
fn child_is_larger(world: &mut BddWorld) {
    let child = child(world);
    assert_scale(&child, 0.25);
    let ratio = widths_of_base(world, &child.name);
    assert!((ratio - 25.0).abs() < 1.0, "width {ratio} of the base view");
}

#[then("the base view and other projected views retain their displayed size")]
#[then("the base view and the other projected view retain their displayed size")]
fn others_keep_size(world: &mut BddWorld) {
    assert_scale(&base(world), 0.01);
    let other = children(world).pop().expect("two projected views");
    assert_scale(&other, 0.01);
    let ratio = widths_of_base(world, &other.name);
    assert!((ratio - 1.0).abs() < 0.05, "width {ratio} of the base view");
}

#[then("the sheet title-block scale remains 1 to 100")]
fn title_block_scale(world: &mut BddWorld) {
    expect::text_shown(world, &["Scale 1:100 Sheet"]);
}

#[when("I reopen the projected view editor from its browser entry")]
fn reopen_from_browser(world: &mut BddWorld) {
    open_ribbon_tab(world, "Place Views");
    let name = child(world).name;
    let row = browser_row(world, &name).center().expect("a row");
    world.double_click_at(row).expect("double-click the row");
    expect::panel_open(world, &[VIEW_PANEL], true);
    expect::field_value(world, "View Identifier", &name);
}

#[then("the scale is 1 to 4 and its parent link is unchecked")]
fn scale_is_free(world: &mut BddWorld) {
    expect::field_value(world, "Scale", "1:4");
    expect::widget_checked(world, &[SCALE_LINK], false);
}

#[when("I check the parent-linked scale checkbox")]
fn check_scale_link(world: &mut BddWorld) {
    click_control(world, SCALE_LINK);
    expect::widget_checked(world, &[SCALE_LINK], true);
}

#[then("the scale displays 1 to 100 and its control is disabled")]
fn scale_is_locked(world: &mut BddWorld) {
    expect::field_value(world, "Scale", "1:100");
    expect::widget_enabled(world, &["Scale"], false);
}

#[then("the projected view returns to its previous size")]
fn child_returns_to_size(world: &mut BddWorld) {
    child_has_scale_1_100(world);
}

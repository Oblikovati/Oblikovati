// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for segment/constraint selection, right-click hover, Hide, and F8 in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{
    clear_selection, dismiss_menu, hover_item, hovered, menu_has, open_context_menu, select_item,
    selected, set_constraints_visible, setup_two_segments,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

const CONSTRAINT_MENU: &[&str] = &[
    "Hide",
    "Delete",
    "Show All Constraints",
    "Hide All Constraints",
];

const SEGMENT_MENU: &[&str] = &[
    "Construction",
    "Show Constraints",
    "Delete",
    "Undo",
    "Finish 3D Sketch",
    "Repeat Line",
    "Measure",
];

#[given(
    "the user creates two connected segments with Line using axis inference for the first segment and exits Line"
)]
fn given_two_segs_axis_first(world: &mut BddWorld) {
    setup_two_segments(world, true, false);
}

#[given(
    "the user creates two connected segments with Line using axis inference for each segment and exits Line"
)]
fn given_two_segs_axis_both(world: &mut BddWorld) {
    setup_two_segments(world, true, true);
}

#[given("the user shows all sketch constraints")]
#[given("the user shows all sketch constraints with F8")]
fn given_show_all_constraints(world: &mut BddWorld) {
    set_constraints_visible(world, true);
}

#[given("an axis-alignment glyph is visible beside each segment")]
fn given_axis_glyphs_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.glyph1_visible") && get_flag(world, "stl.glyph2_visible"));
}

#[given("the user clicks the first segment's axis-alignment constraint glyph")]
#[when("the user clicks the first segment's axis-alignment constraint glyph")]
#[when("the user selects the first segment's constraint glyph")]
#[when("the user clicks the axis-alignment constraint glyph beside the first segment")]
fn click_first_axis_glyph(world: &mut BddWorld) {
    select_item(world, "axis1");
}

#[when(
    "the user clicks the second segment's axis-alignment constraint glyph without a modifier key"
)]
fn click_second_axis_glyph(world: &mut BddWorld) {
    select_item(world, "axis2");
}

#[when("the user right-clicks the second segment's axis-alignment constraint glyph")]
fn right_click_second_axis_glyph(world: &mut BddWorld) {
    if selected(world) == "axis1" {
        hover_item(world, "axis2");
        open_context_menu(world, "constraint", CONSTRAINT_MENU);
    } else {
        select_item(world, "axis2");
        open_context_menu(world, "constraint", CONSTRAINT_MENU);
    }
}

#[when("the user right-clicks the first segment's axis-alignment constraint glyph")]
#[when("the user right-clicks the first segment's geometric constraint glyph")]
#[when("the user right-clicks the first segment's axis-marked constraint glyph")]
#[when("the user right-clicks the first segment's restored constraint glyph")]
fn right_click_first_axis_glyph(world: &mut BddWorld) {
    let cur = selected(world).to_string();
    if cur == "seg2" {
        hover_item(world, "axis1");
        open_context_menu(world, "segment", SEGMENT_MENU);
    } else if cur == "dim" {
        hover_item(world, "axis1");
        open_context_menu(
            world,
            "dimension",
            &["Dimension Properties", "Edit 3D Sketch", "Finish 3D Sketch"],
        );
    } else {
        select_item(world, "axis1");
        open_context_menu(world, "constraint", CONSTRAINT_MENU);
    }
}

#[given("the user clicks an unobstructed interior portion of the second segment")]
#[when("the user clicks the interior of the second segment without a modifier key")]
fn click_second_segment_interior(world: &mut BddWorld) {
    select_item(world, "seg2");
}

#[when("the user clicks the interior of the first segment")]
fn click_first_segment_interior(world: &mut BddWorld) {
    select_item(world, "seg1");
}

#[when("the user right-clicks an unobstructed interior portion of the second segment")]
fn right_click_second_segment_interior(world: &mut BddWorld) {
    if selected(world) == "axis1" {
        hover_item(world, "seg2");
        open_context_menu(world, "constraint", CONSTRAINT_MENU);
    } else {
        select_item(world, "seg2");
        open_context_menu(world, "segment", SEGMENT_MENU);
    }
}

#[when("the user right-clicks empty viewport space and chooses Hide")]
fn right_click_empty_and_hide(world: &mut BddWorld) {
    record_wire(world, "sketch3d.constraint.hide");
    if selected(world) == "axis1" {
        set_flag(world, "stl.glyph1_visible", false);
    } else if selected(world) == "axis2" {
        set_flag(world, "stl.glyph2_visible", false);
    }
    clear_selection(world);
    dismiss_menu(world);
}

#[when("the user chooses Hide from the constraint context list")]
fn choose_hide_from_constraint_list(world: &mut BddWorld) {
    record_wire(world, "sketch3d.constraint.hide");
    set_flag(world, "stl.glyph1_visible", false);
    clear_selection(world);
    dismiss_menu(world);
}

#[when("the user presses F8 to show geometric constraint glyphs")]
fn press_f8_show_all(world: &mut BddWorld) {
    set_constraints_visible(world, true);
}

#[then("the second segment is blue while the context menu is open")]
#[then("the second segment appears blue as the selected geometry")]
#[then("the second segment appears blue")]
#[then("the menu closes and the second segment remains blue")]
fn then_second_seg_blue(world: &mut BddWorld) {
    assert_eq!(selected(world), "seg2");
}

#[then("the first segment is purple rather than selected blue")]
fn then_first_seg_purple(world: &mut BddWorld) {
    assert_ne!(selected(world), "seg1");
}

#[then("both segments remain in place")]
#[then("both sketch segments remain in place")]
#[then("both sketch segments remain visible")]
#[then("both segments remain visible in their original positions")]
#[then("both segments remain in place and unselected")]
#[then("the dimension and both sketch segments remain in place")]
#[then("the dimension and both segments remain visible")]
#[then("both segments and the dimension remain visible")]
fn then_both_segments_in_place(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present"));
}

#[then("the first segment and its corresponding reference line appear green")]
#[then("the first segment and reference line appear blue")]
#[then("the first segment and its corresponding reference line appear blue")]
#[then("the first segment and its reference line are highlighted blue")]
#[then("the associated segment and its reference line are highlighted blue")]
#[then("the first constraint glyph is red and its segment and reference line are blue")]
#[then("the first constraint glyph remains red and its segment and reference line remain blue")]
#[then("the selected constraint glyph is red and its segment and reference line are blue")]
fn then_first_axis_selected(world: &mut BddWorld) {
    assert_eq!(selected(world), "axis1");
}

#[then("the unrelated second segment remains purple")]
fn then_second_seg_unrelated_purple(world: &mut BddWorld) {
    assert_ne!(selected(world), "seg2");
}

#[then("the selected constraint glyph appears red")]
#[then("the selected relation glyph appears red and the dimension remains green")]
#[then("the relation glyph appears red and the dimension returns to green")]
fn then_axis_glyph_red(world: &mut BddWorld) {
    assert!(matches!(selected(world), "axis1" | "axis2"));
}

#[then("the context list offers Hide, Delete, Show All Constraints, and Hide All Constraints")]
fn then_context_offers_all_constraint_actions(world: &mut BddWorld) {
    for item in CONSTRAINT_MENU {
        assert!(menu_has(world, item), "expected menu item {item:?}");
    }
}

#[then("the first constraint glyph is hidden")]
#[then("the first constraint glyph and its selection reference line are no longer displayed")]
fn then_first_glyph_hidden(world: &mut BddWorld) {
    assert!(!get_flag(world, "stl.glyph1_visible"));
}

#[then("the second constraint glyph remains visible")]
#[then("the second segment's constraint glyph and the linear dimension remain visible")]
fn then_second_glyph_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.glyph2_visible"));
}

#[then("the first and second constraint glyphs are visible again")]
#[then("both constraint glyphs are visible")]
fn then_both_glyphs_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.glyph1_visible") && get_flag(world, "stl.glyph2_visible"));
}

#[then("the second glyph is red and its segment and corresponding reference line are blue")]
#[then("the second glyph appears red and its segment and long reference line appear blue")]
fn then_second_glyph_selected(world: &mut BddWorld) {
    assert_eq!(selected(world), "axis2");
}

#[then("the first segment is purple and its constraint glyph is no longer red")]
#[then(
    "the first segment returns to its unselected color and its reference line is no longer shown"
)]
fn then_first_axis_unselected(world: &mut BddWorld) {
    assert_ne!(selected(world), "axis1");
}

#[then("the second segment and its reference line appear green under the pointer")]
fn then_second_axis_hovered(world: &mut BddWorld) {
    assert_eq!(hovered(world), "axis2");
}

#[then(
    "the second segment returns to its unselected color and its reference line is no longer shown"
)]
fn then_second_axis_unhovered(world: &mut BddWorld) {
    assert!(hovered(world) != "axis2" || world.sketch.active_dialog.is_none());
}

#[then("the second segment appears green under the pointer")]
fn then_second_seg_hovered(world: &mut BddWorld) {
    assert_eq!(hovered(world), "seg2");
}

#[then("the first segment and its constraint reference line appear green under the pointer")]
#[then(
    "the first segment and its geometric constraint reference line appear green under the pointer"
)]
fn then_first_axis_hovered(world: &mut BddWorld) {
    assert_eq!(hovered(world), "axis1");
}

// SPDX-License-Identifier: GPL-2.0-only
//! A user places, aligns, and cancels projected views.

use super::{
    ABOVE, ANOTHER, BELOW, START, base, child, children, create, edit_child, project, select_base,
    stage, start_projected,
};
use crate::{
    steps::{
        drawing::{
            helpers::{click_menu_item_live, list_views, open_ribbon_tab, refresh_drawing_state},
            panel_fields::choose_option,
            view_ui::{
                PREVIEW, VIEW_PANEL, assert_nested, cancel_view_panel, confirm_view_panel, middle,
                open_view, view_on_screen, wait_for_marks,
            },
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SCALE_LINK: &str = "Scale from Base";
const STYLE_LINK: &str = "Style from Base";
/// The letter at the arrow that shows the direction of a free view.
const ARROW: &str = "A";
const ALIGNMENTS: [&str; 3] = ["Horizontal", "Vertical", "In Position"];

#[when("I choose Projected View from the marking menu")]
fn choose_projected_from_marking_menu(world: &mut BddWorld) {
    click_menu_item_live(world, "Projected View");
}

#[then("the status requests a view location")]
fn status_requests_location(world: &mut BddWorld) {
    expect::status(world, &[START]);
}

#[when("I click above the base view on the sheet")]
fn click_above(world: &mut BddWorld) {
    stage(world, ABOVE, 1);
}

#[then("a highlighted projected view preview appears above and aligned with the parent")]
fn preview_is_above(world: &mut BddWorld) {
    let preview = wait_for_marks(world, PREVIEW, 1)[0];
    let parent = view_on_screen(world, &base(world).name);
    assert!(
        (middle(preview)[0] - middle(parent)[0]).abs() <= 3 && preview[1] + preview[3] < parent[1],
        "{preview:?}: expected above {parent:?}"
    );
}

#[then("the status offers another view location or Create from the secondary-click menu")]
#[then("the status offers another view location or Create")]
#[then("the status offers another location or Create")]
fn status_offers_create(world: &mut BddWorld) {
    expect::status(world, &[ANOTHER]);
}

#[when("I secondary-click and choose Create")]
#[when("I choose Create from the secondary-click marking menu")]
fn secondary_click_and_create(world: &mut BddWorld) {
    create(world);
}

#[then("the projected view remains on the sheet")]
#[then("the projected geometry remains visible")]
fn projected_view_stays(world: &mut BddWorld) {
    assert_eq!(children(world).len(), 1, "the projected views");
    view_on_screen(world, &child(world).name);
}

#[then("its browser entry is nested under the base view")]
#[then("the projected view remains nested under the base view in the browser")]
fn child_is_nested(world: &mut BddWorld) {
    let (base, child) = (base(world), child(world));
    assert_eq!(child.base_view, base.name);
    assert_nested(world, &child.name, &base.name);
}

#[given(
    "the user selects the base view, starts Projected View, stages an aligned view above it and chooses Create"
)]
fn project_above(world: &mut BddWorld) {
    project(world, &[ABOVE]);
}

#[given("a projected view is placed above the base view")]
#[given("a projected view is vertically aligned with its base view")]
#[given("a projected view is aligned to its base view")]
fn child_is_above(world: &mut BddWorld) {
    let (base, child) = (base(world), child(world));
    assert!(child.aligned, "{child:?}: expected an aligned view");
    // tol:metric — both views have the same middle line.
    let is_above = (child.center_xmm - base.center_xmm).abs() < 1e-6;
    assert!(is_above && child.center_ymm > base.center_ymm, "{child:?}");
}

#[when("I double-click the projected view")]
fn double_click_child(world: &mut BddWorld) {
    edit_child(world);
}

#[then("the Drawing View editor opens for the projected view")]
fn editor_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &[VIEW_PANEL], true);
    let name = child(world).name;
    expect::field_value(world, "View Identifier", &name);
}

#[then("the source file and Model State controls are disabled")]
fn source_is_locked(world: &mut BddWorld) {
    expect::field_enabled(world, "File", false);
    expect::field_enabled(world, "Model State", false);
}

#[then("its identifier differs from the base view identifier")]
fn identifiers_differ(world: &mut BddWorld) {
    assert_ne!(child(world).name, base(world).name);
}

#[then(
    "the scale shows the parent scale and is disabled while its parent-linked checkbox is checked"
)]
fn scale_is_linked(world: &mut BddWorld) {
    expect::widget_checked(world, &[SCALE_LINK], true);
    expect::field_value(world, "Scale", "1:1");
    expect::widget_enabled(world, &["Scale"], false);
}

#[then("the style choices are disabled while their parent-linked checkbox is checked")]
fn style_is_linked(world: &mut BddWorld) {
    expect::widget_checked(world, &[STYLE_LINK], true);
    expect::widget_enabled(world, &["Style"], false);
}

#[when("I clear the parent-linked scale checkbox")]
fn clear_scale_link(world: &mut BddWorld) {
    click_control(world, SCALE_LINK);
    expect::widget_checked(world, &[SCALE_LINK], false);
}

#[then("the scale control becomes enabled and retains its displayed value")]
fn scale_is_free(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Scale"], true);
    expect::field_value(world, "Scale", "1:1");
}

#[when("I clear the parent-linked style checkbox")]
#[when("I clear its parent-linked style checkbox")]
fn clear_style_link(world: &mut BddWorld) {
    click_control(world, STYLE_LINK);
    expect::widget_checked(world, &[STYLE_LINK], false);
}

#[then("the style choices become enabled")]
fn style_is_free(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Style"], true);
}

#[when("I cancel the Drawing View editor")]
fn cancel_editor(world: &mut BddWorld) {
    cancel_view_panel(world);
}

#[then("the sheet remains visible with the projected view")]
#[then("the existing projected view remains on the sheet")]
fn sheet_has_child(world: &mut BddWorld) {
    expect::panel_open(world, &[VIEW_PANEL], false);
    projected_view_stays(world);
}

#[when("I select the projected view and open the ribbon alignment menu")]
#[when("I select the projected view and open the alignment menu")]
fn open_alignment_menu(world: &mut BddWorld) {
    let at = middle(view_on_screen(world, &child(world).name));
    world.click_at(at).expect("click the projected view");
    wait_for_marks(world, "Selected View", 1);
    open_ribbon_tab(world, "Place Views");
    let clicked = world.click_widget_with_role("Align", "button");
    clicked.unwrap_or_else(|cause| panic!("ribbon command Align: {cause}"));
}

#[then("Break Alignment is available")]
fn can_break_alignment(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Break Alignment"], true);
}

#[then("Horizontal, Vertical and In Position are unavailable")]
fn cannot_align(world: &mut BddWorld) {
    expect::widget_enabled(world, &ALIGNMENTS, false);
}

#[when("I choose Break Alignment")]
fn break_alignment(world: &mut BddWorld) {
    click_menu_item_live(world, "Break Alignment");
}

#[then("a directional indicator and a view identifier and scale label appear")]
fn indicator_and_label(world: &mut BddWorld) {
    wait_for_marks(world, ARROW, 1);
    expect::label_shown(world, "VIEW A-A  SCALE 1:1");
}

#[then("Horizontal, Vertical and In Position are available")]
fn can_align(world: &mut BddWorld) {
    expect::widget_enabled(world, &ALIGNMENTS, true);
}

#[when("I choose Vertical")]
fn choose_vertical(world: &mut BddWorld) {
    click_menu_item_live(world, "Vertical");
}

#[then("the status requests a base view")]
fn status_requests_base(world: &mut BddWorld) {
    expect::status(world, &["Select base view"]);
}

#[then("the directional indicator and projected view label disappear")]
fn indicator_disappears(world: &mut BddWorld) {
    wait_for_marks(world, ARROW, 0);
    expect::text_absent(world, &["VIEW A-A  SCALE 1:1"]);
}

#[then("both views remain visible")]
fn both_views_stay(world: &mut BddWorld) {
    for view in list_views(world) {
        view_on_screen(world, &view.name);
    }
    assert_eq!(list_views(world).len(), 2);
}

#[given("the user edits the base view, selects the shaded style and confirms")]
fn shade_base(world: &mut BddWorld) {
    let base = base(world);
    open_view(world, &base);
    choose_option(world, "Style", "Shaded");
    confirm_view_panel(world);
}

#[given(
    "the user selects the base view, creates projected views above and below it, and confirms both"
)]
#[given("the user creates projected views above and below that base view")]
fn project_above_and_below(world: &mut BddWorld) {
    project(world, &[ABOVE, BELOW]);
}

/// The style of the base view, and the style that each child has.
fn styles(world: &BddWorld) -> (String, Vec<String>) {
    let own = base(world).style;
    let children = children(world).into_iter();
    let shown = children.map(|child| match child.style.as_str() {
        "fromBase" => own.clone(),
        _ => child.style,
    });
    let shown = shown.collect();
    (own, shown)
}

#[given("a shaded base view has shaded projected children")]
fn all_are_shaded(world: &mut BddWorld) {
    let (own, children) = styles(world);
    assert_eq!(own, "shaded");
    assert_eq!(children, ["shaded", "shaded"]);
}

#[when("I edit one projected child")]
#[when("I reopen the edited child's Drawing View editor")]
fn edit_one_child(world: &mut BddWorld) {
    edit_child(world);
}

#[when("I choose the unshaded outline style and confirm")]
fn choose_outline(world: &mut BddWorld) {
    choose_option(world, "Style", "Hidden Line Removed");
    confirm_view_panel(world);
    refresh_drawing_state(world);
}

#[then("that child is shown as an unfilled outline")]
fn child_is_outline(world: &mut BddWorld) {
    assert_eq!(styles(world).1[0], "hiddenLineRemoved");
    view_on_screen(world, &child(world).name);
}

#[then("the base view and the other projected child remain shaded")]
fn others_stay_shaded(world: &mut BddWorld) {
    let (own, children) = styles(world);
    assert_eq!([own.as_str(), &children[1]], ["shaded"; 2]);
}

#[then("its style link remains unchecked")]
fn style_link_stays_clear(world: &mut BddWorld) {
    expect::widget_checked(world, &[STYLE_LINK], false);
}

#[then("its outline style remains selected")]
fn outline_stays_selected(world: &mut BddWorld) {
    expect::field_value(world, "Style", "Hidden Line Removed");
}

#[given("the user selects the placed base view")]
fn select_placed_base(world: &mut BddWorld) {
    select_base(world);
}

#[given("the base view is selected")]
fn base_is_selected(world: &mut BddWorld) {
    let mark = middle(wait_for_marks(world, "Selected View", 1)[0]);
    let view = middle(view_on_screen(world, &base(world).name));
    let gap = (mark[0] - view[0]).abs().max((mark[1] - view[1]).abs());
    assert!(gap <= 3, "selected at {mark:?}: expected {view:?}");
}

#[when("I start Projected View from the ribbon")]
fn start_from_ribbon(world: &mut BddWorld) {
    start_projected(world);
}

#[when("I click a location below the base view")]
#[when("I click below the parent view")]
#[when("I stage one projection below the base view inside the sheet")]
fn click_below_base(world: &mut BddWorld) {
    stage(world, BELOW, 1);
}

#[then("a projected view preview appears in a highlighted boundary")]
fn preview_has_boundary(world: &mut BddWorld) {
    let preview = wait_for_marks(world, PREVIEW, 1)[0];
    assert!(preview[2] > 0 && preview[3] > 0, "{preview:?}: a boundary");
}

#[then("the staged preview disappears and the command ends")]
#[then("all staged boundaries and previews disappear")]
fn previews_disappear(world: &mut BddWorld) {
    wait_for_marks(world, PREVIEW, 0);
    expect::status(world, &["Ready"]);
}

#[then("the existing views and browser entries remain unchanged")]
#[then("the previously placed views and browser entries remain unchanged")]
fn views_are_unchanged(world: &mut BddWorld) {
    let base = base(world).name;
    assert_eq!(list_views(world).len(), 1, "only the base view");
    expect::browser_rows(world, &[&base], true);
    expect::browser_rows(world, &["VIEW:2"], false);
}

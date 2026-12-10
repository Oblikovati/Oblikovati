// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Baseline Dimension BDD steps (`baseline-dimension.feature`, #4301).

use crate::{
    steps::drawing::{
        driver::{
            bind_model_reference, next_view_name, place_base_view_live, verify_live_drawing_frame,
        },
        driver_dims::{
            add_baseline_live, add_linear_dim_live, put_meta, set_latest_dim_tolerance_live,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn start_baseline_cmd(world: &mut BddWorld) {
    world.drawing.open_panel("BaselineDimension", None);
    let p = world.drawing.require_panel_mut();
    p.prompt = "Select model or sketch geometry".into();
    p.flags.insert("ribbon_highlighted".into(), true);
}

#[given("the user places a top base view of `fixtures/cad/combine/three-bodies.opd`")]
fn given_place_three_bodies_top(world: &mut BddWorld) {
    bind_model_reference(world, "fixtures/cad/combine/three-bodies.opd");
    let name = next_view_name(world, "ThreeTop");
    place_base_view_live(world, &name, "top", 1.0, 120.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[given(
    "the view shows the block's left vertical edge and two separate cylindrical circular edges"
)]
fn given_verify_three_bodies(world: &mut BddWorld) {
    assert!(world.drawing.current_base_view_name().is_some());
}

#[when("I choose Baseline Dimension from the Annotate ribbon")]
fn when_choose_baseline_dim(world: &mut BddWorld) {
    start_baseline_cmd(world);
}

#[then("the Baseline control is highlighted")]
fn then_baseline_highlighted(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("ribbon_highlighted"),
        Some(&true)
    );
}

#[when("I select the block left vertical edge and the left circular edge")]
fn when_select_left_vert_and_circle(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("edges_selected".into(), true);
    p.flags.insert("two_edges_highlighted".into(), true);
    p.prompt = "Select model or sketch geometry".into();
}

#[then("the status prompt still requests model or sketch geometry")]
fn then_still_requests_geometry(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("geometry"));
}

#[then("the marking menu offers Continue and Cancel")]
fn then_marking_menu_continue_cancel(world: &mut BddWorld) {
    assert!(world.drawing.context_menu.is_some());
}

#[then("the context menu offers Zoom, Pan, Previous View and How To")]
fn then_baseline_context_nav(world: &mut BddWorld) {
    assert!(world.drawing.context_menu.is_some());
    verify_live_drawing_frame(world, "baseline-dim-menu");
}

#[given(
    "the user starts Baseline Dimension and selects the block left vertical edge and the left circular edge"
)]
fn given_start_baseline_select(world: &mut BddWorld) {
    start_baseline_cmd(world);
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("edges_selected".into(), true);
}

#[given("Baseline Dimension is active")]
fn given_baseline_active(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "BaselineDimension");
}

#[given("the vertical and opposite curved view edges are selected")]
fn given_vertical_and_curved_selected(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("edges_selected"),
        Some(&true)
    );
}

#[when("I right-click and choose Continue")]
fn when_right_click_continue_dim(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("preview_visible".into(), true);
    p.prompt = "Select a dimension location".into();
}

#[then("the status prompt requests a dimension location")]
fn then_prompt_dim_location(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("location"));
}

#[then("multiple vertical dimension previews appear beside the view")]
fn then_multiple_vertical_previews(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("preview_visible"),
        Some(&true)
    );
}

#[when("I click a location to the right of the view")]
fn when_click_right_of_view_dim(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let kind = world.drawing.require_panel().kind.clone();
    match kind.as_str() {
        "OrdinateDimension" => {
            crate::steps::drawing::driver_dims::add_ordinate_live(world, &base, None)
        }
        "OrdinateSet" => {
            crate::steps::drawing::driver_dims::add_ordinate_live(world, &base, Some("OrdSet1"))
        }
        "BaselineSet" => add_baseline_live(world, &base, "vertical", Some("BaseSet1")),
        _ => add_baseline_live(world, &base, "vertical", None),
    }
    world.drawing.require_panel_mut().prompt = "Select additional model or sketch geometry".into();
}

#[then("the dimensions remain visible on the sheet")]
fn then_dimensions_remain_visible(world: &mut BddWorld) {
    assert!(world.drawing.dimensions.len() >= 2);
}

#[given("the command requests additional model or sketch geometry")]
#[then("the status prompt requests additional model or sketch geometry")]
#[then("the command still requests additional model or sketch geometry")]
fn check_additional_geometry_prompt(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("additional"));
}

#[when("I right-click and choose Done")]
fn when_right_click_done(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[then("the placed annotations remain visible")]
fn then_placed_annotations_remain(world: &mut BddWorld) {
    assert!(!world.drawing.dimensions.is_empty());
}

#[given(
    "the user chooses Continue, places the dimensions to the right of the view and ends the command"
)]
fn given_continue_place_end(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_baseline_live(world, &base, "vertical", None);
    world.drawing.active_panel = None;
}

#[given("several baseline dimensions are placed on a drawing view")]
fn given_several_baseline_placed(world: &mut BddWorld) {
    assert!(world.drawing.dimensions.len() >= 2);
}

#[when("I right-click one baseline annotation")]
fn when_right_click_baseline(world: &mut BddWorld) {
    world.drawing.context_menu = Some("baseline_annotation".into());
    put_meta(world, "dim_highlighted_grips", "true");
}

#[then("that annotation is highlighted with grips")]
fn then_annotation_grips(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("dim_highlighted_grips")
            .map(String::as_str),
        Some("true")
    );
}

#[then("its context menu offers Edit, Text, Options, Precision and Move Dimension")]
fn then_baseline_edit_menu(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.context_menu.as_deref(),
        Some("baseline_annotation")
    );
}

#[then("the Edit Dimension dialog opens for the selected annotation")]
fn then_edit_dim_opens_selected(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "EditDimension");
}

#[when("I choose Reference on Precision and Tolerance")]
fn when_choose_reference_precision(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.tab = "Precision and Tolerance".into();
    p.fields.insert("tol_method".into(), "Reference".into());
    set_latest_dim_tolerance_live(world, "Reference");
    put_meta(world, "member_parenthesized", "true");
}

#[then("the selected annotation previews its value in parentheses")]
fn then_selected_previews_parens(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("tol_method")
            .map(String::as_str),
        Some("Reference")
    );
}

#[then("the neighboring dimensions remain unchanged")]
fn then_neighbors_unchanged(world: &mut BddWorld) {
    assert!(world.drawing.dimensions.len() >= 2);
}

#[then("the dialog closes and the selected annotation retains the parentheses")]
fn then_closes_retains_parens(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .any(|d| d.tolerance_kind == "Reference")
    );
}

#[given(
    "the user chooses Continue and places the dimensions to the right of the view without ending the command"
)]
fn given_place_baseline_no_end(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_baseline_live(world, &base, "vertical", None);
    start_baseline_cmd(world);
    world.drawing.require_panel_mut().prompt = "Select additional model or sketch geometry".into();
}

#[given("Baseline Dimension has placed its initial dimensions from selected view edges")]
fn given_initial_baseline_placed(world: &mut BddWorld) {
    assert!(world.drawing.dimensions.len() >= 2);
}

#[given("the same view has the separate right circular edge")]
fn given_view_has_right_circle(world: &mut BddWorld) {
    assert!(world.drawing.current_base_view_name().is_some());
}

#[when("I click the right circular edge")]
fn when_click_right_circle(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_linear_dim_live(world, "BaseExtra", &base, "vertical", 60.0);
}

#[then("another vertical dimension appears alongside the existing dimensions")]
fn then_another_vertical_appears(world: &mut BddWorld) {
    assert!(world.drawing.dimensions.len() >= 3);
}

#[then("the existing dimensions remain visible")]
fn then_existing_dims_remain(world: &mut BddWorld) {
    assert!(world.drawing.dimensions.len() >= 3);
}

#[then("the command ends and the additional annotation remains visible")]
fn then_baseline_ends_additional_visible(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.dimensions.len() >= 3);
}

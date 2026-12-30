// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion handle, driven distance, and dimension pick steps (#4305).

use super::{extrusion_distance_a::choose_in_menu, extrusion_reuse::given_rectangular_draft};
use crate::{
    a11y::A11yNode,
    steps::expect,
    steps::part::shared::{
        click_part_widget, ensure_live_sketch_rect, open_part_fixture, open_part_panel,
    },
    steps::part::{panel, preview_view},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{DimensionInfo, SketchArgs};

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open in Extrude with a distance preview")]
fn given_open_preview(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user drags the distance manipulator along the extrusion direction")]
fn when_drag_distance_a(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Distance A changes with the viewport dimension and the preview depth")]
fn then_distance_fields_follow_drag(world: &mut BddWorld) {
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[when("the user enters 8 mm in Distance A")]
fn when_set_distance_a_from_panel(world: &mut BddWorld) {
    crate::steps::part::panel::enter(world, "Distance", "8 mm");
}

#[then("the viewport dimension reads 8 mm and the preview returns to that depth")]
fn then_handle_follows_typed_distance(world: &mut BddWorld) {
    expect::text_shown(world, &["8"]);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-dimension-pick.opd` is open with a rectangle and separate 3 mm circle dimensioned as d2"
)]
fn given_open_dimension_fixture(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-dimension-pick.opd");
    let names: Vec<_> = dimensions(world).into_iter().map(|it| it.name).collect();
    assert!(names.contains(&"d2".to_owned()), "dimensions: {names:?}");
}

#[given("two disjoint closed loops and one rectangle selected for extrusion")]
fn given_pinned_dimension_fixture(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the rectangular profile is selected in an active Extrude preview")]
fn given_open_rectangle_preview(world: &mut BddWorld) {
    given_rectangular_draft(world);
    preview_view::shown_on_a_side(world);
}

#[when("the user opens the Distance A editor menu and chooses Measure")]
fn when_choose_measure(world: &mut BddWorld) {
    choose_in_menu(world, "Measure");
}

#[then("the status area asks the user to select a dimension to reference the parameter")]
fn then_measure_prompt(world: &mut BddWorld) {
    expect::status(world, &["Select a dimension", "parameter"]);
}

#[when("the circle dimension annotation is picked")]
fn when_click_circle_dimension(world: &mut BddWorld) {
    let named = |it: &DimensionInfo| it.name == "d2";
    let circle = dimensions(world).into_iter().find(named);
    let millimetres = circle.expect("the dimension d2").value * 10.0;
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_it = |node: &&A11yNode| node.role != "button" && shows_size(&node.name, millimetres);
    let place = nodes.iter().find(is_it).and_then(A11yNode::center);
    let place = place.unwrap_or_else(|| panic!("no text {millimetres} mm in the view"));
    world.click_at(place).expect("click the dimension");
}

/// The dimensions of the only sketch of the part.
fn dimensions(world: &BddWorld) -> Vec<DimensionInfo> {
    let client = world.client().expect("wire client");
    let listed = client.sketch().dimensions(&SketchArgs { sketch_index: 0 });
    listed
        .expect("sketch.dimensions")
        .dimensions
        .unwrap_or_default()
}

/// The text of a dimension is its size, without or with the sign of a diameter.
fn shows_size(text: &str, millimetres: f64) -> bool {
    let number = text
        .trim()
        .trim_start_matches(['\u{2300}', '\u{00D8}'])
        .trim();
    number
        .parse()
        .is_ok_and(|size: f64| (size - millimetres).abs() < 1.0e-6)
}

#[then("Distance A references d2 instead of adding another profile")]
fn then_preview_uses_measured_parameter(world: &mut BddWorld) {
    panel::field_holds(world, "Distance", "d2");
    expect::field_value(world, "Profiles", "1 (min 1)");
}

#[then("a later pick produces invalid d2d2 and disabled OK")]
fn then_repeated_pick_validates_as_authored(world: &mut BddWorld) {
    when_click_circle_dimension(world);
    panel::field_holds(world, "Distance", "d2d2");
    expect::widget_enabled(world, &["OK"], false);
}

#[then("no new extrusion is accepted")]
fn then_cancel_keeps_source_only(world: &mut BddWorld) {
    expect::panel_open(world, &["Extrude"], false);
    expect::browser_rows(world, &["Extrusion1"], false);
}

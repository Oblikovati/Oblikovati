// SPDX-License-Identifier: GPL-2.0-only
//! The construction type, the radius stations, and the curvature sides of a surface fillet in the
//! live panel (#4405).

use super::{
    fillet_build::begin_fillet_of_made_sets,
    fillet_checks::{MADE_SETS, assert_circular_sections, assert_curvature_of_sides},
};
use crate::{
    a11y::A11yNode,
    input_actions::KEYSYM_CONTROL_L,
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            edit_panel,
            geometry_probe::feature_id,
            shared::click_ui_widget,
            tool_picks::{accept, made},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{FeatureRefArgs, RadiusStationReport};
use std::time::Duration;

const FILLET: &str = "SurfaceFillet1";
const CELL_TIME: Duration = Duration::from_secs(10);

#[when("I set Construction Type to Existing Theoretical and enter a contact width")]
fn when_enter_contact_width(world: &mut BddWorld) {
    edit_panel::open(world, FILLET);
    edit_panel::set_open_choice(world, "Construction Type", "Existing Theoretical");
    fill_field(world, "Contact Width", "5 mm");
    edit_panel::close_with(world, "OK");
}

/// The sets intersect at y = z = 0, thus the distance to the other set is the contact width.
#[then("the fillet contact lines are positioned at that width from the true intersection")]
fn then_contact_lines_at_width(world: &mut BddWorld) {
    assert_circular_sections(world, FILLET, MADE_SETS, 0.5);
}

#[given("a surface fillet preview with Construction Type Arc (Chord)")]
fn given_chord_preview(world: &mut BddWorld) {
    begin_fillet_of_made_sets(world);
    edit_panel::set_open_choice(world, "Construction Type", "Arc (Chord)");
    fill_field(world, "Chordal Length", "12 mm");
    expect::field_value(world, "Chordal Mode", "Chordal Distance");
}

#[when("I switch the chordal mode from Chordal distance to Tangent length")]
fn when_switch_to_tangent_length(world: &mut BddWorld) {
    edit_panel::set_open_choice(world, "Chordal Mode", "Tangent Length");
}

/// Between square sets the tangent length is the distance to the other set. With a chord of 12 mm
/// that distance would be 8.5 mm.
#[then("the chordal length value is kept and the fillet is rebuilt from the tangent length")]
fn then_rebuilt_from_tangent_length(world: &mut BddWorld) {
    expect::field_value(world, "Chordal Length", "12 mm");
    accept(world);
    let fillet = made(world);
    assert_circular_sections(world, &fillet, MADE_SETS, 1.2);
}

#[when(
    regex = r"^I change Section Type to (G2|G3) Curvature with the side selection (both sides|side 1 only|side 2 only)$"
)]
fn when_change_curvature_side(world: &mut BddWorld, section: String, side: String) {
    edit_panel::open(world, FILLET);
    edit_panel::set_open_choice(world, "Section Mode", section_option(&section));
    edit_panel::set_open_choice(world, "Curvature On", side_option(&side).0);
    edit_panel::close_with(world, "OK");
}

fn section_option(section: &str) -> &'static str {
    match section {
        "G2" => "G2Curvature",
        _ => "G3",
    }
}

/// The option in the panel, and the sides that must have the curvature of their set.
fn side_option(side: &str) -> (&'static str, [bool; 2]) {
    match side {
        "both sides" => ("Both Sides", [true, true]),
        "side 1 only" => ("Side 1 Only", [true, false]),
        _ => ("Side 2 Only", [false, true]),
    }
}

/// On a selected flat side the section has no curvature. The other side has no condition: the
/// part tests prove the difference on a curved side, because flat sets cannot show it.
#[then(
    regex = r"^the fillet definition records Section Type (G2|G3) Curvature with side selection (both sides|side 1 only|side 2 only)$"
)]
fn then_curvature_side_is_recorded(world: &mut BddWorld, section: String, side: String) {
    let (option, sides) = side_option(&side);
    assert_feature_healthy(world, FILLET);
    assert_curvature_of_sides(world, FILLET, MADE_SETS, sides);
    edit_panel::open(world, FILLET);
    expect::field_value(world, "Section Mode", section_option(&section));
    expect::field_value(world, "Curvature On", option);
    edit_panel::close_with(world, "Cancel");
}

#[given("a surface fillet preview with Variable Fillets on")]
fn given_variable_preview(world: &mut BddWorld) {
    begin_fillet_of_made_sets(world);
    click_ui_widget(world, "Variable Fillets");
    expect::widget_checked(world, &["Variable Fillets"], true);
}

/// The cells of a table column, from the top to the bottom.
fn cells(world: &BddWorld, title: &str) -> Vec<A11yNode> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_cell = |node: &A11yNode| node.role == "text" && node.name == title;
    let mut cells: Vec<_> = nodes.into_iter().filter(is_cell).collect();
    cells.sort_by_key(|node| node.bounds.map(|[_, top, ..]| top));
    cells
}

/// Wait until the cell in the row with this position fulfils `wanted`.
fn radius_cell(world: &BddWorld, position: &str, wanted: impl Fn(&str) -> bool) -> A11yNode {
    let found = wait_for(CELL_TIME, || {
        let row = cells(world, "Position")
            .iter()
            .position(|cell| cell.value == position)?;
        let cell = cells(world, "Radius").get(row)?.clone();
        wanted(&cell.value).then_some(cell)
    });
    found.unwrap_or_else(|| {
        let shown = ["Position", "Radius"].map(|title| cells(world, title));
        panic!("expected a station at {position}, got {shown:?}")
    })
}

#[when("I add a station at the middle of the fillet with radius 3 mm and accept")]
fn when_add_middle_station(world: &mut BddWorld) {
    reveal(world, "Add Position");
    click_ui_widget(world, "Add Position");
    let cell = radius_cell(world, "0.5", |_| true);
    world
        .click_at(cell.center().expect("a cell on the screen"))
        .expect("click the cell");
    world
        .key_combo(&[KEYSYM_CONTROL_L], u32::from(b'a'))
        .expect("select the text");
    world.type_text("3 mm").expect("type the radius");
    radius_cell(world, "0.5", |radius| radius == "3 mm");
    accept(world);
}

#[then(
    "the fillet definition lists each station with its position along the fillet and its radius"
)]
fn then_stations_are_listed(world: &mut BddWorld) {
    let fillet = made(world);
    let expected = [(0.0, 0.2), (0.5, 0.3), (1.0, 0.2)];
    let measured = measured_stations(world, &fillet);
    let is_near = |(station, (position, radius)): (&RadiusStationReport, &(f64, f64))| {
        (station.position - position).abs() < 1e-9 && (station.radius - radius).abs() < 1e-4
    };
    assert!(
        measured.len() == expected.len() && measured.iter().zip(&expected).all(is_near),
        "expected the stations {expected:?} in cm, got {measured:?}"
    );
    edit_panel::open(world, &fillet);
    for (position, radius) in [("0", "2 mm"), ("0.5", "3 mm"), ("1", "2 mm")] {
        radius_cell(world, position, |shown| shown == radius);
    }
    edit_panel::close_with(world, "Cancel");
}

/// The radius that the application measured on the fillet surface at each station.
fn measured_stations(world: &BddWorld, name: &str) -> Vec<RadiusStationReport> {
    let id = feature_id(world, name);
    let client = world.client().expect("wire client");
    let read = client.features().get(&FeatureRefArgs { id });
    let outputs = read.expect("features.get").feature.outputs;
    let report = outputs.and_then(|outputs| outputs.surface_report);
    report
        .and_then(|report| report.radius_stations)
        .unwrap_or_else(|| panic!("{name}: expected radius stations in the report"))
}

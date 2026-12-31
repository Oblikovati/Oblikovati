// SPDX-License-Identifier: GPL-2.0-only
//! The crown of a chamfer and the explicit span rule of a surface fillet in the live panel (#4405).

use super::{
    fillet_build::begin_fillet_of_made_sets,
    fillet_checks::{MADE_SETS, section_edges},
};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            edit_panel,
            geometry_probe::{Point3, distance, edge_samples},
            shared::click_ui_widget,
            tool_picks::{accept, made},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// Largest error of a crown, in cm (0.01 mm).
const CROWN_CM: f64 = 1e-3;

#[given("a surface fillet preview with Section Type G0 Chamfer")]
fn given_chamfer_preview(world: &mut BddWorld) {
    begin_fillet_of_made_sets(world);
    edit_panel::set_open_choice(world, "Section Mode", "Chamfer");
}

#[when(regex = "^I set Crown Mode to (Proportional|Absolute)$")]
fn when_set_crown_mode(world: &mut BddWorld, mode: String) {
    edit_panel::set_open_choice(world, "Crown Mode", &mode);
}

#[then("the crown value field accepts a fraction of the section")]
fn then_crown_is_a_fraction(world: &mut BddWorld) {
    fill_field(world, "Crown Fraction", "0.1");
    assert_crown(world, |width| 0.1 * width);
}

#[then("the crown value field accepts a length in document units")]
fn then_crown_is_a_length(world: &mut BddWorld) {
    fill_field(world, "Crown Height", "2 mm");
    assert_crown(world, |_| 0.2);
}

/// Accept the panel. The middle of each section must then be `height(width)` cm from the straight
/// line between the contact lines, toward the intersection of the sets (y = z = 0).
fn assert_crown(world: &mut BddWorld, height: impl Fn(f64) -> f64) {
    accept(world);
    let fillet = made(world);
    assert_feature_healthy(world, &fillet);
    for index in section_edges(world, &fillet, MADE_SETS) {
        let places = edge_samples(world, &fillet, index, 3);
        let expected = height(distance(places[0], places[2]));
        let found = rise([places[0], places[1], places[2]]);
        assert!(
            (found - expected).abs() <= CROWN_CM,
            "{fillet}, section {places:?}: expected a crown of {expected} cm, got {found}"
        );
    }
}

/// How much nearer to the X axis the middle of a section is than the middle of its chord.
fn rise([start, middle, end]: [Point3; 3]) -> f64 {
    let to_axis = |[_, y, z]: Point3| y.hypot(z);
    let straight = std::array::from_fn(|axis| 0.5 * (start[axis] + end[axis]));
    to_axis(straight) - to_axis(middle)
}

#[given(
    "an accepted surface fillet with Explicit Control on, the span rule Maximum and maximum spans 37"
)]
fn given_fillet_with_span_rule(world: &mut BddWorld) {
    begin_fillet_of_made_sets(world);
    reveal(world, "Explicit Control");
    click_ui_widget(world, "Explicit Control");
    reveal(world, "Spans");
    edit_panel::set_open_choice(world, "Span Rule", "Maximum");
    fill_field(world, "Spans", "37");
    accept(world);
    let fillet = made(world);
    assert_feature_healthy(world, &fillet);
}

#[then("Explicit Control is on with the span rule Maximum and maximum spans 37")]
fn then_span_rule_is_kept(world: &mut BddWorld) {
    reveal(world, "Spans");
    expect::widget_checked(world, &["Explicit Control"], true);
    expect::field_value(world, "Span Rule", "Maximum");
    expect::field_value(world, "Spans", "37");
}

#[cfg(test)]
mod tests {
    use super::rise;

    #[test]
    fn a_section_that_bows_to_the_corner_has_a_positive_rise() {
        let (start, end) = ([5.0, 1.0, 0.0], [5.0, 0.0, 1.0]);
        assert!(rise([start, [5.0, 0.4, 0.4], end]) > 0.1);
        assert!(rise([start, [5.0, 0.6, 0.6], end]) < -0.1);
    }
}

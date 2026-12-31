// SPDX-License-Identifier: GPL-2.0-only
//! Fit Curve: the application has it as the operation Rebuild of Edit Curve (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::notes::{recall, remember},
            edit_panel::{self, set_open_choice},
            geometry_probe::{Point3, distance, edge_degree, edge_samples, edge_spans, points},
            shared::create_cv_curve,
            tool_picks::{accept, begin, made, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SECTION: &str = "CrossSection";
const DEVIATION: &str = "Achieved Deviation";
const PLACES: usize = 201;
const MM_PER_CM: f64 = 10.0;
/// The panel shows the length with three digits after the point, in mm.
const SHOWN_MM: f64 = 1e-3;

/// A wave of 1 cm with a CV at each 5 mm, which one span cannot follow.
#[given("a dense curve from a cross-section")]
fn given_dense_section(world: &mut BddWorld) {
    let point = |step: i32| -> Point3 {
        let x = 0.5 * f64::from(step);
        [x, x.sin(), 0.0]
    };
    create_cv_curve(world, SECTION, &(0..24).map(point).collect::<Vec<_>>());
}

#[when("I fit a degree 5 curve with one span")]
fn when_fit_one_span(world: &mut BddWorld) {
    begin(world, "Surface.EditCurve");
    set_open_choice(world, "Operation", "Rebuild");
    // The fit replaces its input, thus the shape of the input is read before it.
    let places = edge_samples(world, SECTION, 0, PLACES);
    remember(world, SECTION, &places.concat());
    pick_edge_near(world, "Curve", places[PLACES / 2]);
    fill_field(world, "Degree", "5");
    fill_field(world, "Spans", "1");
    accept(world);
}

/// Largest distance from a place to the nearest place of the other list. The closest-point query of
/// the wire is not the measure here: it looks around one of 64 samples only, and on this wave it
/// gives a farther place for some points.
fn farthest(from: &[Point3], to: &[Point3]) -> f64 {
    let nearest = |at: &Point3| {
        to.iter()
            .map(|other| distance(*at, *other))
            .fold(f64::INFINITY, f64::min)
    };
    from.iter().map(nearest).fold(0.0, f64::max)
}

/// The reported number is not less than the distance of places on the input.
#[then("a single-span degree 5 curve is created and its deviation from the input is reported")]
fn then_fit_reports_deviation(world: &mut BddWorld) {
    let fitted = made(world);
    let shape = [
        edge_degree(world, &fitted, 0),
        edge_spans(world, &fitted, 0),
    ];
    assert_eq!(shape, [5, 1], "degree and spans of {fitted:?}");
    let places = points(Some(recall(world, SECTION)));
    let measured = farthest(&places, &edge_samples(world, &fitted, 0, 4001)) * MM_PER_CM;
    edit_panel::open(world, &fitted);
    reveal(world, DEVIATION);
    let shown = expect::number_in_field(world, DEVIATION);
    edit_panel::close_with(world, "Cancel");
    assert!(
        measured > 1.0 && (measured - SHOWN_MM..1.02 * measured).contains(&shown),
        "shown {shown} mm, measured {measured} mm"
    );
}

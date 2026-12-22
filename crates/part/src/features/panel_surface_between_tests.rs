// SPDX-License-Identifier: GPL-2.0-only
//! The offset, bridge, and fill panels use the surfaces that the user selects (#4308).
use super::{
    PartFeatureKind as Kind,
    args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use crate::{
    feature::{
        part::PartFeatureDefinition as Definition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    surfacing::tool_contract::ContinuityOrder,
};
use serde_json::json;

/// A flat 6 x 6 cm surface with its first corner at `x`, `z`; gives its body selector.
fn add_surface(part: &mut Fixture, x: f64, z: f64) -> String {
    let point = |x: f64, y: f64, z: f64| json!([x, y, z]);
    let row = |y: f64| {
        json!([
            point(x, y, z),
            point(x + 2.0, y, z),
            point(x + 4.0, y, z),
            point(x + 6.0, y, z)
        ])
    };
    part.add(
        "networkSurface",
        json!({ "uCurves": [row(0.0), row(2.0), row(4.0), row(6.0)] }),
    );
    format!(
        "body:{}",
        part.doc.features().features().last().unwrap().id().0
    )
}

fn surfacing(part: &Fixture) -> &SurfacingFeatureDefinition {
    match part.last() {
        Definition::Surfacing(surface) => surface,
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_offset_uses_the_selected_surface_and_not_the_newest() {
    let mut part = fixture();
    let low = add_surface(&mut part, 0.0, 0.0);
    add_surface(&mut part, 0.0, 9.0);
    let values = [("surfaces", selected([&low])), ("distance", typed("20 mm"))];
    part.panel(Kind::SurfaceOffset, &values);
    let SurfacingOperation::SurfaceOffset {
        base_surface,
        distance,
    } = surfacing(&part).operation()
    else {
        panic!("{:?}", part.last());
    };
    assert_eq!((base_surface.eval(0.5, 0.5)[2], *distance), (0.0, 2.0));
}

#[test]
fn a_bridge_joins_the_selected_surfaces_with_its_two_continuities() {
    let mut part = fixture();
    let first = add_surface(&mut part, 0.0, 0.0);
    let second = add_surface(&mut part, 9.0, 1.0);
    add_surface(&mut part, 0.0, 30.0);
    let values = [
        ("surfaces", selected([&first, &second])),
        ("continuityA", chosen("G0")),
        ("continuityB", chosen("G1")),
    ];
    part.panel(Kind::BridgeSurface, &values);
    let SurfacingOperation::FreeformBlend { spec } = surfacing(&part).operation() else {
        panic!("{:?}", part.last());
    };
    let orders = (spec.continuity_a, spec.continuity_b);
    assert_eq!(
        orders,
        (ContinuityOrder::G0Position, ContinuityOrder::G1Tangent)
    );
    assert_eq!(spec.surface_b.eval(0.5, 0.5)[2], 1.0);
}

#[test]
fn a_fill_uses_the_selected_surfaces_around_the_opening() {
    let mut part = fixture();
    let sides = [(0.0, 0.0), (8.0, 0.0), (8.0, 6.0), (0.0, 6.0)];
    let sides = sides.map(|(x, z)| add_surface(&mut part, x, z));
    add_surface(&mut part, 0.0, 60.0);
    let picks = selected([&sides[0], &sides[1], &sides[2], &sides[3]]);
    part.panel(
        Kind::FillSurface,
        &[("surfaces", picks), ("continuity", chosen("G1"))],
    );
    assert_eq!(surfacing(&part).input_refs().body_refs.len(), 4);
}

#[test]
fn a_surface_tool_refuses_a_wrong_number_of_surfaces() {
    let mut part = fixture();
    let first = add_surface(&mut part, 0.0, 0.0);
    let second = add_surface(&mut part, 9.0, 1.0);
    let pair = [("surfaces", selected([&first, &second]))];
    part.assert_panel_refused(Kind::FillSurface, &pair, "three or more");
    let twice = [("surfaces", selected([&first, &first]))];
    part.assert_panel_refused(Kind::BridgeSurface, &twice, "2 different surfaces");
    part.assert_panel_refused(Kind::SurfaceOffset, &pair, "1 different surfaces");
}

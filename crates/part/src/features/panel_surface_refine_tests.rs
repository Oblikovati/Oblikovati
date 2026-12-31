// SPDX-License-Identifier: GPL-2.0-only
//! The fillet, align, rebuild, and fair panels use each of their fields (#4308).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    panel_edit::shown_values,
    shown_fields::is_shown,
    spec::InitialPanelValues,
    surfacing_slices::achieved,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use crate::{
    feature::{
        FeatureId, part::PartFeatureDefinition as Definition, surfacing_feature::SurfacingOperation,
    },
    surfacing::{
        align_rebuild::{AlignModifyMode, AlignSurfaceOptions},
        fillets_blends::SurfaceFilletMode,
        symmetry::SurfaceBoundaryEdge as Edge,
        tool_contract::ContinuityOrder,
    },
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

fn operation(part: &Fixture) -> &SurfacingOperation {
    match part.last() {
        Definition::Surfacing(surface) => surface.operation(),
        other => panic!("{other:?}"),
    }
}

/// A vertical surface on the x = 0 side of the surface of `add_surface(0.0, 0.0)`.
fn add_wall(part: &mut Fixture) -> String {
    let row = |y: f64| json!([[0.0, y, 0.0], [0.0, y, 2.0], [0.0, y, 4.0], [0.0, y, 6.0]]);
    let rows = [row(0.0), row(2.0), row(4.0), row(6.0)];
    part.add("networkSurface", json!({ "uCurves": rows }));
    format!(
        "body:{}",
        part.doc.features().features().last().unwrap().id().0
    )
}

#[test]
fn a_surface_fillet_uses_all_its_fields() {
    let mut part = fixture();
    let floor = part.add_surface(0.0, 0.0);
    let wall = add_wall(&mut part);
    let values = [
        ("surfaces", selected([&floor, &wall])),
        ("radius", typed("8 mm")),
        ("sectionMode", chosen("G2Curvature")),
        ("formFactor", typed("1.2")),
        ("flipNormalB", PanelValue::Toggle(true)),
    ];
    part.panel(Kind::SurfaceFillet, &values);
    let SurfacingOperation::SurfaceFillet { spec } = operation(&part) else {
        panic!("{:?}", part.last());
    };
    assert_eq!(spec.mode, SurfaceFilletMode::G2Curvature);
    assert_eq!((spec.radius, spec.form_factor), (0.8, 1.2));
    assert_eq!((spec.flip_normal_a, spec.flip_normal_b), (false, true));
}

#[test]
fn an_align_moves_the_second_surface_to_the_first() {
    let mut part = fixture();
    let fixed = part.add_surface(0.0, 0.0);
    let moved = part.add_surface(6.5, 0.5);
    let mut values = vec![
        ("surfaces", selected([&fixed, &moved])),
        ("continuity", chosen("G1")),
    ];
    values.push(("modifyMode", chosen("Project")));
    values.push(("tangentScale", typed("1.5")));
    part.panel(Kind::AlignSurface, &values);
    let SurfacingOperation::AlignSurface {
        master_edge,
        slave_edge,
        continuity,
        options,
        ..
    } = operation(&part)
    else {
        panic!("{:?}", part.last());
    };
    assert_eq!((*master_edge, *slave_edge), (Edge::UMax, Edge::UMin));
    assert_eq!(*continuity, ContinuityOrder::G1Tangent);
    let expected = AlignSurfaceOptions {
        modify: AlignModifyMode::Project,
        tangent_scale: 1.5,
        curvature_scale: 1.0,
    };
    assert_eq!(*options, Some(expected));
}

/// The measured continuity is not the requested one: it comes from the result (#4405).
#[test]
fn the_edit_panel_shows_the_continuity_that_an_align_reached() {
    for requested in ["G0", "G3"] {
        let mut part = fixture();
        let dome = add_dome(&mut part, 1.0);
        let moved = part.add_surface(6.5, 0.5);
        let values = [
            ("surfaces", selected([&format!("body:{}", dome.0), &moved])),
            ("continuity", chosen(requested)),
        ];
        part.panel(Kind::AlignSurface, &values);
        let shown = |field| match part.shown(field) {
            PanelValue::Text(text) => text,
            other => panic!("expected a text in {field}, got {other:?}"),
        };
        assert_eq!(shown(achieved::REACHED), requested);
        assert!(shown(achieved::RATE).ends_with("% difference"));
    }
}

#[test]
fn a_rebuild_uses_the_degrees_and_the_spans() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let values = [
        ("surfaces", selected([&surface])),
        ("degreeV", typed("4")),
        ("spansU", typed("3")),
        ("maxDeviation", typed("0.1 mm")),
    ];
    part.panel(Kind::RebuildSurface, &values);
    let SurfacingOperation::RebuildSurface {
        u_degree,
        v_degree,
        u_spans,
        v_spans,
        max_deviation,
        ..
    } = operation(&part)
    else {
        panic!("{:?}", part.last());
    };
    assert_eq!([*u_degree, *v_degree, *u_spans, *v_spans], [3, 4, 3, 2]);
    assert!((max_deviation.unwrap() - 0.01).abs() < 1e-12);
}

#[test]
fn a_fair_uses_the_factor_the_iterations_and_the_directions() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let values = [
        ("surfaces", selected([&surface])),
        ("smoothingFactor", typed("0.3")),
        ("iterations", typed("5")),
        ("smoothV", PanelValue::Toggle(false)),
        ("edgeInfluence", typed("0.5")),
    ];
    part.panel(Kind::FairSurface, &values);
    let SurfacingOperation::FairSurface {
        smoothing_factor,
        iterations,
        smooth_u,
        smooth_v,
        edge_influence,
        ..
    } = operation(&part)
    else {
        panic!("{:?}", part.last());
    };
    assert_eq!(
        (*smoothing_factor, *iterations, *edge_influence),
        (0.3, 5, 0.5)
    );
    assert_eq!((*smooth_u, *smooth_v), (true, false));
}

/// A 6 x 6 cm surface that is `height` cm high in the middle.
fn add_dome(part: &mut Fixture, height: f64) -> FeatureId {
    let z = |i: usize, j: usize| {
        if i % 3 == 0 || j % 3 == 0 {
            0.0
        } else {
            height
        }
    };
    let row = |j: usize| [0, 1, 2, 3].map(|i| [2.0 * i as f64, 2.0 * j as f64, z(i, j)]);
    let rows = [0, 1, 2, 3].map(row);
    part.add("networkSurface", json!({ "uCurves": rows }));
    part.doc.features().features().last().unwrap().id()
}

fn shown_deviation(part: &Fixture) -> f64 {
    match part.shown(achieved::FIELD) {
        PanelValue::Text(text) => text.split(' ').next().unwrap().parse().unwrap(),
        other => panic!("expected a text with a length, got {other:?}"),
    }
}

/// A dome with a feature of `kind` on it.
fn refined_dome(kind: Kind, height: f64) -> (Fixture, FeatureId) {
    let mut part = fixture();
    let dome = add_dome(&mut part, height);
    let source = format!("body:{}", dome.0);
    let mut values = vec![("surfaces", selected([&source]))];
    if kind == Kind::RebuildSurface {
        values.extend([("degreeU", typed("1")), ("degreeV", typed("1"))]);
    }
    part.panel(kind, &values);
    (part, dome)
}

/// The edit panel shows how far the result is from the source as the source is now (#4405).
#[test]
fn the_edit_panel_shows_the_deviation_from_the_current_source() {
    for kind in [Kind::RebuildSurface, Kind::FairSurface] {
        let (mut part, dome) = refined_dome(kind, 1.0);
        let (new, new_dome) = refined_dome(kind, 2.0);
        let before = shown_deviation(&part);
        let higher = new.doc.features().get(new_dome).unwrap().definition();
        part.doc.replace_feature(dome, higher.clone()).unwrap();
        let after = shown_deviation(&part);
        assert!(0.0 < before && before < after, "{before} -> {after}");
        assert_eq!(after, shown_deviation(&new), "as a new feature shows");
    }
}

#[test]
fn the_deviation_is_a_result_and_not_an_input() {
    let mut part = fixture();
    let dome = add_dome(&mut part, 1.0);
    let source = format!("body:{}", dome.0);
    part.panel(Kind::FairSurface, &[("surfaces", selected([&source]))]);
    let id = part.doc.features().features().last().unwrap().id();
    let (_, shown) = shown_values(&part.doc, id).unwrap();
    assert!(is_shown("Surface.Fair", achieved::FIELD, &shown));
    let (doc, eval) = (&mut part.doc, &mut part.eval);
    let changed = PartFeatureSlice::edit_from_panel(doc, eval, id, &shown).unwrap();
    assert!(!changed, "OK without a change is not an edit");
    let new = InitialPanelValues::new();
    assert!(!is_shown("Surface.Fair", achieved::FIELD, &new));
}

#[test]
fn a_surface_pair_and_an_edge_name_must_be_correct() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let twice = [("surfaces", selected([&surface, &surface]))];
    part.assert_panel_refused(Kind::AlignSurface, &twice, "two different surfaces");
    part.assert_panel_refused(Kind::SurfaceFillet, &twice, "two different surfaces");
    let id = part.doc.features().features().last().unwrap().id().0;
    let args = json!({ "masterFeatureId": id, "slaveFeatureId": id, "masterEdgeKey": "left" });
    let error = part.try_add("alignSurface", args).unwrap_err();
    assert!(error.contains("left"), "{error}");
}

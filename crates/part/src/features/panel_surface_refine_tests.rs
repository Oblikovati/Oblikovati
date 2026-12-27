// SPDX-License-Identifier: GPL-2.0-only
//! The fillet, align, rebuild, and fair panels use each of their fields (#4308).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use crate::{
    feature::{part::PartFeatureDefinition as Definition, surfacing_feature::SurfacingOperation},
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

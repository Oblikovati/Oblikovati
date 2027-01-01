// SPDX-License-Identifier: GPL-2.0-only
//! Which surface Align Surface changes, and how its fields follow each other (#4405).
use super::{align_panel::COMMAND, follow_edit};
use crate::features::{
    PartFeatureKind as Kind,
    spec::InitialPanelValues,
    test_args_fixture::{OFF, ON, chosen, fixture, selected},
};
use oblikovati_api::wire::featureargs::KIND_ALIGN_SURFACE;
use oblikovati_parameters::ParameterSheet;
use serde_json::json;

/// The surface that Modify names starts or ends at the edge of the other one.
#[test]
fn modify_names_the_surface_that_moves() {
    for (modify, edge) in [("First", [6.0, 3.0, 0.0]), ("Second", [6.5, 3.0, 0.5])] {
        let mut part = fixture();
        let second = part.add_surface(0.0, 0.0);
        let first = part.add_surface(6.5, 0.5);
        let values = [
            ("surfaces", selected([&first, &second])),
            ("modify", chosen(modify)),
        ];
        part.panel(Kind::AlignSurface, &values);
        assert_eq!(part.shown("modify"), chosen(modify));
        assert_eq!(part.shown("slaveEdge"), chosen("UMin"));
        assert_eq!(part.shown("masterEdge"), chosen("UMax"));
        let there = part.edge(edge);
        let count = part.edges().iter().filter(|(key, _)| *key == there).count();
        assert_eq!((part.body_count(), count), (2, 1), "{modify}");
    }
}

/// A file or a request has names for the roles, and the panel has only the order.
#[test]
fn the_panel_shows_the_slave_of_a_request_as_the_first_surface() {
    let mut part = fixture();
    let master = part.add_surface(0.0, 0.0);
    let slave = part.add_surface(6.5, 0.5);
    let id = |body: &str| -> u64 { body.strip_prefix("body:").unwrap().parse().unwrap() };
    let args = json!({
        "masterFeatureId": id(&master), "slaveFeatureId": id(&slave), "continuity": "g1",
    });
    let mut other = part.clone_of();
    part.add(KIND_ALIGN_SURFACE, args);
    let picks = [("surfaces", selected([&slave, &master]))];
    other.panel(Kind::AlignSurface, &picks);
    assert_eq!(part.shown("surfaces"), other.shown("surfaces"));
}

#[test]
fn a_locked_tangent_sets_modify_to_the_first_surface() {
    let sheet = ParameterSheet::new(Default::default());
    for modify in ["Second", "Both"] {
        let mut values = InitialPanelValues::from([
            ("modify".into(), chosen(modify)),
            ("lockTangent".into(), OFF),
        ]);
        follow_edit(COMMAND, "lockTangent", &mut values, &sheet);
        assert_eq!(values["modify"], chosen(modify), "without a lock");
        values.insert("lockTangent".into(), ON);
        follow_edit(COMMAND, "lockPosition", &mut values, &sheet);
        assert_eq!(values["modify"], chosen(modify), "another field");
        follow_edit(COMMAND, "lockTangent", &mut values, &sheet);
        assert_eq!(values["modify"], chosen("First"));
    }
}

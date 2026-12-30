// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use oblikovati_part::{PartFeatureKind, PartFeatureSlice, ReferenceShape};
use std::collections::BTreeMap;

type Values = BTreeMap<String, PanelValue>;

fn length(field: &str, text: &str) -> Values {
    [(field.to_owned(), PanelValue::Expression(text.to_owned()))].into()
}

fn picks(rows: [(&str, String); 3]) -> Values {
    let picks = rows.map(|(field, item)| (field.to_owned(), PanelValue::Selection(vec![item])));
    picks.into()
}

/// The planes of the system kept the frame of the last edit after its origin moved (#4432).
#[test]
fn a_plane_of_a_ucs_follows_the_work_point_at_its_origin() {
    let mut doc = AssemblyDocument::new(DocumentId::new(1).unwrap(), "Top");
    let mut part = doc.lend_part().unwrap();
    let mut eval = PartEvaluationService::new();
    let point = PartFeatureSlice::new(PartFeatureKind::WorkPointCoordinates);
    let mut points = Vec::new();
    for (axis, at) in [("x", "0 cm"), ("x", "9 cm"), ("y", "9 cm")] {
        let values = length(axis, at);
        point
            .create_from_panel(&mut part, &mut eval, &values)
            .unwrap();
        points.push(part.features().features().last().unwrap().id());
    }
    let on = |place: usize| format!("point/{}", points[place].0);
    let values = picks([("origin", on(0)), ("x_point", on(1)), ("y_point", on(2))]);
    let ucs = PartFeatureSlice::new(PartFeatureKind::Ucs);
    ucs.create_from_panel(&mut part, &mut eval, &values)
        .unwrap();
    let higher = length("z", "2 cm");
    PartFeatureSlice::edit_from_panel(&mut part, &mut eval, points[0], &higher).unwrap();
    doc.take_back(&part).unwrap();
    let id = doc.ucs_feature_rows()[0].0.0;
    let evaluated = doc.evaluate_work_features().unwrap();
    let plane = evaluated.reference_shape(&format!("ucs/{id}/xy")).unwrap();
    let ReferenceShape::Plane { at, .. } = plane else {
        panic!("expected a plane, got {plane:?}");
    };
    assert_eq!(at, [0.0, 0.0, 2.0]);
}

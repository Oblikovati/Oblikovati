// SPDX-License-Identifier: GPL-2.0-only
use super::edits::network_scalar_value;
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::PartFeatureSlice,
};
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT};
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

struct Surface {
    doc: PartDocument,
    eval: PartEvaluationService,
}

fn row(y: f64, z: f64) -> Value {
    json!([[0.0, y, z], [2.0, y, z], [4.0, y, z]])
}

fn column(x: f64) -> Value {
    json!([[x, 0.0, 0.0], [x, 2.0, 0.0], [x, 4.0, 0.0]])
}

impl Surface {
    fn new(args: &Value) -> Self {
        let mut surface = Self {
            doc: PartDocument::new(DocumentId::new(1).unwrap(), "Edited"),
            eval: PartEvaluationService::new(),
        };
        surface.add("networkSurface", args);
        surface
    }

    fn call(&mut self, method: &str, request: &Value) -> Result<(), String> {
        let (doc, eval) = (&mut self.doc, &mut self.eval);
        let done = PartFeatureSlice::dispatch_wire(doc, eval, method, &request.to_string());
        done.map(|_| ()).map_err(|cause| cause.to_string())
    }

    fn add(&mut self, kind: &str, args: &Value) -> u64 {
        let request = json!({ "kind": kind, "args": args });
        self.call(METHOD_FEATURES_ADD, &request).unwrap();
        self.doc.features().features().last().unwrap().id().0
    }

    fn first(&self) -> FeatureId {
        self.doc.features().features()[0].id()
    }

    fn edit(&mut self, args: &Value) -> Result<(), String> {
        let request = json!({ "id": self.first().0, "args": args });
        self.call(METHOD_FEATURES_EDIT, &request)
    }

    fn operation(&self) -> SurfacingOperation {
        let feature = self.doc.features().get(self.first()).unwrap();
        match feature.definition() {
            PartFeatureDefinition::Surfacing(surface) => surface.operation().clone(),
            other => panic!("expected a surface, got {other:?}"),
        }
    }
}

#[test]
fn new_curves_of_one_direction_keep_the_curves_of_the_other() {
    let args = json!({
        "uCurves": [row(0.0, 0.0), row(4.0, 0.0)],
        "vCurves": [column(0.0), column(4.0)]
    });
    let mut surface = Surface::new(&args);
    let wide = [row(0.0, 0.0), row(2.0, 0.0), row(4.0, 0.0)];
    surface.edit(&json!({ "uCurves": wide })).unwrap();
    let SurfacingOperation::Network {
        u_curves, v_curves, ..
    } = surface.operation()
    else {
        panic!("expected a network");
    };
    assert_eq!((u_curves.len(), v_curves.len()), (3, 2));
    assert_eq!(v_curves[1].control_points[2], [4.0, 4.0, 0.0]);
}

#[test]
fn new_curves_keep_the_crown() {
    let mut surface = Surface::new(&json!({ "uCurves": [row(0.0, 0.0), row(4.0, 0.0)] }));
    let crown = json!({ "id": surface.first().0, "scalars": [{ "index": 0, "value": "0.5" }] });
    surface.call(METHOD_FEATURES_EDIT, &crown).unwrap();
    let raised = json!({ "uCurves": [row(0.0, 1.0), row(4.0, 1.0)] });
    surface.edit(&raised).unwrap();
    let operation = surface.operation();
    assert!((network_scalar_value(&operation) - 0.5).abs() < f64::EPSILON);
    let SurfacingOperation::Skin { sections, .. } = operation else {
        panic!("expected a skin");
    };
    assert_eq!(sections[0].control_points[0], [0.0, 0.0, 1.0]);
}

#[test]
fn one_curve_is_refused_and_the_surface_stays() {
    let mut surface = Surface::new(&json!({ "uCurves": [row(0.0, 0.0), row(4.0, 0.0)] }));
    let cause = surface
        .edit(&json!({ "uCurves": [row(1.0, 0.0)] }))
        .unwrap_err();
    assert!(cause.contains("at least 2 U curves"), "{cause}");
    assert!(matches!(
        surface.operation(),
        SurfacingOperation::Skin { sections, .. } if sections.len() == 2
    ));
}

// SPDX-License-Identifier: GPL-2.0-only
//! The work features of #4425 that follow the geometry of the part.
use crate::slice_fixture::PartFixture;
use oblikovati_api::wire::{
    METHOD_WORK_AXES_CREATE, METHOD_WORK_PLANES_CREATE, METHOD_WORK_POINTS_CREATE, featureargs,
};
use oblikovati_part::PartFeatureKind;
use serde_json::{Value, json};

const XY: &str = "origin/plane/xy";
const YZ: &str = "origin/plane/yz";
const XZ: &str = "origin/plane/xz";

impl PartFixture {
    /// Make one feature of this file, or give the kind to the repair fixture.
    pub(crate) fn linked_datum_create(&mut self, kind: PartFeatureKind) -> u64 {
        let top = format!("face:{}", self.top_face_hex());
        let (method, kind, refs) = match kind {
            PartFeatureKind::WorkPlaneMidplane => {
                (METHOD_WORK_PLANES_CREATE, "two-planes", json!([XY, top]))
            }
            PartFeatureKind::WorkPlaneTangent => {
                self.round_face = self.create_round_face();
                let refs = json!([YZ, self.round_face]);
                (METHOD_WORK_PLANES_CREATE, "plane-tangent", refs)
            }
            PartFeatureKind::WorkAxisFromGeometry => (
                METHOD_WORK_AXES_CREATE,
                "plane-intersection",
                json!([YZ, top]),
            ),
            PartFeatureKind::WorkPointIntersection => (
                METHOD_WORK_POINTS_CREATE,
                "three-planes",
                json!([XZ, YZ, top]),
            ),
            other => return self.repair_wire_create(other),
        };
        self.dispatch_work_create(method, &json!({ "kind": kind, "refs": refs }))
    }

    pub(crate) fn linked_datum_edit(&self, kind: PartFeatureKind) -> Option<Value> {
        let refs = match kind {
            PartFeatureKind::WorkPlaneMidplane => json!([YZ, XY]),
            PartFeatureKind::WorkPlaneTangent => json!([XY, self.round_face]),
            PartFeatureKind::WorkAxisFromGeometry => json!([XZ, XY]),
            PartFeatureKind::WorkPointIntersection => json!([XZ, YZ, XY]),
            _ => return None,
        };
        Some(json!({ "refs": refs }))
    }

    /// Round the top edge at x = 4 and give the face of the fillet.
    fn create_round_face(&mut self) -> String {
        let args = json!({ "edgeRefs": [self.edge_key_b64], "radius": "10 mm" });
        self.add_feature(featureargs::KIND_FILLET, args);
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let hit = part.pick_face([3.7, 2.0, 10.0], [0.0, 0.0, -1.0]).unwrap();
        let key = hit.expect("the face of the fillet").face_key;
        let hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
        format!("face:{hex}")
    }
}

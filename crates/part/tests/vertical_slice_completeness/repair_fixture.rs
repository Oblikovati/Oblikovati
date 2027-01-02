// SPDX-License-Identifier: GPL-2.0-only
//! The features of #4424 and #4395 that repair, simplify, copy, or derive a body.
use crate::slice_fixture::PartFixture;
use oblikovati_api::{json::JsonValue, wire::EditFeatureArgs};
use oblikovati_part::PartFeatureKind;
use serde_json::{Value, json};

const SOURCE: &str = "/base.opd";

impl PartFixture {
    /// Make one feature of this file, or give the kind to the surfacing fixture.
    pub(crate) fn repair_wire_create(&mut self, kind: PartFeatureKind) -> u64 {
        let (name, args) = match kind {
            PartFeatureKind::IMate => ("iMate", json!({ "faceRef": self.top_face_hex() })),
            PartFeatureKind::Simplify => ("simplify", json!({ "envelope": "each" })),
            PartFeatureKind::RepairBodies => {
                self.keep_only_the_base_box();
                ("repairBodies", json!({}))
            }
            PartFeatureKind::ZeroTransforms => {
                let target = json!({ "bodyKey": self.last_body_key() });
                ("zeroTransforms", json!({ "targets": [target] }))
            }
            PartFeatureKind::FitMeshFace => {
                self.keep_only_the_base_box();
                let facet = self.top_face_hex();
                (
                    "fitMeshFace",
                    json!({ "facetRefs": [facet], "tolerance": "0.1 mm" }),
                )
            }
            PartFeatureKind::CopyObject => {
                self.keep_only_the_base_box();
                ("copyObject", json!({ "bodyKeys": [self.last_body_key()] }))
            }
            PartFeatureKind::DerivedPart => {
                let mut source = Self::new(PartFeatureKind::Extrude);
                source.keep_only_the_base_box();
                self.doc.register_derived_source(SOURCE, &source.doc);
                ("derive", json!({ "sourcePath": SOURCE }))
            }
            PartFeatureKind::FreeformCylinder => (
                "freeformCylinder",
                json!({ "radius": "2 cm", "height": "4 cm" }),
            ),
            PartFeatureKind::FreeformSphere => ("freeformSphere", json!({ "radius": "2 cm" })),
            PartFeatureKind::FreeformTorus => {
                ("freeformTorus", json!({ "radius": "4 cm", "ring": "1 cm" }))
            }
            surfacing => return self.curve_wire_create(surfacing),
        };
        self.add_feature(name, args)
    }

    /// The change for a feature of this file; its answer is `false` for all other kinds.
    pub(crate) fn repair_edit_args(kind: PartFeatureKind, req: &mut EditFeatureArgs) -> bool {
        let args: Value = match kind {
            PartFeatureKind::IMate => json!({ "offset": "2 mm" }),
            PartFeatureKind::Simplify => json!({ "envelope": "allInOne" }),
            PartFeatureKind::RepairBodies => json!({ "operation": "stitch" }),
            PartFeatureKind::FitMeshFace => json!({ "tolerance": "0.2 mm" }),
            PartFeatureKind::CopyObject => json!({ "deleteOriginal": true }),
            PartFeatureKind::DerivedPart => json!({ "scale": 2.0 }),
            PartFeatureKind::FreeformCylinder
            | PartFeatureKind::FreeformSphere
            | PartFeatureKind::FreeformTorus => json!({ "radius": "3 cm" }),
            other => match Self::curve_edit_args(other) {
                Some(args) => args,
                None => return false,
            },
        };
        req.args = JsonValue(Some(args));
        true
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Coil, Emboss, Rib, and Unwrap on the base box of 4 x 4 x 4 cm (#4308).
use crate::{
    slice_fixture::PartFixture,
    slice_sketches::{line_sketch_2d, rect_sketch_2d, revolve_sketch_2d, xy_plane, xz_plane},
};
use oblikovati_api::{
    json::JsonValue,
    wire::{BodyIndexArgs, EditFeatureArgs, METHOD_BODY_DELETE, ScalarEdit, featureargs},
};
use oblikovati_part::{PartFeatureKind, PartFeatureSlice};
use serde_json::json;

impl PartFixture {
    pub(crate) fn part_kind_create(&mut self, kind: PartFeatureKind) -> u64 {
        match kind {
            PartFeatureKind::Coil => self.create_coil(),
            PartFeatureKind::Emboss => self.create_emboss(),
            PartFeatureKind::Rib => self.create_rib(),
            PartFeatureKind::Unwrap => {
                let face = json!({ "faceRef": self.top_face_hex() });
                self.add_feature(featureargs::KIND_UNWRAP, face)
            }
            other => unreachable!("not a sketch or unwrap kind: {other:?}"),
        }
    }

    pub(crate) fn part_kind_edit_args(&self, kind: PartFeatureKind, req: &mut EditFeatureArgs) {
        if kind == PartFeatureKind::Unwrap {
            req.args = JsonValue(Some(json!({ "alignment": "yz" })));
            return;
        }
        let value = if kind == PartFeatureKind::Coil {
            "1.8"
        } else {
            "0.3"
        };
        req.scalars = Some(vec![ScalarEdit {
            index: 0,
            value: value.into(),
        }]);
    }

    fn create_coil(&mut self) -> u64 {
        let (sketch, axis) = revolve_sketch_2d();
        let sketch = self
            .doc
            .add_sketch("CoilSk", xy_plane(0.0), sketch)
            .unwrap();
        self.add_feature(
            featureargs::KIND_COIL,
            json!({
                "sketchIndex": self.position(sketch), "profileIndex": 0, "axisRef": format!("entity/{axis}"),
                "pitch": "30 mm", "revolutions": "1",
            }),
        )
    }

    fn create_emboss(&mut self) -> u64 {
        self.keep_only_the_base_box();
        let square = rect_sketch_2d(1.0, 1.0, 1.0, 1.0);
        let sketch = self.doc.add_sketch("Mark", xy_plane(4.0), square).unwrap();
        self.add_feature(
            featureargs::KIND_EMBOSS,
            json!({ "sketchIndex": self.position(sketch), "profileIndex": 0, "depth": "1 mm" }),
        )
    }

    /// A tower on one side of the box, and a wall from a sloped line to the two of them.
    fn create_rib(&mut self) -> u64 {
        self.keep_only_the_base_box();
        let tower = rect_sketch_2d(0.0, 0.0, 1.0, 4.0);
        let tower = self.doc.add_sketch("Tower", xy_plane(0.0), tower).unwrap();
        let tower = json!({
            "sketchIndex": self.position(tower), "distance": "80 mm", "operation": "join",
        });
        self.add_feature(featureargs::KIND_EXTRUDE, tower);
        let line = line_sketch_2d([1.0, 7.0], [3.0, 4.0]);
        let sketch = self.doc.add_sketch("Web", xz_plane(), line).unwrap();
        self.add_feature(
            featureargs::KIND_RIB,
            json!({
                "sketchIndex": self.position(sketch), "profileIndex": 0, "thickness": "2 mm",
                "direction": "parallelToSketchPlane", "thickenSide": "side2", "toNext": true,
            }),
        )
    }

    /// Emboss and Rib change the only body of a part.
    pub(crate) fn keep_only_the_base_box(&mut self) {
        let second = serde_json::to_string(&BodyIndexArgs { body_index: 1 }).unwrap();
        let (doc, eval) = (&mut self.doc, &mut self.eval);
        PartFeatureSlice::dispatch_wire(doc, eval, METHOD_BODY_DELETE, &second).unwrap();
    }
}

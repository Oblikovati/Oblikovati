// SPDX-License-Identifier: GPL-2.0-only
//! The Modify features of #4424 on the base box of 4 x 4 x 4 cm.
use crate::{
    slice_fixture::PartFixture,
    slice_sketches::{circle_sketch_2d, line_sketch_2d, rect_sketch_2d, xy_plane},
};
use oblikovati_api::{
    json::JsonValue,
    wire::{EditFeatureArgs, ScalarEdit, featureargs},
};
use oblikovati_part::PartFeatureKind;
use oblikovati_sketch::DocumentSketchId;
use serde_json::json;

impl PartFixture {
    pub(crate) fn create_loft(&mut self) -> u64 {
        let (s1, _) = circle_sketch_2d(1.5);
        let (s2, _) = circle_sketch_2d(0.8);
        let sk1 = self.doc.add_sketch("Loft1", xy_plane(0.0), s1).unwrap();
        let sk2 = self.doc.add_sketch("Loft2", xy_plane(3.0), s2).unwrap();
        self.add_feature(
            featureargs::KIND_LOFT,
            json!({ "sections": [{ "sketchIndex": self.position(sk1) }, { "sketchIndex": self.position(sk2) }] }),
        )
    }

    /// The API index of a sketch.
    pub(crate) fn position(&self, sketch: DocumentSketchId) -> i64 {
        self.doc.sketches().wire_index(sketch).unwrap()
    }

    /// Make one feature of this file, or give the kind to the surfacing fixture.
    pub(crate) fn modify_wire_create(&mut self, kind: PartFeatureKind) -> u64 {
        match kind {
            PartFeatureKind::Thread => self.create_thread(),
            PartFeatureKind::Slot => {
                let face = self.top_face_hex();
                let slot = json!({ "faceRef": face, "length": "20 mm", "width": "6 mm" });
                self.add_feature("slot", slot)
            }
            PartFeatureKind::Finish => {
                let finish = json!({ "faceRefs": [self.top_face_hex()], "process": "Zinc" });
                self.add_feature("finish", finish)
            }
            PartFeatureKind::Mark => {
                self.keep_only_the_base_box();
                let sketch = self.add_line(4.0, [1.0, 1.0], [2.0, 2.0]);
                self.add_feature("mark", json!({ "sketchIndex": self.position(sketch) }))
            }
            PartFeatureKind::Decal => self.create_decal(),
            PartFeatureKind::Ucs => self.add_feature("ucs", json!({})),
            PartFeatureKind::BendPart => self.create_bend(),
            PartFeatureKind::SketchDrivenPattern => self.create_sketch_pattern(),
            other => self.linked_datum_create(other),
        }
    }

    pub(crate) fn modify_edit_args(&self, kind: PartFeatureKind, req: &mut EditFeatureArgs) {
        if Self::repair_edit_args(kind, req) {
            return;
        }
        if let Some(args) = self.linked_datum_edit(kind) {
            req.args = JsonValue(Some(args));
            return;
        }
        let args = match kind {
            PartFeatureKind::Finish => json!({ "process": "Nickel" }),
            PartFeatureKind::Mark => json!({ "type": "through" }),
            PartFeatureKind::Decal => json!({ "chainFaces": false }),
            PartFeatureKind::Ucs => json!({ "origin": [1.0, 2.0, 3.0] }),
            PartFeatureKind::SketchDrivenPattern => {
                json!({ "points": [[3.0, 3.0, 0.0]], "pointEntities": null })
            }
            sized => return self.modify_scalar_edit(sized, req),
        };
        req.args = JsonValue(Some(args));
    }

    fn modify_scalar_edit(&self, kind: PartFeatureKind, req: &mut EditFeatureArgs) {
        let value = match kind {
            PartFeatureKind::Thread => "1.5",
            PartFeatureKind::BendPart => "6",
            PartFeatureKind::Slot => "2.5",
            surfacing => return self.surfacing_edit_args(surfacing, req),
        };
        req.scalars = Some(vec![ScalarEdit {
            index: 0,
            value: value.into(),
        }]);
    }

    fn add_line(&mut self, z: f64, start: [f64; 2], end: [f64; 2]) -> DocumentSketchId {
        let line = line_sketch_2d(start, end);
        self.doc.add_sketch("Line", xy_plane(z), line).unwrap()
    }

    fn create_decal(&mut self) -> u64 {
        self.keep_only_the_base_box();
        let face = self.top_face_hex();
        let sketch = self
            .doc
            .add_sketch(
                "DecalSketch",
                xy_plane(4.0),
                oblikovati_sketch::Sketch2D::default(),
            )
            .unwrap();
        let image = oblikovati_sketch::SketchImage::new(
            oblikovati_sketch::SketchEntityId(30),
            "fixtures/cad/decal/decal-pattern.png".into(),
            [0.5, 0.5],
            1.0,
            1.0,
            0.0,
            1.0,
        );
        self.doc
            .edit_sketches(|sketches, _, _| {
                sketches.add_image(sketch, image).map_err(|e| {
                    oblikovati_foundation::DomainError::Validation {
                        subject: "image".into(),
                        expected: e.to_string(),
                    }
                })
            })
            .unwrap();
        self.add_feature(
            "decal",
            json!({
                "sketchIndex": self.position(sketch),
                "imageId": 30,
                "faceRef": face,
            }),
        )
    }

    fn create_bend(&mut self) -> u64 {
        self.keep_only_the_base_box();
        let sketch = self.add_line(0.0, [1.0, -1.0], [1.0, 5.0]);
        self.add_feature(
            featureargs::KIND_BEND_PART,
            json!({
                "sketchIndex": self.position(sketch), "bendType": "radiusAndAngle",
                "radius": "50 mm", "angle": "10 deg",
            }),
        )
    }

    /// A pin on the box, and its copies at the two ends of a line.
    fn create_sketch_pattern(&mut self) -> u64 {
        self.keep_only_the_base_box();
        let pin = rect_sketch_2d(0.5, 0.5, 0.5, 0.5);
        let pin = self.doc.add_sketch("Pin", xy_plane(0.0), pin).unwrap();
        let pin =
            json!({ "sketchIndex": self.position(pin), "distance": "50 mm", "operation": "join" });
        let source = self.add_feature(featureargs::KIND_EXTRUDE, pin);
        self.add_line(0.0, [2.0, 2.0], [3.0, 3.0]);
        let points = [[2.0, 2.0, 0.0], [3.0, 3.0, 0.0]];
        self.add_feature(
            featureargs::KIND_PATTERN_SKETCH_DRIVEN,
            json!({ "sourceFeatures": [source], "points": points }),
        )
    }

    fn create_thread(&mut self) -> u64 {
        let (circle, _) = circle_sketch_2d(0.5);
        let sketch = self.doc.add_sketch("Rod", xy_plane(20.0), circle).unwrap();
        let rod = json!({ "sketchIndex": self.position(sketch), "distance": "30 mm" });
        self.add_feature(featureargs::KIND_EXTRUDE, rod);
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let side = part.pick_face([5.0, 0.0, 21.0], [-1.0, 0.0, 0.0]).unwrap();
        let key = side.expect("the side of the rod").face_key;
        let face: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
        self.add_feature(
            featureargs::KIND_THREAD,
            json!({ "faceRef": face, "designation": "M10x1.5", "length": "12 mm" }),
        )
    }
}

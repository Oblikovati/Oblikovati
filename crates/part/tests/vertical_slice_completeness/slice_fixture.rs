// SPDX-License-Identifier: GPL-2.0-only
//! Real Martensite Part document fixtures for `vertical_slice_completeness`.

use crate::slice_sketches::{
    circle_sketch_2d, default_policy, rect_sketch_2d, revolve_sketch_2d, sweep_path_sketch_2d,
    xy_plane, xz_plane,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::{
    json::JsonValue,
    types::{
        WORK_AXIS_LINE, WORK_AXIS_TWO_POINTS, WORK_PLANE_LINE_AND_POINT,
        WORK_PLANE_LINE_PLANE_ANGLE, WORK_PLANE_NORMAL_TO_CURVE, WORK_PLANE_OFFSET,
        WORK_PLANE_PLANE_AND_POINT, WORK_PLANE_THREE_POINTS, WORK_PLANE_TWO_LINES,
        WORK_POINT_ON_POINT, WORK_POINT_POSITION, WORK_REF_CENTER, WORK_REF_X_AXIS,
        WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_Y_AXIS, WORK_REF_Z_AXIS,
    },
    wire::{
        AddFeatureArgs, BodyIndexArgs, CreateWorkAxisArgs, CreateWorkPlaneArgs,
        CreateWorkPointArgs, EditFeatureArgs, FeatureInfo, METHOD_BODY_DELETE, METHOD_FEATURES_ADD,
        METHOD_WORK_AXES_CREATE, METHOD_WORK_PLANES_CREATE, METHOD_WORK_POINTS_CREATE, ScalarEdit,
        featureargs,
    },
};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{
    PartDocument, PartEvaluationService, PartFeatureDefinition, PartFeatureKind, PartFeatureSlice,
};
use oblikovati_sketch::DocumentSketchId;
use serde_json::{Value, json};

pub(crate) struct PartFixture {
    pub(crate) doc: PartDocument,
    pub(crate) eval: PartEvaluationService,
    rect_sketch: DocumentSketchId,
    base_feature: u64,
    second_body_key_b64: String,
    pub(crate) body_key_b64: String,
    pub(crate) face_key_b64: String,
    pub(crate) edge_key_b64: String,
    pub(crate) round_face: String,
    pt_refs: [String; 4],
}

impl PartFixture {
    pub(crate) fn new(kind: PartFeatureKind) -> Self {
        let mut doc = PartDocument::new(DocumentId::new(500 + kind as u64).unwrap(), "SliceTest");
        let mut eval = PartEvaluationService::new();
        let rect_sketch = doc
            .add_sketch("Rect", xy_plane(0.0), rect_sketch_2d(0.0, 0.0, 4.0, 4.0))
            .unwrap();
        let regions = doc
            .discover_sketch_profiles(rect_sketch, default_policy())
            .unwrap();
        let base_fid = doc
            .append_feature(
                "BaseBox",
                PartFeatureDefinition::extrude_new_body(
                    rect_sketch,
                    regions[0].selection(),
                    4.0,
                    0.0,
                )
                .unwrap(),
            )
            .unwrap();
        let rect2 = doc
            .add_sketch("Rect2", xy_plane(0.0), rect_sketch_2d(10.0, 0.0, 2.0, 2.0))
            .unwrap();
        let reg2 = doc
            .discover_sketch_profiles(rect2, default_policy())
            .unwrap();
        let second_fid = doc
            .append_feature(
                "SecondBox",
                PartFeatureDefinition::extrude_new_body(rect2, reg2[0].selection(), 2.0, 0.0)
                    .unwrap(),
            )
            .unwrap();
        let evaluated = eval.evaluate(&mut doc).unwrap();
        let body_key = evaluated.body_reference_key(base_fid).unwrap();
        let second_body_key = evaluated.body_reference_key(second_fid).unwrap();
        let top_face = evaluated
            .pick_face([2.0, 2.0, 10.0], [0.0, 0.0, -1.0])
            .unwrap()
            .unwrap();
        let edge_hit = evaluated
            .pick_edge([4.0, 2.0, 10.0], [0.0, 0.0, -1.0], 0.05)
            .unwrap()
            .unwrap();

        let p1 = add_point(&mut doc, &mut eval, [2.0, 0.0, 0.0]);
        let p2 = add_point(&mut doc, &mut eval, [0.0, 2.0, 0.0]);
        let p3 = add_point(&mut doc, &mut eval, [0.0, 0.0, 2.0]);
        let p4 = add_point(&mut doc, &mut eval, [0.0, 0.0, 5.0]);
        Self {
            doc,
            eval,
            rect_sketch,
            base_feature: base_fid.0,
            second_body_key_b64: STANDARD.encode(&second_body_key),
            body_key_b64: STANDARD.encode(&body_key),
            face_key_b64: STANDARD.encode(&top_face.face_key),
            edge_key_b64: STANDARD.encode(&edge_hit.key),
            round_face: String::new(),
            pt_refs: [p1, p2, p3, p4],
        }
    }

    pub(crate) fn edit_args_for(&self, kind: PartFeatureKind, id: u64) -> EditFeatureArgs {
        let mut req = EditFeatureArgs {
            id,
            ..EditFeatureArgs::default()
        };
        match kind {
            PartFeatureKind::Extrude => req.scalars = one_scalar("3.0"),
            PartFeatureKind::Revolve => req.scalars = one_scalar("180.0"),
            PartFeatureKind::Sweep => req.scalars = one_scalar("15.0"),
            PartFeatureKind::Loft => req.args = JsonValue(Some(json!({ "swapSections": true }))),
            PartFeatureKind::Fillet => req.scalars = one_scalar("0.35"),
            PartFeatureKind::Chamfer => req.scalars = one_scalar("0.35"),
            PartFeatureKind::Draft
            | PartFeatureKind::ThickenOffset
            | PartFeatureKind::Combine
            | PartFeatureKind::Split
            | PartFeatureKind::DirectEdit
            | PartFeatureKind::DeleteFace
            | PartFeatureKind::ReplaceFace
            | PartFeatureKind::Sculpt => self.dressup_edit_args(kind, &mut req),
            PartFeatureKind::Coil
            | PartFeatureKind::Emboss
            | PartFeatureKind::Rib
            | PartFeatureKind::Unwrap => self.part_kind_edit_args(kind, &mut req),
            PartFeatureKind::Hole => req.scalars = one_scalar("0.8"),
            PartFeatureKind::Shell => req.scalars = one_scalar("0.3"),
            PartFeatureKind::MoveBody => req.scalars = one_scalar("2.5"),
            PartFeatureKind::DeleteBody => {
                req.args = JsonValue(Some(json!({ "bodyKey": self.second_body_key_b64 })));
            }
            PartFeatureKind::RectangularPattern => req.scalars = one_scalar("2.0"),
            PartFeatureKind::CircularPattern => req.scalars = one_scalar("270.0"),
            PartFeatureKind::Mirror => req.scalars = one_scalar("8.0"),
            PartFeatureKind::WorkPlaneOffset => req.scalars = one_scalar("3.5"),
            PartFeatureKind::WorkPlaneAtAngleAboutAxis => req.scalars = one_scalar("60.0"),
            PartFeatureKind::WorkAxisLine => req.scalars = one_scalar("1.5"),
            PartFeatureKind::WorkPointCoordinates => req.scalars = one_scalar("4.0"),
            PartFeatureKind::WorkPlaneParallelThroughPoint => {
                req.args = JsonValue(Some(
                    json!({ "refs": [WORK_REF_XY_PLANE, self.pt_refs[3]] }),
                ));
            }
            PartFeatureKind::WorkPlaneThroughThreePoints => {
                req.args = JsonValue(Some(
                    json!({ "refs": [self.pt_refs[0], self.pt_refs[1], self.pt_refs[3]] }),
                ));
            }
            PartFeatureKind::WorkPlaneLineThroughPoint => {
                req.args = JsonValue(Some(json!({ "refs": [WORK_REF_Y_AXIS, self.pt_refs[3]] })));
            }
            PartFeatureKind::WorkPlaneNormalToAxis => {
                req.args = JsonValue(Some(json!({ "refs": [WORK_REF_Z_AXIS, self.pt_refs[3]] })));
            }
            PartFeatureKind::WorkPlaneThroughTwoAxes => {
                req.args = JsonValue(Some(json!({ "refs": [WORK_REF_X_AXIS, WORK_REF_Z_AXIS] })));
            }
            PartFeatureKind::WorkAxisThroughPoints => {
                req.args = JsonValue(Some(json!({ "refs": [WORK_REF_CENTER, self.pt_refs[1]] })));
            }
            PartFeatureKind::WorkPointAtReference => {
                req.args = JsonValue(Some(json!({ "refs": [self.pt_refs[1]] })));
            }
            other => self.modify_edit_args(other, &mut req),
        }
        req
    }

    pub(crate) fn wire_create(&mut self, kind: PartFeatureKind) -> u64 {
        match kind {
            PartFeatureKind::Extrude => self.add_feature(
                featureargs::KIND_EXTRUDE,
                json!({ "sketchIndex": self.rect_sketch.0, "distance": 2.0 }),
            ),
            PartFeatureKind::Revolve => self.create_revolve(),
            PartFeatureKind::Sweep => self.create_sweep(),
            PartFeatureKind::Loft => self.create_loft(),
            PartFeatureKind::Fillet => self.add_feature(
                featureargs::KIND_FILLET,
                json!({ "edgeRefs": [self.edge_key_b64], "radius": "2.5 mm" }),
            ),
            PartFeatureKind::Chamfer => self.add_feature(
                featureargs::KIND_CHAMFER,
                json!({ "edgeRefs": [self.edge_key_b64], "distance": "2.5 mm" }),
            ),
            PartFeatureKind::Draft
            | PartFeatureKind::ThickenOffset
            | PartFeatureKind::Combine
            | PartFeatureKind::Split
            | PartFeatureKind::DirectEdit
            | PartFeatureKind::DeleteFace
            | PartFeatureKind::ReplaceFace
            | PartFeatureKind::Sculpt => self.dressup_wire_create(kind),
            PartFeatureKind::Hole => self.add_feature(
                featureargs::KIND_HOLE,
                json!({ "faceRef": self.face_key_b64, "diameter": "6 mm" }),
            ),
            PartFeatureKind::Shell => self.add_feature(
                featureargs::KIND_SHELL,
                json!({ "faceRefs": [self.face_key_b64], "thickness": "2 mm" }),
            ),
            PartFeatureKind::MoveBody => self.add_feature(
                featureargs::KIND_MOVE_BODY,
                json!({ "bodyIndex": 0, "translation": [1.0, 0.0, 0.0] }),
            ),
            PartFeatureKind::Coil
            | PartFeatureKind::Emboss
            | PartFeatureKind::Rib
            | PartFeatureKind::Unwrap => self.part_kind_create(kind),
            PartFeatureKind::DeleteBody => self.delete_body(),
            PartFeatureKind::RectangularPattern => self.add_feature(
                featureargs::KIND_PATTERN_RECTANGULAR,
                json!({ "sourceFeatures": [self.base_feature], "countX": 2, "stepX": [1.5, 0.0, 0.0] }),
            ),
            PartFeatureKind::CircularPattern => self.create_circular_pattern(),
            PartFeatureKind::Mirror => self.add_feature(
                featureargs::KIND_MIRROR,
                json!({ "mode": "body", "bodyKey": self.body_key_b64, "origin": [6.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0] }),
            ),
            PartFeatureKind::WorkPlaneOffset => self.create_plane(
                WORK_PLANE_OFFSET.0.as_ref(),
                vec![WORK_REF_XY_PLANE.into()],
                "2.0",
                "",
            ),
            PartFeatureKind::WorkPlaneParallelThroughPoint => self.create_plane(
                WORK_PLANE_PLANE_AND_POINT.0.as_ref(),
                vec![WORK_REF_XY_PLANE.into(), self.pt_refs[2].clone()],
                "",
                "",
            ),
            PartFeatureKind::WorkPlaneThroughThreePoints => self.create_plane(
                WORK_PLANE_THREE_POINTS.0.as_ref(),
                self.pt_refs[..3].to_vec(),
                "",
                "",
            ),
            PartFeatureKind::WorkPlaneLineThroughPoint => self.create_plane(
                WORK_PLANE_LINE_AND_POINT.0.as_ref(),
                vec![WORK_REF_X_AXIS.into(), self.pt_refs[2].clone()],
                "",
                "",
            ),
            PartFeatureKind::WorkPlaneNormalToAxis => self.create_plane(
                WORK_PLANE_NORMAL_TO_CURVE.0.as_ref(),
                vec![WORK_REF_Z_AXIS.into(), self.pt_refs[2].clone()],
                "",
                "",
            ),
            PartFeatureKind::WorkPlaneAtAngleAboutAxis => self.create_plane(
                WORK_PLANE_LINE_PLANE_ANGLE.0.as_ref(),
                vec![WORK_REF_X_AXIS.into(), WORK_REF_XZ_PLANE.into()],
                "",
                "45.0",
            ),
            PartFeatureKind::WorkPlaneThroughTwoAxes => self.create_plane(
                WORK_PLANE_TWO_LINES.0.as_ref(),
                vec![WORK_REF_X_AXIS.into(), WORK_REF_Y_AXIS.into()],
                "",
                "",
            ),
            PartFeatureKind::WorkAxisLine => self.create_axis(
                WORK_AXIS_LINE.0.as_ref(),
                Some(vec![0.0, 0.0, 0.0]),
                Some(vec![0.0, 0.0, 1.0]),
                None,
            ),
            PartFeatureKind::WorkAxisThroughPoints => self.create_axis(
                WORK_AXIS_TWO_POINTS.0.as_ref(),
                None,
                None,
                Some(vec![WORK_REF_CENTER.into(), self.pt_refs[0].clone()]),
            ),
            PartFeatureKind::WorkPointCoordinates => self.create_point(
                WORK_POINT_POSITION.0.as_ref(),
                Some(vec![1.0, 2.0, 3.0]),
                None,
            ),
            PartFeatureKind::WorkPointAtReference => self.create_point(
                WORK_POINT_ON_POINT.0.as_ref(),
                None,
                Some(vec![self.pt_refs[0].clone()]),
            ),
            other => self.modify_wire_create(other),
        }
    }

    pub(crate) fn add_feature(&mut self, kind: &str, payload: Value) -> u64 {
        let req = serde_json::to_string(&AddFeatureArgs {
            kind: kind.into(),
            args: JsonValue(Some(payload)),
        })
        .unwrap();
        let resp = PartFeatureSlice::dispatch_wire(
            &mut self.doc,
            &mut self.eval,
            METHOD_FEATURES_ADD,
            &req,
        )
        .unwrap_or_else(|e| panic!("features.add({kind}) failed: {e}"));
        let info: FeatureInfo = serde_json::from_str(&resp).unwrap();
        assert!(
            info.health.is_empty(),
            "created {kind} must be healthy: {}",
            info.health
        );
        info.id
    }

    fn delete_body(&mut self) -> u64 {
        let req = serde_json::to_string(&BodyIndexArgs { body_index: 0 }).unwrap();
        let resp = PartFeatureSlice::dispatch_wire(
            &mut self.doc,
            &mut self.eval,
            METHOD_BODY_DELETE,
            &req,
        )
        .expect("body.delete failed");
        let info: FeatureInfo = serde_json::from_str(&resp).unwrap();
        assert!(
            info.health.is_empty(),
            "delete body must be healthy: {}",
            info.health
        );
        info.id
    }

    fn create_circular_pattern(&mut self) -> u64 {
        let plate_sk = self
            .doc
            .add_sketch("Plate", xy_plane(0.0), rect_sketch_2d(-3.0, -3.0, 6.0, 6.0))
            .unwrap();
        let plate_sel = self
            .doc
            .discover_sketch_profiles(plate_sk, default_policy())
            .unwrap()[0]
            .selection();
        let plate_id = self
            .doc
            .append_feature(
                "Plate",
                PartFeatureDefinition::extrude_new_body(plate_sk, plate_sel, 2.0, 0.0).unwrap(),
            )
            .unwrap();
        let plate_key = self
            .eval
            .evaluate(&mut self.doc)
            .unwrap()
            .body_reference_key(plate_id)
            .unwrap();
        let boss_sk = self
            .doc
            .add_sketch("Pocket", xy_plane(0.0), rect_sketch_2d(1.2, -0.4, 0.8, 0.8))
            .unwrap();
        let boss_sel = self
            .doc
            .discover_sketch_profiles(boss_sk, default_policy())
            .unwrap()[0]
            .selection();
        let boss_id = self
            .doc
            .append_feature(
                "Pocket",
                PartFeatureDefinition::extrude_cut(boss_sk, boss_sel, 2.0, plate_key).unwrap(),
            )
            .unwrap();
        self.add_feature(
            featureargs::KIND_PATTERN_CIRCULAR,
            json!({ "sourceFeatures": [boss_id.0], "count": 3, "angle": "360 deg" }),
        )
    }

    fn create_revolve(&mut self) -> u64 {
        let (sk_2d, axis_id) = revolve_sketch_2d();
        let sk = self.doc.add_sketch("RevSk", xy_plane(0.0), sk_2d).unwrap();
        self.add_feature(
            featureargs::KIND_REVOLVE,
            json!({ "sketchIndex": sk.0, "profileIndex": 0, "axisRef": format!("entity/{axis_id}"), "angle": "270 deg" }),
        )
    }

    fn create_sweep(&mut self) -> u64 {
        let (prof_2d, _) = circle_sketch_2d(0.5);
        let prof_sk = self
            .doc
            .add_sketch("SweepProf", xy_plane(0.0), prof_2d)
            .unwrap();
        let path_2d = sweep_path_sketch_2d();
        let path_sk = self
            .doc
            .add_sketch("SweepPath", xz_plane(), path_2d)
            .unwrap();
        self.add_feature(
            featureargs::KIND_SWEEP,
            json!({ "sketchIndex": prof_sk.0, "profileIndex": 0, "pathSketchIndex": path_sk.0, "pathIndex": 0 }),
        )
    }

    fn create_loft(&mut self) -> u64 {
        let (s1, _) = circle_sketch_2d(1.5);
        let (s2, _) = circle_sketch_2d(0.8);
        let sk1 = self.doc.add_sketch("Loft1", xy_plane(0.0), s1).unwrap();
        let sk2 = self.doc.add_sketch("Loft2", xy_plane(3.0), s2).unwrap();
        self.add_feature(
            featureargs::KIND_LOFT,
            json!({ "sections": [{ "sketchIndex": sk1.0 }, { "sketchIndex": sk2.0 }] }),
        )
    }

    pub(crate) fn dispatch_work_create(
        &mut self,
        method: &str,
        req: &impl serde::Serialize,
    ) -> u64 {
        let json = serde_json::to_string(req).unwrap();
        let resp = PartFeatureSlice::dispatch_wire(&mut self.doc, &mut self.eval, method, &json)
            .unwrap_or_else(|e| panic!("{method} failed: {e}"));
        let val: Value = serde_json::from_str(&resp).unwrap();
        assert_eq!(val["healthy"].as_bool(), Some(true), "{json}: {val}");
        val["index"].as_u64().unwrap()
    }

    pub(crate) fn create_plane(
        &mut self,
        kind: &str,
        refs: Vec<String>,
        offset: &str,
        angle: &str,
    ) -> u64 {
        let req = CreateWorkPlaneArgs {
            kind: kind.into(),
            refs: Some(refs),
            offset: offset.into(),
            angle: angle.into(),
            ..CreateWorkPlaneArgs::default()
        };
        self.dispatch_work_create(METHOD_WORK_PLANES_CREATE, &req)
    }

    fn create_axis(
        &mut self,
        kind: &str,
        origin: Option<Vec<f64>>,
        direction: Option<Vec<f64>>,
        refs: Option<Vec<String>>,
    ) -> u64 {
        let req = CreateWorkAxisArgs {
            kind: kind.into(),
            origin,
            direction,
            refs,
            ..CreateWorkAxisArgs::default()
        };
        self.dispatch_work_create(METHOD_WORK_AXES_CREATE, &req)
    }

    fn create_point(&mut self, kind: &str, at: Option<Vec<f64>>, refs: Option<Vec<String>>) -> u64 {
        let req = CreateWorkPointArgs {
            kind: kind.into(),
            at,
            refs,
            ..CreateWorkPointArgs::default()
        };
        self.dispatch_work_create(METHOD_WORK_POINTS_CREATE, &req)
    }
}

fn one_scalar(val: &str) -> Option<Vec<ScalarEdit>> {
    Some(vec![ScalarEdit {
        index: 0,
        value: val.into(),
    }])
}

pub(crate) fn add_point(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    at: [f64; 3],
) -> String {
    let args = CreateWorkPointArgs {
        kind: WORK_POINT_POSITION.0.into_owned(),
        at: Some(at.to_vec()),
        ..CreateWorkPointArgs::default()
    };
    let req = serde_json::to_string(&args).unwrap();
    let resp = PartFeatureSlice::dispatch_wire(doc, eval, METHOD_WORK_POINTS_CREATE, &req).unwrap();
    serde_json::from_str::<Value>(&resp).unwrap()["ref"]
        .as_str()
        .unwrap()
        .into()
}

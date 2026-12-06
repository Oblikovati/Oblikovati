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
        WORK_REF_XY_PLANE, WORK_REF_Y_AXIS, WORK_REF_Z_AXIS,
    },
    wire::{
        AddFeatureArgs, BodyIndexArgs, CreateWorkAxisArgs, CreateWorkPlaneArgs,
        CreateWorkPointArgs, FeatureInfo, METHOD_BODY_DELETE, METHOD_FEATURES_ADD,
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

pub(crate) fn edit_scalars_for(kind: PartFeatureKind) -> Option<Vec<ScalarEdit>> {
    let val = match kind {
        PartFeatureKind::Extrude => "3.0",
        PartFeatureKind::Revolve => "180.0",
        PartFeatureKind::Sweep => "15.0",
        PartFeatureKind::Loft => "1.5",
        PartFeatureKind::Fillet => "0.35",
        PartFeatureKind::Chamfer => "0.35",
        PartFeatureKind::Hole => "0.8",
        PartFeatureKind::Shell => "0.3",
        PartFeatureKind::MoveBody => "2.5",
        PartFeatureKind::RectangularPattern => "2.0",
        PartFeatureKind::CircularPattern => "270.0",
        PartFeatureKind::Mirror => "8.0",
        PartFeatureKind::WorkPlaneOffset => "3.5",
        PartFeatureKind::WorkPlaneAtAngleAboutAxis => "60.0",
        PartFeatureKind::WorkAxisLine => "1.5",
        PartFeatureKind::WorkPointCoordinates => "4.0",
        PartFeatureKind::DeleteBody
        | PartFeatureKind::WorkPlaneParallelThroughPoint
        | PartFeatureKind::WorkPlaneThroughThreePoints
        | PartFeatureKind::WorkPlaneLineThroughPoint
        | PartFeatureKind::WorkPlaneNormalToAxis
        | PartFeatureKind::WorkPlaneThroughTwoAxes
        | PartFeatureKind::WorkAxisThroughPoints
        | PartFeatureKind::WorkPointAtReference => return None,
    };
    Some(vec![ScalarEdit {
        index: 0,
        value: val.into(),
    }])
}

pub(crate) struct PartFixture {
    pub(crate) doc: PartDocument,
    pub(crate) eval: PartEvaluationService,
    rect_sketch: DocumentSketchId,
    base_feature: u64,
    body_key_b64: String,
    face_key_b64: String,
    edge_key_b64: String,
    pt_refs: [String; 3],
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
        let evaluated = eval.evaluate(&mut doc).unwrap();
        let body_key = evaluated.body_reference_key(base_fid).unwrap();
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
        Self {
            doc,
            eval,
            rect_sketch,
            base_feature: base_fid.0,
            body_key_b64: STANDARD.encode(&body_key),
            face_key_b64: STANDARD.encode(&top_face.face_key),
            edge_key_b64: STANDARD.encode(&edge_hit.key),
            pt_refs: [p1, p2, p3],
        }
    }

    pub(crate) fn wire_create(&mut self, kind: PartFeatureKind) -> u64 {
        match kind {
            PartFeatureKind::Extrude => self.add_feature(
                featureargs::KIND_EXTRUDE,
                json!({ "sketch": self.rect_sketch.0, "distance": 2.0 }),
            ),
            PartFeatureKind::Revolve => self.create_revolve(),
            PartFeatureKind::Sweep => self.create_sweep(),
            PartFeatureKind::Loft => self.create_loft(),
            PartFeatureKind::Fillet => self.add_feature(
                featureargs::KIND_FILLET,
                json!({ "bodyKey": self.body_key_b64, "edgeKeys": [self.edge_key_b64], "radius": 0.25 }),
            ),
            PartFeatureKind::Chamfer => self.add_feature(
                featureargs::KIND_CHAMFER,
                json!({ "bodyKey": self.body_key_b64, "edgeKeys": [self.edge_key_b64], "distance": 0.25 }),
            ),
            PartFeatureKind::Hole => self.add_feature(
                featureargs::KIND_HOLE,
                json!({ "bodyKey": self.body_key_b64, "faceKey": self.face_key_b64, "diameter": 0.6 }),
            ),
            PartFeatureKind::Shell => self.add_feature(
                featureargs::KIND_SHELL,
                json!({ "bodyKey": self.body_key_b64, "faceKey": self.face_key_b64, "thickness": 0.2 }),
            ),
            PartFeatureKind::MoveBody => self.add_feature(
                featureargs::KIND_MOVE_BODY,
                json!({ "bodyKey": self.body_key_b64, "dx": 1.0, "dy": 0.0, "dz": 0.0 }),
            ),
            PartFeatureKind::DeleteBody => self.delete_body(),
            PartFeatureKind::RectangularPattern => self.add_feature(
                featureargs::KIND_PATTERN_RECTANGULAR,
                json!({ "sourceFeature": self.base_feature, "count": 2, "spacing": 5.0 }),
            ),
            PartFeatureKind::CircularPattern => self.add_feature(
                featureargs::KIND_PATTERN_CIRCULAR,
                json!({ "sourceFeature": self.base_feature, "count": 3, "angleDeg": 360.0 }),
            ),
            PartFeatureKind::Mirror => self.add_feature(
                featureargs::KIND_MIRROR,
                json!({ "bodyKey": self.body_key_b64, "planeX": 6.0 }),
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
                self.pt_refs.to_vec(),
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
                vec![WORK_REF_X_AXIS.into(), WORK_REF_XY_PLANE.into()],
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
        }
    }

    fn add_feature(&mut self, kind: &str, payload: Value) -> u64 {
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
        info.id
    }

    fn create_revolve(&mut self) -> u64 {
        let (sk_2d, axis_id) = revolve_sketch_2d();
        let sk = self.doc.add_sketch("RevSk", xy_plane(0.0), sk_2d).unwrap();
        self.add_feature(
            featureargs::KIND_REVOLVE,
            json!({ "sketch": sk.0, "axisEntity": axis_id, "angleDeg": 270.0 }),
        )
    }

    fn create_sweep(&mut self) -> u64 {
        let prof_sk = self
            .doc
            .add_sketch(
                "SweepProf",
                xy_plane(0.0),
                rect_sketch_2d(-0.5, -0.5, 1.0, 1.0),
            )
            .unwrap();
        let (path_2d, line_id) = sweep_path_sketch_2d();
        let path_sk = self
            .doc
            .add_sketch("SweepPath", xz_plane(), path_2d)
            .unwrap();
        self.add_feature(
            featureargs::KIND_SWEEP,
            json!({ "sketch": prof_sk.0, "pathSketch": path_sk.0, "pathEntity": line_id }),
        )
    }

    fn create_loft(&mut self) -> u64 {
        let (s1, c1) = circle_sketch_2d(1.5);
        let (s2, c2) = circle_sketch_2d(0.8);
        let sk1 = self.doc.add_sketch("Loft1", xy_plane(0.0), s1).unwrap();
        let sk2 = self.doc.add_sketch("Loft2", xy_plane(3.0), s2).unwrap();
        self.add_feature(
            featureargs::KIND_LOFT,
            json!({ "sketch1": sk1.0, "circle1": c1, "sketch2": sk2.0, "circle2": c2 }),
        )
    }

    fn create_plane(&mut self, kind: &str, refs: Vec<String>, offset: &str, angle: &str) -> u64 {
        let req = serde_json::to_string(&CreateWorkPlaneArgs {
            kind: kind.into(),
            refs: Some(refs),
            offset: offset.into(),
            angle: angle.into(),
            ..CreateWorkPlaneArgs::default()
        })
        .unwrap();
        let resp = PartFeatureSlice::dispatch_wire(
            &mut self.doc,
            &mut self.eval,
            METHOD_WORK_PLANES_CREATE,
            &req,
        )
        .unwrap_or_else(|e| panic!("workPlanes.create({kind}) failed: {e}"));
        let val: Value = serde_json::from_str(&resp).unwrap();
        val["index"].as_u64().unwrap()
    }

    fn create_axis(
        &mut self,
        kind: &str,
        origin: Option<Vec<f64>>,
        direction: Option<Vec<f64>>,
        refs: Option<Vec<String>>,
    ) -> u64 {
        let req = serde_json::to_string(&CreateWorkAxisArgs {
            kind: kind.into(),
            origin,
            direction,
            refs,
            ..CreateWorkAxisArgs::default()
        })
        .unwrap();
        let resp = PartFeatureSlice::dispatch_wire(
            &mut self.doc,
            &mut self.eval,
            METHOD_WORK_AXES_CREATE,
            &req,
        )
        .unwrap_or_else(|e| panic!("workAxes.create({kind}) failed: {e}"));
        let val: Value = serde_json::from_str(&resp).unwrap();
        val["index"].as_u64().unwrap()
    }

    fn create_point(&mut self, kind: &str, at: Option<Vec<f64>>, refs: Option<Vec<String>>) -> u64 {
        let req = serde_json::to_string(&CreateWorkPointArgs {
            kind: kind.into(),
            at,
            refs,
            ..CreateWorkPointArgs::default()
        })
        .unwrap();
        let resp = PartFeatureSlice::dispatch_wire(
            &mut self.doc,
            &mut self.eval,
            METHOD_WORK_POINTS_CREATE,
            &req,
        )
        .unwrap_or_else(|e| panic!("workPoints.create({kind}) failed: {e}"));
        let val: Value = serde_json::from_str(&resp).unwrap();
        val["index"].as_u64().unwrap()
    }
}

fn add_point(doc: &mut PartDocument, eval: &mut PartEvaluationService, at: [f64; 3]) -> String {
    let req = serde_json::to_string(&CreateWorkPointArgs {
        kind: WORK_POINT_POSITION.0.into_owned(),
        at: Some(at.to_vec()),
        ..CreateWorkPointArgs::default()
    })
    .unwrap();
    let resp = PartFeatureSlice::dispatch_wire(doc, eval, METHOD_WORK_POINTS_CREATE, &req).unwrap();
    let val: Value = serde_json::from_str(&resp).unwrap();
    val["ref"].as_str().unwrap().into()
}

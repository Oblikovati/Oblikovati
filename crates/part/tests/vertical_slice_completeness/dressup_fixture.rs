// SPDX-License-Identifier: GPL-2.0-only
//! Real Martensite Part fixtures for the 8 solid topology & dress-up vertical slices (#3918):
//! `Draft`, `ThickenOffset`, `Combine`, `Split`, `DirectEdit`, `DeleteFace`, `ReplaceFace`, `Sculpt`.

use crate::{
    slice_fixture::PartFixture,
    slice_sketches::{default_policy, rect_sketch_2d, xy_plane},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::{
    json::JsonValue,
    types::WORK_PLANE_OFFSET,
    wire::{EditFeatureArgs, ScalarEdit, featureargs},
};
use oblikovati_foundation::DatumFeatureId as FeatureId;
use oblikovati_part::{PartFeatureDefinition, PartFeatureKind};

impl PartFixture {
    pub(crate) fn dressup_wire_create(&mut self, kind: PartFeatureKind) -> u64 {
        match kind {
            PartFeatureKind::Draft => self.create_draft(),
            PartFeatureKind::ThickenOffset => self.create_thicken(),
            PartFeatureKind::Combine => self.create_combine(),
            PartFeatureKind::Split => self.create_split(),
            PartFeatureKind::DirectEdit => self.create_direct_edit(),
            PartFeatureKind::DeleteFace => self.create_delete_face(),
            PartFeatureKind::ReplaceFace => self.create_replace_face(),
            PartFeatureKind::Sculpt => self.create_sculpt(),
            other => unreachable!("non-dressup kind {other:?}"),
        }
    }

    pub(crate) fn dressup_edit_args(&self, kind: PartFeatureKind, req: &mut EditFeatureArgs) {
        match kind {
            PartFeatureKind::Draft => req.scalars = single_scalar("8.0"),
            PartFeatureKind::ThickenOffset => req.scalars = single_scalar("0.4"),
            PartFeatureKind::Combine => req.scalars = single_scalar("1"),
            PartFeatureKind::Split => req.scalars = single_scalar("1"),
            PartFeatureKind::DirectEdit => req.scalars = single_scalar("1.25"),
            PartFeatureKind::DeleteFace => req.scalars = single_scalar("1"),
            PartFeatureKind::ReplaceFace => req.scalars = single_scalar("0"),
            PartFeatureKind::Sculpt => {
                let patch = featureargs::Sculpt {
                    surfaces: Some(vec![featureargs::SculptSurface {
                        body_index: 0,
                        direction: "negative".into(),
                    }]),
                    ..Default::default()
                };
                req.args = JsonValue(Some(serde_json::to_value(patch).unwrap()));
            }
            other => unreachable!("non-dressup kind {other:?}"),
        }
    }

    pub(crate) fn top_face_hex(&self) -> String {
        hex_encode(&STANDARD.decode(&self.face_key_b64).unwrap())
    }

    fn create_thicken(&mut self) -> u64 {
        let dto = featureargs::Thicken {
            thickness: "2 mm".into(),
            direction: "positive".into(),
            operation: "newSolid".into(),
            face_refs: Some(vec![self.top_face_hex()]),
            ..Default::default()
        };
        self.add_feature(
            featureargs::KIND_THICKEN,
            serde_json::to_value(dto).unwrap(),
        )
    }

    fn create_direct_edit(&mut self) -> u64 {
        let dto = featureargs::DirectEdit {
            operation: "scale".into(),
            scale: 1.1,
            ..Default::default()
        };
        self.add_feature(
            featureargs::KIND_DIRECT_EDIT,
            serde_json::to_value(dto).unwrap(),
        )
    }

    fn create_delete_face(&mut self) -> u64 {
        let dto = featureargs::DeleteFace {
            face_refs: Some(vec![self.top_face_hex()]),
            heal: false,
        };
        self.add_feature(
            featureargs::KIND_DELETE_FACE,
            serde_json::to_value(dto).unwrap(),
        )
    }

    fn create_draft(&mut self) -> u64 {
        let evaluated = self.eval.evaluate(&mut self.doc).unwrap();
        let side_face = evaluated
            .pick_face([-2.0, 2.0, 2.0], [1.0, 0.0, 0.0])
            .unwrap()
            .expect("side face of BaseBox");
        let dto = featureargs::Draft {
            face_refs: Some(vec![hex_encode(&side_face.face_key)]),
            angle: "5 deg".into(),
            neutral_plane: self.top_face_hex(),
            ..Default::default()
        };
        self.add_feature(featureargs::KIND_DRAFT, serde_json::to_value(dto).unwrap())
    }

    fn create_combine(&mut self) -> u64 {
        let sk = self
            .doc
            .add_sketch("Overlap", xy_plane(0.0), rect_sketch_2d(2.0, 0.0, 4.0, 4.0))
            .unwrap();
        let reg = self
            .doc
            .discover_sketch_profiles(sk, default_policy())
            .unwrap();
        self.doc
            .append_feature(
                "OverlapBox",
                PartFeatureDefinition::extrude_new_body(sk, reg[0].selection(), 4.0, 0.0).unwrap(),
            )
            .unwrap();
        let evaluated = self.eval.evaluate(&mut self.doc).unwrap();
        let tool_idx = (evaluated.body_count() - 1) as i64;
        let dto = featureargs::Combine {
            target_index: 0,
            tool_index: tool_idx,
            tool_indices: Some(vec![tool_idx]),
            operation: "join".into(),
            keep_tool_bodies: false,
        };
        self.add_feature(
            featureargs::KIND_COMBINE,
            serde_json::to_value(dto).unwrap(),
        )
    }

    fn create_split(&mut self) -> u64 {
        let _wp_id = self.create_plane(
            WORK_PLANE_OFFSET.0.as_ref(),
            vec![oblikovati_api::types::WORK_REF_XY_PLANE.into()],
            "2.0",
            "",
        );
        let dto = featureargs::SplitSolid {
            work_plane_index: 0,
            keep: "both".into(),
            type_: "splitSolid".into(),
            ..Default::default()
        };
        self.add_feature(
            featureargs::KIND_SPLIT_SOLID,
            serde_json::to_value(dto).unwrap(),
        )
    }

    fn create_replace_face(&mut self) -> u64 {
        let surf_dto = featureargs::Thicken {
            thickness: "5 mm".into(),
            direction: "positive".into(),
            operation: "surface".into(),
            face_refs: Some(vec![self.top_face_hex()]),
            ..Default::default()
        };
        let surf_id = self.add_feature(
            featureargs::KIND_THICKEN,
            serde_json::to_value(surf_dto).unwrap(),
        );
        let evaluated = self.eval.evaluate(&mut self.doc).unwrap();
        let surf_faces = evaluated.face_reference_keys(FeatureId(surf_id)).unwrap();
        let dto = featureargs::ReplaceFace {
            face_refs: Some(vec![self.top_face_hex()]),
            new_face_refs: Some(vec![hex_encode(&surf_faces[0])]),
            ..Default::default()
        };
        self.add_feature(
            featureargs::KIND_REPLACE_FACE,
            serde_json::to_value(dto).unwrap(),
        )
    }

    fn create_sculpt(&mut self) -> u64 {
        let wide_top = self.create_wide_top_face_hex();
        let surf_dto = featureargs::Thicken {
            thickness: "20 mm".into(),
            direction: "negative".into(),
            operation: "surface".into(),
            face_refs: Some(vec![wide_top]),
            ..Default::default()
        };
        let _surf_id = self.add_feature(
            featureargs::KIND_THICKEN,
            serde_json::to_value(surf_dto).unwrap(),
        );
        let after = self.eval.evaluate(&mut self.doc).unwrap();
        let surf_idx = (after.body_count() - 1) as i64;
        let dto = featureargs::Sculpt {
            operation: "remove".into(),
            surfaces: Some(vec![featureargs::SculptSurface {
                body_index: surf_idx,
                direction: "positive".into(),
            }]),
            affected_body_index: Some(Box::new(0)),
            ..Default::default()
        };
        self.add_feature(featureargs::KIND_SCULPT, serde_json::to_value(dto).unwrap())
    }

    fn create_wide_top_face_hex(&mut self) -> String {
        let wide_sk = self
            .doc
            .add_sketch(
                "WideBox",
                xy_plane(0.0),
                rect_sketch_2d(-1.0, -1.0, 6.0, 6.0),
            )
            .unwrap();
        let reg = self
            .doc
            .discover_sketch_profiles(wide_sk, default_policy())
            .unwrap();
        let wide_fid = self
            .doc
            .append_feature(
                "WideRef",
                PartFeatureDefinition::extrude_new_body(wide_sk, reg[0].selection(), 4.0, 0.0)
                    .unwrap(),
            )
            .unwrap();
        let evaluated = self.eval.evaluate(&mut self.doc).unwrap();
        let wide_top = evaluated
            .face_reference_keys(wide_fid)
            .unwrap()
            .into_iter()
            .find(|k| {
                evaluated
                    .solid_face_geometry(
                        evaluated.body_count().saturating_sub(1),
                        &hex_encode(k),
                        false,
                    )
                    .ok()
                    .and_then(|g| g.surface.origin)
                    .is_some_and(|o| (o[2] - 4.0).abs() < 0.05)
            })
            .expect("top face of WideRef");
        hex_encode(&wide_top)
    }
}

fn single_scalar(value: &str) -> Option<Vec<ScalarEdit>> {
    Some(vec![ScalarEdit {
        index: 0,
        value: value.into(),
    }])
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing vertical-slice fixtures for `vertical_slice_completeness` covering all 23
//! contracted `oblikovati_api::wire::featureargs::KIND_*` surfacing operations.

use crate::{mesh_sample::SAMPLE_ASCII_STL, slice_fixture::PartFixture};
use oblikovati_api::wire::{
    BodyListResult, EditFeatureArgs, METHOD_BODY_LIST, ScalarEdit,
    featureargs::{
        self, AlignSurface, BlendCurve, BoundaryPatch, BridgeSurface, ConvertToBaseFeature,
        CvCurve, CvSculpt, CvSculptDelta, Deform, EditPointCurve, Extend, FairSurface, FillSurface,
        FitSurface, FreeformBox, FreeformPlane, FreeformQuadBall, Mesh, NetworkSurface,
        RebuildSurface, RuledSurface, SurfaceFillet, SurfaceOffset, SurfacingEntityRef, Trim,
    },
};
use oblikovati_part::{PartFeatureKind, PartFeatureSlice};
use serde::Serialize;

const SURFACING_EDIT_SCALARS: &[(PartFeatureKind, &str)] = &[
    (PartFeatureKind::BoundaryPatch, "2.0"),
    (PartFeatureKind::SetPlanar, "2.0"),
    (PartFeatureKind::RuledSurface, "0.5"),
    (PartFeatureKind::NetworkSurface, "0.4"),
    (PartFeatureKind::FillSurface, "0.3"),
    (PartFeatureKind::FitSurface, "2.0"),
    (PartFeatureKind::BridgeSurface, "1.5"),
    (PartFeatureKind::SurfaceOffset, "2.5"),
    (PartFeatureKind::VariableSurfaceOffset, "2.5"),
    (PartFeatureKind::SurfaceFillet, "0.8"),
    (PartFeatureKind::Trim, "keepOutside"),
    (PartFeatureKind::Extend, "2.5"),
    (PartFeatureKind::AlignSurface, "1.5"),
    (PartFeatureKind::RebuildSurface, "3"),
    (PartFeatureKind::FairSurface, "0.6"),
    (PartFeatureKind::CvCurve, "1.2"),
    (PartFeatureKind::EditPointCurve, "1.4"),
    (PartFeatureKind::BlendCurve, "1.6"),
    (PartFeatureKind::CvSculpt, "1.2"),
    (PartFeatureKind::Deform, "25.0"),
    (PartFeatureKind::FreeformBox, "6.0"),
    (PartFeatureKind::FreeformPlane, "9.0"),
    (PartFeatureKind::FreeformQuadBall, "6.0"),
    (PartFeatureKind::ConvertToBaseFeature, "2"),
    (PartFeatureKind::Mesh, "1"),
    (PartFeatureKind::Stitch, "0.05"),
    (PartFeatureKind::ShellStitch, "0.05"),
];

impl PartFixture {
    pub(crate) fn surfacing_edit_args(&self, kind: PartFeatureKind, req: &mut EditFeatureArgs) {
        let val = SURFACING_EDIT_SCALARS
            .iter()
            .find_map(|&(k, v)| (k == kind).then_some(v))
            .unwrap_or_else(|| panic!("unexpected non-surfacing kind {kind:?}"));
        req.scalars = one_scalar(val);
    }

    pub(crate) fn surfacing_wire_create(&mut self, kind: PartFeatureKind) -> u64 {
        if let Some(id) = self.create_primary_or_modify_surface(kind) {
            return id;
        }
        self.create_curve_or_freeform_surface(kind)
            .unwrap_or_else(|| panic!("unexpected non-surfacing kind {kind:?}"))
    }

    fn create_primary_or_modify_surface(&mut self, kind: PartFeatureKind) -> Option<u64> {
        Some(match kind {
            PartFeatureKind::BoundaryPatch | PartFeatureKind::SetPlanar => {
                self.create_boundary_patch()
            }
            PartFeatureKind::RuledSurface => self.create_ruled_surface(),
            PartFeatureKind::NetworkSurface => self.create_curve_network(),
            PartFeatureKind::FillSurface => self.create_fill_surface(),
            PartFeatureKind::FitSurface => self.create_fit_surface(),
            PartFeatureKind::BridgeSurface => self.create_bridge_surface(),
            PartFeatureKind::SurfaceOffset => self.create_surface_offset(),
            PartFeatureKind::VariableSurfaceOffset => self.create_variable_offset(),
            PartFeatureKind::SurfaceFillet => self.create_surface_fillet(),
            PartFeatureKind::Trim => self.create_surface_trim(),
            PartFeatureKind::Extend => self.create_surface_extend(),
            PartFeatureKind::AlignSurface => self.create_align_surface(),
            PartFeatureKind::RebuildSurface => self.create_rebuild_surface(),
            PartFeatureKind::FairSurface => self.create_fair_surface(),
            PartFeatureKind::Stitch | PartFeatureKind::ShellStitch => self.create_stitch(),
            _ => return None,
        })
    }

    fn create_curve_or_freeform_surface(&mut self, kind: PartFeatureKind) -> Option<u64> {
        Some(match kind {
            PartFeatureKind::CvCurve => self.create_cv_curve(0.0),
            PartFeatureKind::EditPointCurve => self.create_edit_point_curve(),
            PartFeatureKind::BlendCurve => self.create_blend_curve(),
            PartFeatureKind::CvSculpt => self.create_cv_sculpt(),
            PartFeatureKind::Deform => self.create_deform(),
            PartFeatureKind::FreeformBox => self.create_freeform_box(),
            PartFeatureKind::FreeformPlane => self.create_freeform_plane(),
            PartFeatureKind::FreeformQuadBall => self.create_freeform_quad_ball(),
            PartFeatureKind::ConvertToBaseFeature => self.create_convert_to_base(),
            PartFeatureKind::Mesh => self.create_mesh_surface(),
            _ => return None,
        })
    }

    fn create_freeform_box(&mut self) -> u64 {
        self.add_dto(&FreeformBox {
            size_x: "5 cm".into(),
            size_y: "4 cm".into(),
            size_z: "3 cm".into(),
            level: 2,
            ..Default::default()
        })
    }

    fn create_freeform_plane(&mut self) -> u64 {
        self.add_dto(&FreeformPlane {
            size_x: "7 cm".into(),
            size_y: "5 cm".into(),
            level: 2,
            ..Default::default()
        })
    }

    fn create_freeform_quad_ball(&mut self) -> u64 {
        self.add_dto(&FreeformQuadBall {
            radius: "4 cm".into(),
            level: 2,
            ..Default::default()
        })
    }

    fn create_mesh_surface(&mut self) -> u64 {
        self.add_dto(&Mesh {
            path: SAMPLE_ASCII_STL.into(),
            solid: false,
        })
    }

    fn add_dto<T: featureargs::Arg + Serialize>(&mut self, dto: &T) -> u64 {
        let payload = serde_json::to_value(dto).expect("serialize featureargs DTO");
        self.add_feature(&dto.kind(), payload)
    }

    pub(crate) fn last_body_key(&mut self) -> String {
        let reply =
            PartFeatureSlice::dispatch_wire(&mut self.doc, &mut self.eval, METHOD_BODY_LIST, "{}")
                .expect("body.list");
        let list: BodyListResult = serde_json::from_str(&reply).expect("decode body.list");
        list.bodies
            .unwrap_or_default()
            .last()
            .expect("at least one body")
            .key
            .clone()
    }

    fn create_network_surface(&mut self, x0: f64, z0: f64) -> u64 {
        let make_row = |y: f64| {
            Some(vec![
                Some(vec![x0, y, z0]),
                Some(vec![x0 + 2.0, y, z0 + 0.1]),
                Some(vec![x0 + 4.0, y, z0 + 0.1]),
                Some(vec![x0 + 6.0, y, z0]),
            ])
        };
        self.add_dto(&NetworkSurface {
            u_curves: Some(vec![
                make_row(0.0),
                make_row(2.0),
                make_row(4.0),
                make_row(6.0),
            ]),
            ..Default::default()
        })
    }

    fn create_vertical_surface(&mut self) -> u64 {
        let make_row = |y: f64| {
            Some(vec![
                Some(vec![0.0, y, 0.0]),
                Some(vec![0.0, y, 2.0]),
                Some(vec![0.0, y, 4.0]),
                Some(vec![0.0, y, 6.0]),
            ])
        };
        self.add_dto(&NetworkSurface {
            u_curves: Some(vec![
                make_row(0.0),
                make_row(2.0),
                make_row(4.0),
                make_row(6.0),
            ]),
            ..Default::default()
        })
    }

    fn create_boundary_patch(&mut self) -> u64 {
        self.add_dto(&BoundaryPatch {
            sketch_index: 0,
            profile_index: 0,
            condition: "free".into(),
            tangent_weight: 1.0,
            ..Default::default()
        })
    }

    fn create_ruled_surface(&mut self) -> u64 {
        self.add_dto(&RuledSurface {
            sketch_index: 0,
            profile_index: 0,
            distance: "2 cm".into(),
            direction: Some(vec![0.0, 0.0, 1.0]),
            ..Default::default()
        })
    }

    fn create_fill_surface(&mut self) -> u64 {
        let _ = self.create_network_surface(0.0, 0.0);
        let _ = self.create_network_surface(8.0, 0.0);
        let _ = self.create_network_surface(8.0, 6.0);
        let _ = self.create_network_surface(0.0, 6.0);
        self.add_dto(&FillSurface {
            continuity: "g1".into(),
            sides: 4,
            ..Default::default()
        })
    }

    fn create_fit_surface(&mut self) -> u64 {
        let fid = self.create_network_surface(0.0, 0.0);
        let cloud = self
            .doc
            .features()
            .features()
            .iter()
            .find(|f| f.id().0 == fid)
            .expect("source surface feature")
            .name()
            .to_owned();
        self.add_dto(&FitSurface {
            cloud,
            degree: 3,
            nu: 4,
            nv: 4,
            ..Default::default()
        })
    }

    fn create_bridge_surface(&mut self) -> u64 {
        let _ = self.create_network_surface(0.0, 0.0);
        let _ = self.create_network_surface(9.0, 1.0);
        self.add_dto(&BridgeSurface {
            continuity_a: "g2".into(),
            continuity_b: "g2".into(),
            ..Default::default()
        })
    }

    fn create_surface_offset(&mut self) -> u64 {
        let _ = self.create_network_surface(0.0, 0.0);
        self.add_dto(&SurfaceOffset {
            distance: "1.0 cm".into(),
            ..Default::default()
        })
    }

    fn create_variable_offset(&mut self) -> u64 {
        let _ = self.create_network_surface(0.0, 0.0);
        let distances = ["1 mm", "2 mm", "3 mm", "4 mm"].map(String::from);
        self.add_dto(&SurfaceOffset {
            corner_distances: Some(distances.to_vec()),
            ..Default::default()
        })
    }

    fn create_surface_fillet(&mut self) -> u64 {
        let fid_a = self.create_network_surface(0.0, 0.0);
        let key_a = self.last_body_key();
        let fid_b = self.create_vertical_surface();
        let key_b = self.last_body_key();
        self.add_dto(&SurfaceFillet {
            set_a: Some(vec![SurfacingEntityRef {
                feature_id: fid_a,
                body_key: key_a,
                ..Default::default()
            }]),
            set_b: Some(vec![SurfacingEntityRef {
                feature_id: fid_b,
                body_key: key_b,
                ..Default::default()
            }]),
            radius: "1.2 cm".into(),
            section_mode: "g2Curvature".into(),
            continuity: "g2".into(),
            form_factor: "1.0".into(),
            flip_normal_b: true,
            ..Default::default()
        })
    }

    fn create_surface_trim(&mut self) -> u64 {
        let _ = self.create_network_surface(-3.0, 0.0);
        let key = self.last_body_key();
        self.add_dto(&Trim {
            target_body_key: key,
            tool_ref: "origin/plane/yz".into(),
            trim_mode: "keepInside".into(),
            ..Default::default()
        })
    }

    fn create_surface_extend(&mut self) -> u64 {
        let _ = self.create_network_surface(0.0, 0.0);
        self.add_dto(&Extend {
            edge_ref: "uMax".into(),
            distance: "1.5 cm".into(),
            extend_mode: "linear".into(),
            ..Default::default()
        })
    }

    fn create_align_surface(&mut self) -> u64 {
        let fid_m = self.create_network_surface(0.0, 0.0);
        let key_m = self.last_body_key();
        let fid_s = self.create_network_surface(6.0, 0.3);
        let key_s = self.last_body_key();
        self.add_dto(&AlignSurface {
            master_feature_id: fid_m,
            master_face_key: key_m,
            master_edge_key: "uMax".into(),
            slave_feature_id: fid_s,
            slave_face_key: key_s,
            slave_edge_key: "uMin".into(),
            continuity: "g2".into(),
            modify_mode: "project".into(),
            tangent_scale: "1.0".into(),
            curvature_scale: "1.0".into(),
            ..Default::default()
        })
    }

    fn create_rebuild_surface(&mut self) -> u64 {
        let fid = self.create_network_surface(0.0, 0.0);
        let key = self.last_body_key();
        self.add_dto(&RebuildSurface {
            target_feature_id: fid,
            target_face_key: key,
            degree_u: 3,
            degree_v: 3,
            spans_u: 2,
            spans_v: 2,
            ..Default::default()
        })
    }

    fn create_fair_surface(&mut self) -> u64 {
        let fid = self.create_network_surface(0.0, 0.2);
        let key = self.last_body_key();
        self.add_dto(&FairSurface {
            target_feature_id: fid,
            target_face_key: key,
            smoothing_factor: "0.4".into(),
            iterations: 6,
            lock_boundary: true,
            ..Default::default()
        })
    }

    fn create_cv_curve(&mut self, x0: f64) -> u64 {
        self.add_dto(&CvCurve {
            degree: 3,
            points: Some(vec![
                Some(vec![x0, 0.0, 0.0]),
                Some(vec![x0 + 1.0, 0.5, 0.2]),
                Some(vec![x0 + 2.0, 0.8, 0.4]),
                Some(vec![x0 + 3.0, 0.0, 0.0]),
            ]),
            ..Default::default()
        })
    }

    fn create_edit_point_curve(&mut self) -> u64 {
        self.add_dto(&EditPointCurve {
            degree: 3,
            points: Some(vec![
                Some(vec![0.0, 2.0, 0.0]),
                Some(vec![2.0, 2.3, 0.3]),
                Some(vec![4.0, 2.5, 0.5]),
                Some(vec![6.0, 2.0, 0.0]),
            ]),
            ..Default::default()
        })
    }

    fn create_blend_curve(&mut self) -> u64 {
        let fid_a = self.create_cv_curve(0.0);
        let key_a = self.last_body_key();
        let fid_b = self.create_cv_curve(6.0);
        let key_b = self.last_body_key();
        self.add_dto(&BlendCurve {
            curve_a: SurfacingEntityRef {
                feature_id: fid_a,
                reference_key: key_a,
                ..Default::default()
            },
            curve_b: SurfacingEntityRef {
                feature_id: fid_b,
                reference_key: key_b,
                ..Default::default()
            },
            continuity_a: "g2".into(),
            continuity_b: "g2".into(),
            scale_a: "1.0".into(),
            scale_b: "1.0".into(),
            ..Default::default()
        })
    }

    fn create_cv_sculpt(&mut self) -> u64 {
        let fid = self.create_network_surface(0.0, 0.0);
        let key = self.last_body_key();
        self.add_dto(&CvSculpt {
            target_feature_id: fid,
            target_face_key: key,
            frame: "uvn".into(),
            deltas: Some(vec![CvSculptDelta {
                u: 1,
                v: 1,
                delta: [0.0, 0.0, 0.5],
                delta_expr: [String::new(), String::new(), String::new()],
                weight: None,
            }]),
            ..Default::default()
        })
    }

    fn create_deform(&mut self) -> u64 {
        let fid = self.create_network_surface(0.0, 0.0);
        let key = self.last_body_key();
        self.add_dto(&Deform {
            mode: "bend".into(),
            target_feature_id: fid,
            target_body_key: key,
            axis: Some(vec![1.0, 0.0, 0.0]),
            axis_origin: Some(vec![0.0, 0.0, 0.0]),
            magnitude: "15.0".into(),
            range_min: "0.0".into(),
            range_max: "1.0".into(),
            lattice_counts: [0, 0, 0],
            ..Default::default()
        })
    }

    fn create_convert_to_base(&mut self) -> u64 {
        let _ = self.create_network_surface(0.0, 0.0);
        let key = self.last_body_key();
        self.add_dto(&ConvertToBaseFeature {
            body_key: key,
            body_index: None,
            name: "BakedPatch1".into(),
        })
    }

    fn create_stitch(&mut self) -> u64 {
        let plane = FreeformPlane {
            size_x: "4 cm".into(),
            size_y: "4 cm".into(),
            level: 1,
            ..Default::default()
        };
        let _ = self.add_dto(&plane);
        let _ = self.add_dto(&plane);
        self.add_feature(
            featureargs::KIND_STITCH,
            serde_json::json!({ "tolerance": "0.01 cm", "maintainAsSurface": true }),
        )
    }
}

fn one_scalar(val: &str) -> Option<Vec<ScalarEdit>> {
    Some(vec![ScalarEdit {
        index: 0,
        value: val.into(),
    }])
}

// SPDX-License-Identifier: GPL-2.0-only
//! Picked document geometry inputs and associative builder path for `SurfacingToolSession`
//! (Section 1 / S14; #4251–#4254, #4261).

use super::{SurfacingToolSession, builders_ext::tessellate_patch_to_mesh};
use oblikovati_gui::GuiSurfacingToolKind;
use oblikovati_model::{
    feature::surfacing_feature::{
        SurfaceTrimTool, SurfacingCurveKind, SurfacingDeformKind, SurfacingFeatureDefinition,
        SurfacingGeometryRef, SurfacingInputRefs, SurfacingMeshKind, SurfacingOperation,
        resolve_curve_ref, resolve_surface_ref, resolve_work_plane_ref,
    },
    history::DocumentSnapshot,
    surfacing::{
        align_rebuild::{fair_curve, rebuild_curve},
        fillets_blends::{FilletTrimType, SurfaceFilletSpec},
        symmetry::SurfaceBoundaryEdge,
    },
};

/// A picked existing document geometry input for an interactive `SurfacingToolSession`.
pub type PickedSurfacingInput = SurfacingGeometryRef;

impl SurfacingToolSession {
    /// Required minimum number of picked inputs and human-readable prompt when in pick mode.
    pub fn required_picks(&self) -> (usize, &'static str) {
        match self.tool {
            GuiSurfacingToolKind::Skin => (2, "section curves"),
            GuiSurfacingToolKind::Rail => (2, "profile and rail curves"),
            GuiSurfacingToolKind::Square => (4, "four boundary curves"),
            GuiSurfacingToolKind::SurfaceRevolve => (1, "profile curve"),
            GuiSurfacingToolKind::SurfaceFillet => (2, "two support surfaces"),
            GuiSurfacingToolKind::AlignSurface => (2, "master and slave surfaces"),
            GuiSurfacingToolKind::TrimSurface
            | GuiSurfacingToolKind::UntrimSurface
            | GuiSurfacingToolKind::ExtendSurface
            | GuiSurfacingToolKind::RebuildSurface
            | GuiSurfacingToolKind::FairSurface
            | GuiSurfacingToolKind::NurbsToMesh => (1, "target surface"),
            GuiSurfacingToolKind::CvCurve => (2, "control points"),
            GuiSurfacingToolKind::EditPointCurve => (2, "edit points"),
            GuiSurfacingToolKind::KeypointCurve => (2, "keypoints"),
            GuiSurfacingToolKind::SurfacePrimitive
            | GuiSurfacingToolKind::SubdSurface
            | GuiSurfacingToolKind::BlendCurve
            | GuiSurfacingToolKind::CurveFillet => (0, "none"),
            GuiSurfacingToolKind::ReverseCurve
            | GuiSurfacingToolKind::RebuildCurve
            | GuiSurfacingToolKind::FairCurve
            | GuiSurfacingToolKind::PlanarizeCurve
            | GuiSurfacingToolKind::ProjectCos
            | GuiSurfacingToolKind::OffsetCurve => (1, "curve"),
            GuiSurfacingToolKind::LatticeFfd
            | GuiSurfacingToolKind::BendDeform
            | GuiSurfacingToolKind::TwistDeform
            | GuiSurfacingToolKind::TaperDeform
            | GuiSurfacingToolKind::StretchDeform => (1, "target surface or curve"),
            GuiSurfacingToolKind::MeshSmooth
            | GuiSurfacingToolKind::MeshReduce
            | GuiSurfacingToolKind::MeshHoleFill
            | GuiSurfacingToolKind::MeshOffset
            | GuiSurfacingToolKind::FitNurbsFromMesh => (1, "target mesh"),
        }
    }

    /// Return `true` when this session has enough picked inputs (in pick mode) or is in direct mode.
    pub fn can_accept(&self) -> bool {
        if !self.pick_mode {
            return true;
        }
        let (required, _) = self.required_picks();
        if self.is_point_placement_curve_tool() {
            return self.placed_points.len() >= required;
        }
        self.picked_inputs.len() >= required
    }

    /// Append a picked existing document geometry reference to this session.
    pub fn add_pick(&mut self, input: PickedSurfacingInput) {
        self.picked_inputs.push(input);
    }

    /// Clear all picked inputs and placed points on this session.
    pub fn clear_picks(&mut self) {
        self.picked_inputs.clear();
        self.placed_points.clear();
    }

    /// Build a `SurfacingFeatureDefinition` using picked document geometry from `snapshot` when
    /// present, or falling back to default parametric geometry when not in pick mode.
    pub fn build_definition_from_snapshot(
        &self,
        snapshot: &DocumentSnapshot,
        origin: [f64; 3],
    ) -> Result<SurfacingFeatureDefinition, String> {
        if !self.can_accept() {
            let (required, label) = self.required_picks();
            return Err(format!(
                "surfacing tool {:?}: requires at least {required} picked {label} before Accept",
                self.tool
            ));
        }
        if self.picked_inputs.is_empty() {
            return self.build_definition(origin);
        }
        let (operation, refs) = self.build_operation_from_picks(snapshot, origin)?;
        SurfacingFeatureDefinition::new_with_refs(operation, refs)
    }

    fn build_operation_from_picks(
        &self,
        snapshot: &DocumentSnapshot,
        origin: [f64; 3],
    ) -> Result<(SurfacingOperation, SurfacingInputRefs), String> {
        let mut curve_refs = Vec::new();
        let mut body_refs = Vec::new();
        for p in &self.picked_inputs {
            match p {
                SurfacingGeometryRef::SketchCurve { .. }
                | SurfacingGeometryRef::ModelEdge { .. } => curve_refs.push(p.clone()),
                SurfacingGeometryRef::SurfaceBody { .. } => body_refs.push(p.clone()),
                SurfacingGeometryRef::WorkPlane { .. } => {}
            }
        }
        let refs = SurfacingInputRefs {
            sketch_curve_refs: curve_refs.clone(),
            body_refs: body_refs.clone(),
            face_refs: Vec::new(),
        };

        let op = match self.tool {
            GuiSurfacingToolKind::Skin => {
                let sections: Vec<_> = curve_refs
                    .iter()
                    .map(|r| resolve_curve_ref(snapshot, r))
                    .collect::<Result<_, _>>()?;
                SurfacingOperation::Skin {
                    sections,
                    options: self.skin_options(),
                }
            }
            GuiSurfacingToolKind::Rail => {
                let curves: Vec<_> = curve_refs
                    .iter()
                    .map(|r| resolve_curve_ref(snapshot, r))
                    .collect::<Result<_, _>>()?;
                if curves.len() < 2 {
                    return Err("Rail requires at least 2 picked curves (profile + rail1)".into());
                }
                SurfacingOperation::Rail {
                    profile: curves[0].clone(),
                    rail_1: curves[1].clone(),
                    rail_2: curves.get(2).cloned(),
                    crown: self.param("crown")?,
                    continuity: Some(self.continuity_param("continuity")),
                    parallel: self.params.get("generation_mode").copied().unwrap_or(0.0).round() as usize == 1,
                }
            }
            GuiSurfacingToolKind::Square => {
                let curves: Vec<_> = curve_refs
                    .iter()
                    .map(|r| resolve_curve_ref(snapshot, r))
                    .collect::<Result<_, _>>()?;
                if curves.len() < 4 {
                    return Err("Square requires 4 picked boundary curves".into());
                }
                SurfacingOperation::Square {
                    c0: curves[0].clone(),
                    c1: curves[1].clone(),
                    d0: curves[2].clone(),
                    d1: curves[3].clone(),
                    crown: self.param("crown")?,
                    boundary_continuity: Some(self.continuity_param("boundary_continuity")),
                }
            }
            GuiSurfacingToolKind::SurfaceRevolve => {
                let first = curve_refs
                    .first()
                    .ok_or_else(|| "SurfaceRevolve requires a picked profile curve".to_string())?;
                let profile = resolve_curve_ref(snapshot, first)?;
                let angle_deg = self.positive("angle_deg")?;
                SurfacingOperation::Revolve {
                    profile,
                    axis_origin: origin,
                    axis_dir: [0.0, 0.0, 1.0],
                    angle_rad: angle_deg.to_radians(),
                }
            }
            GuiSurfacingToolKind::SurfaceFillet => {
                if body_refs.len() < 2 {
                    return Err("SurfaceFillet requires 2 picked support surfaces".into());
                }
                let surface_a = resolve_surface_ref(snapshot, &body_refs[0])?;
                let surface_b = resolve_surface_ref(snapshot, &body_refs[1])?;
                let (mode, continuity, flip_normal_a, flip_normal_b) = self.fillet_options()?;
                SurfacingOperation::SurfaceFillet {
                    spec: Box::new(SurfaceFilletSpec {
                        surface_a,
                        surface_b,
                        mode,
                        radius: self.positive("radius")?,
                        radius_law: None,
                        form_factor: self.positive("form_factor")?,
                        continuity,
                        trim_type: FilletTrimType::Automatic,
                        flip_normal_a,
                        flip_normal_b,
                        u_samples: self.usize_param("u_samples", 3, 64)?,
                    }),
                }
            }
            GuiSurfacingToolKind::ExtendSurface => {
                let surf_ref = body_refs
                    .first()
                    .ok_or_else(|| "ExtendSurface requires a picked target surface".to_string())?;
                let base_surface = resolve_surface_ref(snapshot, surf_ref)?;
                let distance = self.positive("distance")?;
                let (mode, edge, merge) = self.extend_options()?;
                SurfacingOperation::ExtendSurface {
                    base_surface,
                    edge,
                    distance: Some(distance),
                    percent: None,
                    mode,
                    merge,
                }
            }
            GuiSurfacingToolKind::RebuildSurface => {
                let surf_ref = body_refs
                    .first()
                    .ok_or_else(|| "RebuildSurface requires a picked target surface".to_string())?;
                let base_surface = resolve_surface_ref(snapshot, surf_ref)?;
                let (non_rational, max_deviation) = self.rebuild_options()?;
                SurfacingOperation::RebuildSurface {
                    base_surface,
                    u_degree: self.usize_param("u_degree", 1, 7)?,
                    v_degree: self.usize_param("v_degree", 1, 7)?,
                    u_spans: self.usize_param("u_spans", 1, 64)?,
                    v_spans: self.usize_param("v_spans", 1, 64)?,
                    non_rational,
                    max_deviation,
                }
            }
            GuiSurfacingToolKind::FairSurface => {
                let surf_ref = body_refs
                    .first()
                    .ok_or_else(|| "FairSurface requires a picked target surface".to_string())?;
                let base_surface = resolve_surface_ref(snapshot, surf_ref)?;
                let (smooth_u, smooth_v, edge_influence) = self.fair_options();
                SurfacingOperation::FairSurface {
                    base_surface,
                    smoothing_factor: self.positive("smoothing_factor")?,
                    iterations: self.usize_param("iterations", 1, 100)?,
                    lock_boundary: self.param("lock_boundary")? != 0.0,
                    smooth_u,
                    smooth_v,
                    edge_influence,
                }
            }
            GuiSurfacingToolKind::AlignSurface => {
                if body_refs.len() < 2 {
                    return Err("AlignSurface requires 2 picked surfaces".into());
                }
                let master_surface = resolve_surface_ref(snapshot, &body_refs[0])?;
                let slave_surface = resolve_surface_ref(snapshot, &body_refs[1])?;
                let continuity = self.align_continuity()?;
                let gap = self.param("gap")?;
                let options = Some(self.align_options()?);
                SurfacingOperation::AlignSurface {
                    master_surface,
                    master_edge: SurfaceBoundaryEdge::UMax,
                    slave_surface,
                    slave_edge: SurfaceBoundaryEdge::UMin,
                    continuity,
                    gap: Some(gap),
                    options,
                }
            }
            GuiSurfacingToolKind::TrimSurface => {
                let surf_ref = body_refs
                    .first()
                    .ok_or_else(|| "TrimSurface requires a picked target surface".to_string())?;
                let base_surface = resolve_surface_ref(snapshot, surf_ref)?;
                let tool = if let Some(cr) = curve_refs.first() {
                    SurfaceTrimTool::Curve3D {
                        curve: resolve_curve_ref(snapshot, cr)?,
                        direction: None,
                    }
                } else if let Some(wp) = self
                    .picked_inputs
                    .iter()
                    .find(|p| matches!(p, SurfacingGeometryRef::WorkPlane { .. }))
                {
                    let (plane_origin, normal) = resolve_work_plane_ref(snapshot, wp)?;
                    SurfaceTrimTool::Plane {
                        origin: plane_origin,
                        normal,
                    }
                } else {
                    SurfaceTrimTool::UvLoop {
                        uv_loop: vec![
                            [self.param("u_min")?, self.param("v_min")?],
                            [self.param("u_max")?, self.param("v_min")?],
                            [self.param("u_max")?, self.param("v_max")?],
                            [self.param("u_min")?, self.param("v_max")?],
                        ],
                    }
                };
                SurfacingOperation::TrimSurface {
                    base_surface,
                    tool,
                    keep: self.trim_keep_region()?,
                }
            }
            GuiSurfacingToolKind::RebuildCurve => {
                if let Some(cr) = curve_refs.first() {
                    let curve = resolve_curve_ref(snapshot, cr)?;
                    let deg = self.usize_param("degree", 1, 7)?;
                    let spans = self.usize_param("spans", 1, 64)?;
                    SurfacingOperation::Curve3D {
                        kind: SurfacingCurveKind::RebuildCurve,
                        curve: rebuild_curve(&curve, deg, spans)?.curve,
                    }
                } else {
                    self.build_operation(origin)?
                }
            }
            GuiSurfacingToolKind::FairCurve => {
                if let Some(cr) = curve_refs.first() {
                    let curve = resolve_curve_ref(snapshot, cr)?;
                    let factor = self.positive("smoothing_factor")?.min(1.0);
                    let iters = self.usize_param("iterations", 1, 100)?;
                    SurfacingOperation::Curve3D {
                        kind: SurfacingCurveKind::FairCurve,
                        curve: fair_curve(&curve, factor, iters)?,
                    }
                } else {
                    self.build_operation(origin)?
                }
            }
            GuiSurfacingToolKind::LatticeFfd
            | GuiSurfacingToolKind::BendDeform
            | GuiSurfacingToolKind::TwistDeform
            | GuiSurfacingToolKind::TaperDeform
            | GuiSurfacingToolKind::StretchDeform => {
                if let Some(sr) = body_refs.first() {
                    let base_surface = resolve_surface_ref(snapshot, sr)?;
                    let (axis, range_min, range_max, lattice_counts) = self.deform_options();
                    let (kind, magnitude) = match self.tool {
                        GuiSurfacingToolKind::LatticeFfd => {
                            (SurfacingDeformKind::LatticeFfd, self.param("displacement")?)
                        }
                        GuiSurfacingToolKind::BendDeform => {
                            (SurfacingDeformKind::Bend, self.param("angle_deg")?)
                        }
                        GuiSurfacingToolKind::TwistDeform => {
                            (SurfacingDeformKind::Twist, self.param("rate_deg")?)
                        }
                        GuiSurfacingToolKind::TaperDeform => {
                            (SurfacingDeformKind::Taper, self.param("factor")?)
                        }
                        _ => (SurfacingDeformKind::Stretch, self.positive("scale")?),
                    };
                    SurfacingOperation::DeformSurface {
                        kind,
                        base_surface,
                        magnitude,
                        axis,
                        range_min,
                        range_max,
                        lattice_counts,
                    }
                } else {
                    self.build_operation(origin)?
                }
            }
            GuiSurfacingToolKind::NurbsToMesh => {
                let surf_ref = body_refs
                    .first()
                    .ok_or_else(|| "NurbsToMesh requires a picked target surface".to_string())?;
                let base_surface = resolve_surface_ref(snapshot, surf_ref)?;
                let resolution = self.usize_param("resolution", 2, 64)?;
                let max_edge = self.positive("max_edge_length")?;
                let mesh = tessellate_patch_to_mesh(&base_surface, resolution, max_edge);
                SurfacingOperation::MeshSurface {
                    kind: SurfacingMeshKind::NurbsToMesh,
                    mesh,
                    iterations: resolution as u32,
                    factor: max_edge,
                }
            }
            _ => self.build_operation(origin)?,
        };
        Ok((op, refs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::{
        history::{DocumentEditHistory, DocumentSnapshot},
        identity::RecipeIdAllocator,
        parameter::ParameterCollection,
        units::UnitsOfMeasure,
    };

    fn empty_snapshot() -> DocumentSnapshot {
        DocumentSnapshot {
            work_geometry: Default::default(),
            sketches: Default::default(),
            attributes: Default::default(),
            attachments: Default::default(),
            interests: Default::default(),
            resources: Default::default(),
            assets: Default::default(),
            model_states: None,
            ipart_factory: None,
            assembly: None,
            drawing: None,
            body_names: Default::default(),
            origin_visibility: Default::default(),
            export_objects: Default::default(),
            design_views: Default::default(),
            part_design_views: None,
            sketch_settings: None,
            parameters: ParameterCollection::new(UnitsOfMeasure::default()),
            properties: Default::default(),
        }
    }

    #[test]
    fn pick_mode_gates_can_accept_and_builds_from_document_surfaces() {
        let mut skin = SurfacingToolSession::new_pick_mode(GuiSurfacingToolKind::Skin);
        assert!(!skin.can_accept(), "Skin in pick mode needs 2 curves");
        skin.add_pick(SurfacingGeometryRef::SketchCurve {
            sketch: "Sketch1".into(),
            entity_index: Some(0),
        });
        assert!(!skin.can_accept(), "Skin still needs second curve");
        skin.add_pick(SurfacingGeometryRef::SketchCurve {
            sketch: "Sketch2".into(),
            entity_index: Some(0),
        });
        assert!(skin.can_accept(), "Skin enabled once 2 curves picked");
        skin.clear_picks();
        assert!(!skin.can_accept(), "Skin disabled after clearing picks");

        // Default direct mode keeps can_accept() == true for backwards compatibility.
        let direct = SurfacingToolSession::new(GuiSurfacingToolKind::Skin);
        assert!(direct.can_accept());

        // Build a Part DocumentSnapshot with an existing surface feature and extend it via pick.
        let mut history =
            DocumentEditHistory::new(empty_snapshot(), RecipeIdAllocator::default()).unwrap();
        let plane_def = SurfacingFeatureDefinition::new(SurfacingOperation::PrimitivePlane {
            origin: [0.0; 3],
            u_axis: [1.0, 0.0, 0.0],
            v_axis: [0.0, 1.0, 0.0],
            width: 4.0,
            height: 4.0,
            degree: None,
            spans: None,
        })
        .unwrap();
        let tok = history.begin("Create FloorPlane").unwrap();
        history
            .edit(&tok, |snap, ids| {
                snap.create_surfacing_feature("FloorPlane", plane_def, ids)
            })
            .unwrap();
        history.commit(&tok, false).unwrap();

        let mut ext = SurfacingToolSession::new_pick_mode(GuiSurfacingToolKind::ExtendSurface);
        assert!(
            !ext.can_accept(),
            "ExtendSurface in pick mode needs 1 surface"
        );
        assert!(
            ext.build_definition_from_snapshot(history.snapshot(), [0.0; 3])
                .is_err()
        );
        ext.add_pick(SurfacingGeometryRef::SurfaceBody {
            feature: "FloorPlane".into(),
            face_index: 0,
        });
        assert!(ext.can_accept());
        let def = ext
            .build_definition_from_snapshot(history.snapshot(), [0.0; 3])
            .expect("build associative ExtendSurface from picked FloorPlane");
        assert_eq!(def.input_refs().body_refs.len(), 1);
        let patch = def.operation().build_patch().expect("extended patch");
        assert!(patch.eval(patch.u_domain().1, 0.5)[0] > 5.9);
    }
}

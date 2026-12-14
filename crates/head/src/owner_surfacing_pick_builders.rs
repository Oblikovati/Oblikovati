// SPDX-License-Identifier: GPL-2.0-only
//! Associative `SurfacingOperation` builders driven by picked document geometry inputs
//! for `SurfacingToolSession` (M49; #4250–#4254, #4261).

use super::super::{
    SurfacingToolSession,
    builders_ext::{blend_curve_options_from_session, tessellate_patch_to_mesh},
};
use oblikovati_gui::GuiSurfacingToolKind;
use oblikovati_model::{
    feature::surfacing_feature::{
        SurfaceTrimTool, SurfacingCurveKind, SurfacingDeformKind, SurfacingGeometryRef,
        SurfacingInputRefs, SurfacingMeshKind, SurfacingOperation, resolve_curve_ref,
        resolve_surface_ref, resolve_work_plane_ref,
    },
    history::DocumentSnapshot,
    surfacing::{
        align_rebuild::{fair_curve, rebuild_curve},
        build_blend_between_curves,
        curve_tools::curve_fillet,
        fillets_blends::{FilletTrimType, SurfaceFilletSpec},
        symmetry::SurfaceBoundaryEdge,
        trim_extend::TrimKeepRegion,
    },
};

impl SurfacingToolSession {
    pub(super) fn build_operation_from_picks(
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
        let mut refs = SurfacingInputRefs {
            sketch_curve_refs: curve_refs.clone(),
            body_refs: body_refs.clone(),
            face_refs: Vec::new(),
            parameter_expressions: self.param_expressions.clone(),
            ..Default::default()
        };
        refs.bind_ids(snapshot);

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
                    parallel: self
                        .params
                        .get("generation_mode")
                        .copied()
                        .unwrap_or(0.0)
                        .round() as usize
                        == 1,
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
                let (axis_origin, axis_dir) = if let Some(axis_ref) = curve_refs.get(1) {
                    let axis_curve = resolve_curve_ref(snapshot, axis_ref)?;
                    let (t0, t1) = axis_curve.domain();
                    let p0 = axis_curve.eval(t0);
                    let p1 = axis_curve.eval(t1);
                    let d = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
                    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                    if len > 1e-6 {
                        (p0, [d[0] / len, d[1] / len, d[2] / len])
                    } else {
                        (origin, self.revolve_axis_dir())
                    }
                } else {
                    (origin, self.revolve_axis_dir())
                };
                SurfacingOperation::Revolve {
                    profile,
                    axis_origin,
                    axis_dir,
                    angle_rad: angle_deg.to_radians(),
                }
            }
            GuiSurfacingToolKind::BlendCurve => {
                if curve_refs.len() < 2 {
                    return Err("BlendCurve requires 2 picked curves".into());
                }
                let c1 = resolve_curve_ref(snapshot, &curve_refs[0])?;
                let c2 = resolve_curve_ref(snapshot, &curve_refs[1])?;
                let opts = blend_curve_options_from_session(self)?;
                let res = build_blend_between_curves(&c1, &c2, &opts)?;
                SurfacingOperation::Curve3D {
                    kind: SurfacingCurveKind::BlendCurve,
                    curve: res.curve,
                }
            }
            GuiSurfacingToolKind::CurveFillet => {
                if curve_refs.len() < 2 {
                    return Err("CurveFillet requires 2 picked curves".into());
                }
                let ca = resolve_curve_ref(snapshot, &curve_refs[0])?;
                let cb = resolve_curve_ref(snapshot, &curve_refs[1])?;
                let radius = self.positive("radius")?;
                let fillet = curve_fillet(&ca, &cb, radius, true)?;
                SurfacingOperation::Curve3D {
                    kind: SurfacingCurveKind::CurveFillet,
                    curve: fillet.fillet_arc,
                }
            }
            GuiSurfacingToolKind::ProjectCos => {
                let cr = curve_refs
                    .first()
                    .ok_or_else(|| "ProjectCos requires a picked curve".to_string())?;
                let surf_ref = body_refs
                    .first()
                    .ok_or_else(|| "ProjectCos requires a picked target surface".to_string())?;
                let curve = resolve_curve_ref(snapshot, cr)?;
                let (base_surface, base_body) =
                    oblikovati_model::feature::surfacing_feature::resolve_surface_body_ref(
                        snapshot, surf_ref,
                    )?;
                SurfacingOperation::TrimSurface {
                    base_surface,
                    base_body: base_body.map(Box::new),
                    tool: SurfaceTrimTool::Curve3D {
                        curve,
                        direction: None,
                    },
                    keep: TrimKeepRegion::KeepInside,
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
                let (base_surface, base_body) =
                    oblikovati_model::feature::surfacing_feature::resolve_surface_body_ref(
                        snapshot, surf_ref,
                    )?;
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
                    base_body: base_body.map(Box::new),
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
                        axis_origin: None,
                        range_min,
                        range_max,
                        lattice_counts,
                    }
                } else {
                    self.build_operation(origin)?
                }
            }
            GuiSurfacingToolKind::EditCvs => {
                let offset = self.edit_cvs_offset()?;
                if let Some(surf_ref) = body_refs.first() {
                    let base_surface = resolve_surface_ref(snapshot, surf_ref)?;
                    SurfacingOperation::CvSculpt {
                        base_surface,
                        offsets: vec![offset],
                    }
                } else if let Some(target) =
                    crate::owner::surfacing_studio::curve_cv_edit::resolve_picked_curve3d_target(
                        snapshot,
                        &self.picked_inputs,
                    )
                {
                    let mut curve = target.curve;
                    crate::owner::surfacing_studio::curve_cv_edit::apply_direct_curve_cv_delta(
                        &mut curve,
                        offset.u_index,
                        offset.delta_uvn,
                    )?;
                    SurfacingOperation::Curve3D {
                        kind: target.kind,
                        curve,
                    }
                } else if let Some(cr) = curve_refs.first() {
                    let mut curve = resolve_curve_ref(snapshot, cr)?;
                    crate::owner::surfacing_studio::curve_cv_edit::apply_direct_curve_cv_delta(
                        &mut curve,
                        offset.u_index,
                        offset.delta_uvn,
                    )?;
                    SurfacingOperation::Curve3D {
                        kind: SurfacingCurveKind::CvCurve,
                        curve,
                    }
                } else {
                    return Err("EditCvs requires a picked target surface or curve".to_string());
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

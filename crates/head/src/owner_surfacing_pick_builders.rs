// SPDX-License-Identifier: GPL-2.0-only
//! Associative `SurfacingOperation` builders driven by picked document geometry inputs
//! for `SurfacingToolSession` (M49; #4250–#4254, #4261).

use super::super::SurfacingToolSession;
use oblikovati_gui::GuiSurfacingToolKind;
use oblikovati_model::{
    feature::surfacing_feature::{
        SurfaceTrimTool, SurfacingCurveKind, SurfacingGeometryRef, SurfacingInputRefs,
        SurfacingOperation, resolve_curve_ref, resolve_surface_ref, resolve_work_plane_ref,
    },
    history::DocumentSnapshot,
    surfacing::{
        BlendCurveSpec, BlendEndpointState, ContinuityOrder, CurveEnd,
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
                let scale = self.positive("scale")?;
                let continuity = match self.usize_param("continuity", 0, 3)? {
                    0 => ContinuityOrder::G0Position,
                    1 => ContinuityOrder::G1Tangent,
                    2 => ContinuityOrder::G2Curvature,
                    _ => ContinuityOrder::G3CurvatureRate,
                };
                let spec = BlendCurveSpec {
                    start: BlendEndpointState::from_curve_start(&c1, CurveEnd::End)?,
                    end: BlendEndpointState::from_curve_end(&c2, CurveEnd::Start)?,
                    continuity_a: continuity,
                    continuity_b: continuity,
                    scale_a: scale,
                    scale_b: scale,
                };
                SurfacingOperation::Curve3D {
                    kind: SurfacingCurveKind::BlendCurve,
                    curve: spec.build()?,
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
                let base_surface = resolve_surface_ref(snapshot, surf_ref)?;
                SurfacingOperation::TrimSurface {
                    base_surface,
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
                SurfacingOperation::RebuildSurface {
                    base_surface,
                    u_degree: self.usize_param("u_degree", 1, 7)?,
                    v_degree: self.usize_param("v_degree", 1, 7)?,
                    u_spans: self.usize_param("u_spans", 1, 32)?,
                    v_spans: self.usize_param("v_spans", 1, 32)?,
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
                SurfacingOperation::AlignSurface {
                    master_surface,
                    master_edge: SurfaceBoundaryEdge::UMax,
                    slave_surface,
                    slave_edge: SurfaceBoundaryEdge::UMin,
                    continuity,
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
            _ => self.build_operation(origin)?,
        };
        Ok((op, refs))
    }
}

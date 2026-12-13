// SPDX-License-Identifier: GPL-2.0-only
//! Curve, Curve Edit, Deform, and Mesh `SurfacingOperation` builders for `SurfacingToolSession`
//! (M49 Product Fix 5; #4250, #4258, #4259, #4261).

#[path = "owner_surfacing_builders_helpers.rs"]
mod helpers;
pub(super) use helpers::{blend_curve_options_from_session, tessellate_patch_to_mesh};

use super::SurfacingToolSession;
use helpers::{build_keypoint_from_points, cubic_patch, sample_cubic_curve, sample_grid_mesh};
use oblikovati_gui::GuiSurfacingToolKind;
use oblikovati_model::{
    feature::surfacing_feature::{
        SurfaceTrimTool, SurfacingCurveKind, SurfacingDeformKind, SurfacingMeshKind,
        SurfacingOperation,
    },
    surfacing::{
        NurbsCurve3D,
        align_rebuild::{fair_curve, rebuild_curve},
        build_blend_between_curves,
        curve_tools::{curve_fillet, planarize_curve, reverse_curve},
        keypoint_curves::{keypoint_arc_three_point, keypoint_circle, keypoint_line},
        primary_surfaces::{NurbsSurfacePatch, primitive_plane},
        trim_extend::TrimKeepRegion,
    },
};

impl SurfacingToolSession {
    pub(super) fn build_ext_operation(
        &self,
        tool: GuiSurfacingToolKind,
        origin: [f64; 3],
    ) -> Result<SurfacingOperation, String> {
        match tool {
            GuiSurfacingToolKind::CvCurve => self.build_cv_curve(origin),
            GuiSurfacingToolKind::EditPointCurve => self.build_edit_point_curve(origin),
            GuiSurfacingToolKind::BlendCurve => self.build_blend_curve(origin),
            GuiSurfacingToolKind::KeypointCurve => self.build_keypoint_curve(origin),
            GuiSurfacingToolKind::CurveFillet => self.build_curve_fillet(origin),
            GuiSurfacingToolKind::ReverseCurve => self.build_reverse_curve(origin),
            GuiSurfacingToolKind::RebuildCurve => self.build_rebuild_curve(origin),
            GuiSurfacingToolKind::FairCurve => self.build_fair_curve(origin),
            GuiSurfacingToolKind::PlanarizeCurve => self.build_planarize_curve(origin),
            GuiSurfacingToolKind::ProjectCos => self.build_project_cos(origin),
            GuiSurfacingToolKind::OffsetCurve => self.build_offset_curve(origin),
            GuiSurfacingToolKind::EditCvs => {
                Err("EditCvs requires a picked target surface".to_string())
            }
            GuiSurfacingToolKind::LatticeFfd => self.build_lattice_ffd(origin),
            GuiSurfacingToolKind::BendDeform => self.build_bend_deform(origin),
            GuiSurfacingToolKind::TwistDeform => self.build_twist_deform(origin),
            GuiSurfacingToolKind::TaperDeform => self.build_taper_deform(origin),
            GuiSurfacingToolKind::StretchDeform => self.build_stretch_deform(origin),
            GuiSurfacingToolKind::NurbsToMesh => self.build_nurbs_to_mesh(origin),
            GuiSurfacingToolKind::MeshSmooth => self.build_mesh_smooth(origin),
            GuiSurfacingToolKind::MeshReduce => self.build_mesh_reduce(origin),
            GuiSurfacingToolKind::MeshHoleFill => self.build_mesh_hole_fill(origin),
            GuiSurfacingToolKind::MeshOffset => self.build_mesh_offset(origin),
            GuiSurfacingToolKind::FitNurbsFromMesh => self.build_fit_nurbs_from_mesh(origin),
            _ => Err(format!("surfacing tool {tool:?}: unexpected ext dispatch")),
        }
    }

    /// Evaluate an in-progress live preview curve from viewport-placed points (if >= 2 placed).
    pub(crate) fn preview_curve(&self) -> Option<NurbsCurve3D> {
        if self.placed_points.len() < 2 {
            return None;
        }
        match self.tool {
            GuiSurfacingToolKind::CvCurve => {
                let degree = self.usize_param("degree", 1, 7).unwrap_or(3);
                let spacing = self.curve_knot_spacing();
                let progressive = self.curve_progressive_degree();
                NurbsCurve3D::from_cvs_with_options(
                    degree,
                    self.placed_points.clone(),
                    None,
                    spacing,
                    progressive,
                )
                .ok()
            }
            GuiSurfacingToolKind::EditPointCurve => {
                let degree = self.usize_param("degree", 1, 7).unwrap_or(3);
                let spacing = self.curve_knot_spacing();
                let progressive = self.curve_progressive_degree();
                NurbsCurve3D::interpolate_edit_points_with_options(
                    degree,
                    &self.placed_points,
                    spacing,
                    progressive,
                )
                .ok()
            }
            GuiSurfacingToolKind::KeypointCurve => {
                let kind = self.usize_param("kind", 0, 2).unwrap_or(0);
                build_keypoint_from_points(kind, &self.placed_points).ok()
            }
            _ => None,
        }
    }

    fn build_cv_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let degree = self.usize_param("degree", 1, 7)?;
        let spacing = self.curve_knot_spacing();
        let progressive = self.curve_progressive_degree();
        let cvs = if self.placed_points.len() >= 2 {
            self.placed_points.clone()
        } else {
            let len = self.positive("length")?;
            let height = self.param("height")?;
            vec![
                origin,
                [origin[0] + len / 3.0, origin[1], origin[2] + height],
                [origin[0] + 2.0 * len / 3.0, origin[1], origin[2] + height],
                [origin[0] + len, origin[1], origin[2]],
            ]
        };
        let curve = NurbsCurve3D::from_cvs_with_options(degree, cvs, None, spacing, progressive)?;
        Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::CvCurve,
            curve,
        })
    }

    fn build_edit_point_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let degree = self.usize_param("degree", 1, 7)?;
        let spacing = self.curve_knot_spacing();
        let progressive = self.curve_progressive_degree();
        let curve = if self.placed_points.len() >= 2 {
            NurbsCurve3D::interpolate_edit_points_with_options(
                degree,
                &self.placed_points,
                spacing,
                progressive,
            )?
        } else {
            let len = self.positive("length")?;
            let height = self.param("height")?;
            let pts = [
                origin,
                [origin[0] + len / 3.0, origin[1], origin[2] + height],
                [origin[0] + 2.0 * len / 3.0, origin[1], origin[2] - height],
                [origin[0] + len, origin[1], origin[2]],
            ];
            NurbsCurve3D::interpolate_edit_points_with_options(degree, &pts, spacing, progressive)?
        };
        Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::EditPointCurve,
            curve,
        })
    }

    fn build_blend_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let gap = self.positive("gap")?;
        let opts = blend_curve_options_from_session(self)?;
        let c1 = NurbsCurve3D::line([origin[0] - 2.0, origin[1], origin[2]], origin);
        let c2 = NurbsCurve3D::line(
            [origin[0] + gap, origin[1] + gap, origin[2]],
            [origin[0] + gap, origin[1] + gap + 2.0, origin[2]],
        );
        let res = build_blend_between_curves(&c1, &c2, &opts)?;
        Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::BlendCurve,
            curve: res.curve,
        })
    }

    fn build_keypoint_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let kind = self.usize_param("kind", 0, 2)?;
        let curve = if self.placed_points.len() >= 2 {
            build_keypoint_from_points(kind, &self.placed_points)?
        } else {
            let radius = self.positive("radius")?;
            let len = self.positive("length")?;
            match kind {
                0 => keypoint_line(origin, [origin[0] + len, origin[1], origin[2]])?,
                1 => keypoint_arc_three_point(
                    origin,
                    [origin[0] + radius, origin[1] + radius, origin[2]],
                    [origin[0] + 2.0 * radius, origin[1], origin[2]],
                )?,
                _ => keypoint_circle(origin, [0.0, 0.0, 1.0], radius)?,
            }
        };
        Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::KeypointCurve,
            curve,
        })
    }

    fn build_curve_fillet(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let radius = self.positive("radius")?;
        let len = self.positive("length")?.max(radius * 2.5);
        let ca = NurbsCurve3D::line([origin[0] - len, origin[1], origin[2]], origin);
        let cb = NurbsCurve3D::line(origin, [origin[0], origin[1] + len, origin[2]]);
        let fillet = curve_fillet(&ca, &cb, radius, true)?;
        Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::CurveFillet,
            curve: fillet.fillet_arc,
        })
    }

    fn build_reverse_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = sample_cubic_curve(origin, self.positive("length")?, self.param("height")?)?;
        let curve = reverse_curve(&base);
        Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::ReverseCurve,
            curve,
        })
    }

    fn build_rebuild_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = sample_cubic_curve(origin, self.positive("length")?, self.param("height")?)?;
        let degree = self.usize_param("degree", 1, 7)?;
        let spans = self.usize_param("spans", 1, 64)?;
        let curve = rebuild_curve(&base, degree, spans)?.curve;
        Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::RebuildCurve,
            curve,
        })
    }

    fn build_fair_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = sample_cubic_curve(origin, self.positive("length")?, self.param("height")?)?;
        let smoothing_factor = self.positive("smoothing_factor")?.min(1.0);
        let iterations = self.usize_param("iterations", 1, 100)?;
        let curve = fair_curve(&base, smoothing_factor, iterations)?;
        Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::FairCurve,
            curve,
        })
    }

    fn build_planarize_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = sample_cubic_curve(origin, self.positive("length")?, self.param("height")?)?;
        let curve = planarize_curve(&base, Some(origin), Some([0.0, 0.0, 1.0]))?;
        Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::PlanarizeCurve,
            curve,
        })
    }

    fn build_project_cos(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let base_surface = primitive_plane(origin, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], width, height)
            .map_err(|e| e.to_string())?;
        let curve = NurbsCurve3D::line(
            [origin[0], origin[1] + height * 0.5, origin[2] + 1.0],
            [origin[0] + width, origin[1] + height * 0.5, origin[2] + 1.0],
        );
        Ok(SurfacingOperation::TrimSurface {
            base_surface,
            base_body: None,
            tool: SurfaceTrimTool::Curve3D {
                curve,
                direction: Some([0.0, 0.0, -1.0]),
            },
            keep: TrimKeepRegion::KeepInside,
        })
    }

    fn build_offset_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let len = self.positive("length")?;
        let distance = self.positive("distance")?;
        let curve = NurbsCurve3D::line(
            [origin[0], origin[1] + distance, origin[2]],
            [origin[0] + len, origin[1] + distance, origin[2]],
        );
        Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::OffsetCurve,
            curve,
        })
    }

    fn build_deform_op(
        &self,
        kind: SurfacingDeformKind,
        base_surface: NurbsSurfacePatch,
        magnitude: f64,
    ) -> SurfacingOperation {
        let (axis, range_min, range_max, lattice_counts) = self.deform_options();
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
    }

    fn build_lattice_ffd(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = cubic_patch(origin, self.positive("width")?, self.positive("height")?)?;
        Ok(self.build_deform_op(
            SurfacingDeformKind::LatticeFfd,
            base,
            self.param("displacement")?,
        ))
    }

    fn build_bend_deform(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = cubic_patch(origin, self.positive("width")?, self.positive("height")?)?;
        Ok(self.build_deform_op(SurfacingDeformKind::Bend, base, self.param("angle_deg")?))
    }

    fn build_twist_deform(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = cubic_patch(origin, self.positive("width")?, self.positive("height")?)?;
        Ok(self.build_deform_op(SurfacingDeformKind::Twist, base, self.param("rate_deg")?))
    }

    fn build_taper_deform(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = cubic_patch(origin, self.positive("width")?, self.positive("height")?)?;
        Ok(self.build_deform_op(SurfacingDeformKind::Taper, base, self.param("factor")?))
    }

    fn build_stretch_deform(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = cubic_patch(origin, self.positive("width")?, self.positive("height")?)?;
        Ok(self.build_deform_op(SurfacingDeformKind::Stretch, base, self.positive("scale")?))
    }

    fn build_nurbs_to_mesh(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let resolution = self.usize_param("resolution", 2, 64)?;
        let max_edge = self.positive("max_edge_length")?;
        let grid_n = resolution
            .max(((width / max_edge).ceil() as usize) + 1)
            .clamp(3, 65);
        let mesh = sample_grid_mesh(origin, width, grid_n, false);
        Ok(SurfacingOperation::MeshSurface {
            kind: SurfacingMeshKind::NurbsToMesh,
            mesh,
            iterations: resolution as u32,
            factor: max_edge,
        })
    }

    fn build_mesh_smooth(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let mesh = sample_grid_mesh(origin, self.positive("width")?, 4, false);
        let iterations = self.usize_param("iterations", 1, 50)? as u32;
        Ok(SurfacingOperation::MeshSurface {
            kind: SurfacingMeshKind::MeshSmooth,
            mesh,
            iterations,
            factor: 0.5,
        })
    }

    fn build_mesh_reduce(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let mesh = sample_grid_mesh(origin, self.positive("width")?, 5, false);
        let target = self.usize_param("target_triangles", 4, 200)? as u32;
        Ok(SurfacingOperation::MeshSurface {
            kind: SurfacingMeshKind::MeshReduce,
            mesh,
            iterations: target,
            factor: 0.0,
        })
    }

    fn build_mesh_hole_fill(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let mesh = sample_grid_mesh(origin, self.positive("width")?, 4, true);
        let fill_mode = self.usize_param("fill_mode", 0, 2).unwrap_or(0) as f64;
        let max_edges = self
            .usize_param("max_boundary_edges", 3, 1000)
            .unwrap_or(64) as u32;
        Ok(SurfacingOperation::MeshSurface {
            kind: SurfacingMeshKind::MeshHoleFill,
            mesh,
            iterations: max_edges,
            factor: fill_mode,
        })
    }

    fn build_mesh_offset(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let mesh = sample_grid_mesh(origin, self.positive("width")?, 4, false);
        let distance = self.param("distance")?;
        Ok(SurfacingOperation::MeshSurface {
            kind: SurfacingMeshKind::MeshOffset,
            mesh,
            iterations: 0,
            factor: distance,
        })
    }

    fn build_fit_nurbs_from_mesh(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let mesh = sample_grid_mesh(origin, self.positive("width")?, 4, false);
        let u_deg = self.usize_param("u_degree", 1, 3)? as u32;
        let v_deg = self.usize_param("v_degree", 1, 3)? as f64;
        Ok(SurfacingOperation::MeshSurface {
            kind: SurfacingMeshKind::FitNurbsFromMesh,
            mesh,
            iterations: u_deg,
            factor: v_deg,
        })
    }
}

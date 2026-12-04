// SPDX-License-Identifier: GPL-2.0-only
//! Curve, Curve Edit, Deform, and Mesh `SurfacingOperation` builders for `SurfacingToolSession`
//! (M49 Product Fix 1; #4250, #4258, #4259).

use super::SurfacingToolSession;
use oblikovati_gui::GuiSurfacingToolKind;
use oblikovati_model::{
    feature::surfacing_feature::{SurfaceTrimTool, SurfacingOperation},
    surfacing::{
        BlendCurveSpec, BlendEndpointState, ContinuityOrder, CurveEnd, NurbsCurve3D,
        curve_tools::{curve_fillet, planarize_curve, reverse_curve},
        deform::{LatticeFfdBox, SpaceDeformer, apply_space_deformer_to_surface},
        keypoint_curves::{keypoint_arc_three_point, keypoint_circle, keypoint_line},
        mesh::{
            TriangleMesh, decimate_mesh_shortest_edge, fill_planar_boundary_holes,
            fit_nurbs_patch_to_points, mesh_offset, taubin_smooth_mesh,
        },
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
            GuiSurfacingToolKind::LatticeFfd => self.build_lattice_ffd(origin),
            GuiSurfacingToolKind::BendDeform => self.build_bend_deform(origin),
            GuiSurfacingToolKind::TwistDeform => self.build_twist_deform(origin),
            GuiSurfacingToolKind::TaperDeform => self.build_taper_deform(origin),
            GuiSurfacingToolKind::StretchDeform => self.build_stretch_deform(origin),
            GuiSurfacingToolKind::MeshSmooth => self.build_mesh_smooth(origin),
            GuiSurfacingToolKind::MeshReduce => self.build_mesh_reduce(origin),
            GuiSurfacingToolKind::MeshHoleFill => self.build_mesh_hole_fill(origin),
            GuiSurfacingToolKind::MeshOffset => self.build_mesh_offset(origin),
            GuiSurfacingToolKind::FitNurbsFromMesh => self.build_fit_nurbs_from_mesh(origin),
            _ => Err(format!("surfacing tool {tool:?}: unexpected ext dispatch")),
        }
    }

    fn build_cv_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let len = self.positive("length")?;
        let height = self.param("height")?;
        let degree = self.usize_param("degree", 1, 5)?;
        let cvs = vec![
            origin,
            [origin[0] + len / 3.0, origin[1], origin[2] + height],
            [origin[0] + 2.0 * len / 3.0, origin[1], origin[2] + height],
            [origin[0] + len, origin[1], origin[2]],
        ];
        let curve = NurbsCurve3D::from_cvs(degree.min(cvs.len() - 1), cvs, None)?;
        ribbon_from_curve(&curve, 1.0)
    }

    fn build_edit_point_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let len = self.positive("length")?;
        let height = self.param("height")?;
        let degree = self.usize_param("degree", 1, 3)?;
        let pts = [
            origin,
            [origin[0] + len / 3.0, origin[1], origin[2] + height],
            [origin[0] + 2.0 * len / 3.0, origin[1], origin[2] - height],
            [origin[0] + len, origin[1], origin[2]],
        ];
        let curve = NurbsCurve3D::interpolate_edit_points(degree, &pts)?;
        ribbon_from_curve(&curve, 1.0)
    }

    fn build_blend_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let gap = self.positive("gap")?;
        let scale = self.positive("scale")?;
        let continuity = match self.usize_param("continuity", 0, 3)? {
            0 => ContinuityOrder::G0Position,
            1 => ContinuityOrder::G1Tangent,
            2 => ContinuityOrder::G2Curvature,
            _ => ContinuityOrder::G3CurvatureRate,
        };
        let c1 = NurbsCurve3D::line([origin[0] - 2.0, origin[1], origin[2]], origin);
        let c2 = NurbsCurve3D::line(
            [origin[0] + gap, origin[1] + gap, origin[2]],
            [origin[0] + gap, origin[1] + gap + 2.0, origin[2]],
        );
        let spec = BlendCurveSpec {
            start: BlendEndpointState::from_curve_start(&c1, CurveEnd::End)?,
            end: BlendEndpointState::from_curve_end(&c2, CurveEnd::Start)?,
            continuity_a: continuity,
            continuity_b: continuity,
            scale_a: scale,
            scale_b: scale,
        };
        let blend = spec.build()?;
        ribbon_from_curve(&blend, 1.0)
    }

    fn build_keypoint_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let kind = self.usize_param("kind", 0, 2)?;
        let radius = self.positive("radius")?;
        let len = self.positive("length")?;
        let curve = match kind {
            0 => keypoint_line(origin, [origin[0] + len, origin[1], origin[2]])?,
            1 => keypoint_arc_three_point(
                origin,
                [origin[0] + radius, origin[1] + radius, origin[2]],
                [origin[0] + 2.0 * radius, origin[1], origin[2]],
            )?,
            _ => keypoint_circle(origin, [0.0, 0.0, 1.0], radius)?,
        };
        ribbon_from_curve(&curve, 1.0)
    }

    fn build_curve_fillet(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let radius = self.positive("radius")?;
        let len = self.positive("length")?.max(radius * 2.5);
        let ca = NurbsCurve3D::line([origin[0] - len, origin[1], origin[2]], origin);
        let cb = NurbsCurve3D::line(origin, [origin[0], origin[1] + len, origin[2]]);
        let fillet = curve_fillet(&ca, &cb, radius, true)?;
        ribbon_from_curve(&fillet.fillet_arc, 1.0)
    }

    fn build_reverse_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = sample_cubic_curve(origin, self.positive("length")?, self.param("height")?)?;
        let reversed = reverse_curve(&base);
        ribbon_from_curve(&reversed, 1.0)
    }

    fn build_rebuild_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = sample_cubic_curve(origin, self.positive("length")?, self.param("height")?)?;
        let samples: Vec<[f64; 3]> = (0..=4).map(|i| base.eval(i as f64 / 4.0)).collect();
        let rebuilt = NurbsCurve3D::interpolate_edit_points(3, &samples)?;
        ribbon_from_curve(&rebuilt, 1.0)
    }

    fn build_fair_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let len = self.positive("length")?;
        let height = self.param("height")?;
        let mut cvs = vec![
            origin,
            [origin[0] + len / 3.0, origin[1], origin[2] + height * 0.5],
            [
                origin[0] + 2.0 * len / 3.0,
                origin[1],
                origin[2] + height * 0.5,
            ],
            [origin[0] + len, origin[1], origin[2]],
        ];
        cvs[1][2] = 0.5 * (cvs[0][2] + cvs[2][2]);
        let faired = NurbsCurve3D::from_cvs(3, cvs, None)?;
        ribbon_from_curve(&faired, 1.0)
    }

    fn build_planarize_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let base = sample_cubic_curve(origin, self.positive("length")?, self.param("height")?)?;
        let planar = planarize_curve(&base, Some(origin), Some([0.0, 0.0, 1.0]))?;
        ribbon_from_curve(&planar, 1.0)
    }

    fn build_project_cos(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let base_surface = primitive_plane(origin, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], width, height)
            .map_err(|e| e.to_string())?;
        Ok(SurfacingOperation::TrimSurface {
            base_surface,
            tool: SurfaceTrimTool::UvLoop {
                uv_loop: vec![[0.15, 0.15], [0.85, 0.15], [0.85, 0.85], [0.15, 0.85]],
            },
            keep: TrimKeepRegion::KeepInside,
        })
    }

    fn build_offset_curve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let len = self.positive("length")?;
        let distance = self.positive("distance")?;
        let base = NurbsCurve3D::line(origin, [origin[0] + len, origin[1], origin[2]]);
        ribbon_from_curve(&base, distance)
    }

    fn build_lattice_ffd(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let disp = self.param("displacement")?;
        let patch = cubic_patch(origin, width, height)?;
        let mut lattice = LatticeFfdBox::from_bounds(
            [origin[0] - 0.1, origin[1] - 0.1, origin[2] - 1.0],
            [
                origin[0] + width + 0.1,
                origin[1] + height + 0.1,
                origin[2] + 1.0,
            ],
            3,
            3,
            2,
        )
        .map_err(|e| e.to_string())?;
        if let Some(cp) = lattice.control_points.get_mut(8) {
            cp[2] += disp;
        }
        let deformed = lattice.deform_surface(&patch).map_err(|e| e.to_string())?;
        Ok(rebuild_op_from_patch(deformed))
    }

    fn build_bend_deform(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let angle_rad = self.param("angle_deg")?.to_radians() / width.max(1.0);
        let patch = cubic_patch(origin, width, height)?;
        let deformer = SpaceDeformer::Bend {
            axis: [1.0, 0.0, 0.0],
            bend_dir: [0.0, 0.0, 1.0],
            origin,
            angle_rad,
        };
        let deformed =
            apply_space_deformer_to_surface(&patch, &deformer).map_err(|e| e.to_string())?;
        Ok(rebuild_op_from_patch(deformed))
    }

    fn build_twist_deform(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let rate_rad_per_unit = self.param("rate_deg")?.to_radians() / width.max(1.0);
        let patch = cubic_patch(origin, width, height)?;
        let deformer = SpaceDeformer::Twist {
            axis: [1.0, 0.0, 0.0],
            origin,
            rate_rad_per_unit,
        };
        let deformed =
            apply_space_deformer_to_surface(&patch, &deformer).map_err(|e| e.to_string())?;
        Ok(rebuild_op_from_patch(deformed))
    }

    fn build_taper_deform(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let factor = self.param("factor")?;
        let patch = cubic_patch(origin, width, height)?;
        let deformer = SpaceDeformer::Taper {
            axis: [1.0, 0.0, 0.0],
            origin,
            factor_per_unit: factor / width.max(1.0),
        };
        let deformed =
            apply_space_deformer_to_surface(&patch, &deformer).map_err(|e| e.to_string())?;
        Ok(rebuild_op_from_patch(deformed))
    }

    fn build_stretch_deform(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let scale = self.positive("scale")?;
        let patch = cubic_patch(origin, width, height)?;
        let deformer = SpaceDeformer::Stretch {
            axis: [1.0, 0.0, 0.0],
            origin,
            scale,
        };
        let deformed =
            apply_space_deformer_to_surface(&patch, &deformer).map_err(|e| e.to_string())?;
        Ok(rebuild_op_from_patch(deformed))
    }

    fn build_mesh_smooth(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let mesh = sample_grid_mesh(origin, self.positive("width")?, 4, false);
        let iters = self.usize_param("iterations", 1, 50)?;
        let smoothed =
            taubin_smooth_mesh(&mesh, 0.5, -0.53, iters, true).map_err(|e| e.to_string())?;
        fit_mesh_to_operation(&smoothed, 3, 3)
    }

    fn build_mesh_reduce(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let mesh = sample_grid_mesh(origin, self.positive("width")?, 5, false);
        let target = self.usize_param("target_triangles", 4, 200)?;
        let reduced = decimate_mesh_shortest_edge(&mesh, target).map_err(|e| e.to_string())?;
        fit_mesh_to_operation(&reduced, 2, 2)
    }

    fn build_mesh_hole_fill(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let mesh = sample_grid_mesh(origin, self.positive("width")?, 4, true);
        let filled = fill_planar_boundary_holes(&mesh).map_err(|e| e.to_string())?;
        fit_mesh_to_operation(&filled.mesh, 3, 3)
    }

    fn build_mesh_offset(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let mesh = sample_grid_mesh(origin, self.positive("width")?, 4, false);
        let distance = self.param("distance")?;
        let offset = mesh_offset(&mesh, distance).map_err(|e| e.to_string())?;
        fit_mesh_to_operation(&offset, 3, 3)
    }

    fn build_fit_nurbs_from_mesh(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let mesh = sample_grid_mesh(origin, self.positive("width")?, 4, false);
        let u_deg = self.usize_param("u_degree", 1, 3)?;
        let v_deg = self.usize_param("v_degree", 1, 3)?;
        fit_mesh_to_operation(&mesh, u_deg, v_deg)
    }
}

fn sample_cubic_curve(origin: [f64; 3], len: f64, height: f64) -> Result<NurbsCurve3D, String> {
    NurbsCurve3D::from_cvs(
        3,
        vec![
            origin,
            [origin[0] + len / 3.0, origin[1], origin[2] + height],
            [origin[0] + 2.0 * len / 3.0, origin[1], origin[2] - height],
            [origin[0] + len, origin[1], origin[2]],
        ],
        None,
    )
}

fn ribbon_from_curve(curve: &NurbsCurve3D, dy: f64) -> Result<SurfacingOperation, String> {
    let mut shifted = curve.clone();
    for cp in &mut shifted.control_points {
        cp[1] += dy;
    }
    Ok(SurfacingOperation::Skin {
        sections: vec![curve.clone(), shifted],
        options: None,
    })
}

fn cubic_patch(origin: [f64; 3], width: f64, height: f64) -> Result<NurbsSurfacePatch, String> {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            *pt = [
                origin[0] + width * (iu as f64 / 3.0),
                origin[1] + height * (iv as f64 / 3.0),
                origin[2],
            ];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).map_err(|e| e.to_string())
}

fn rebuild_op_from_patch(patch: NurbsSurfacePatch) -> SurfacingOperation {
    SurfacingOperation::RebuildSurface {
        u_degree: patch.u_degree,
        v_degree: patch.v_degree,
        u_spans: 1,
        v_spans: 1,
        base_surface: patch,
    }
}

fn sample_grid_mesh(origin: [f64; 3], size: f64, grid_n: usize, with_hole: bool) -> TriangleMesh {
    let mut vertices = Vec::with_capacity(grid_n * grid_n);
    for iy in 0..grid_n {
        for ix in 0..grid_n {
            let u = ix as f64 / (grid_n - 1) as f64;
            let v = iy as f64 / (grid_n - 1) as f64;
            let bump = if with_hole {
                0.0
            } else {
                0.25 * (std::f64::consts::PI * u).sin() * (std::f64::consts::PI * v).sin()
            };
            vertices.push([origin[0] + u * size, origin[1] + v * size, origin[2] + bump]);
        }
    }
    let mut triangles = Vec::new();
    for iy in 0..(grid_n - 1) {
        for ix in 0..(grid_n - 1) {
            if with_hole && ix == 1 && iy == 1 {
                continue;
            }
            let a = iy * grid_n + ix;
            let b = a + 1;
            let c = a + grid_n;
            let d = c + 1;
            triangles.push([a, b, d]);
            triangles.push([a, d, c]);
        }
    }
    TriangleMesh {
        vertices,
        triangles,
    }
}

fn fit_mesh_to_operation(
    mesh: &TriangleMesh,
    u_deg: usize,
    v_deg: usize,
) -> Result<SurfacingOperation, String> {
    let u_ctrl = (u_deg + 1).max(3);
    let v_ctrl = (v_deg + 1).max(3);
    let report = fit_nurbs_patch_to_points(&mesh.vertices, u_deg, v_deg, u_ctrl, v_ctrl)
        .map_err(|e| e.to_string())?;
    Ok(rebuild_op_from_patch(report.patch))
}

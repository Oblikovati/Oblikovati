// SPDX-License-Identifier: GPL-2.0-only
//! Geometric `SurfacingOperation` builders for `SurfacingToolSession` (M49 Step 8A).

use super::SurfacingToolSession;
use oblikovati_gui::GuiSurfacingToolKind;
use oblikovati_model::{
    feature::surfacing_feature::{SubdEdgeCrease, SurfaceTrimTool, SurfacingOperation},
    surfacing::{
        NurbsCurve3D,
        fillets_blends::{FilletTrimType, SurfaceFilletSpec},
        primary_surfaces::{NurbsSurfacePatch, primitive_plane},
        subd::SubdCage,
        symmetry::SurfaceBoundaryEdge,
        trim_extend::{TrimKeepRegion, trim_surface_with_uv_loop},
    },
};
use std::collections::BTreeMap;

impl SurfacingToolSession {
    pub(super) fn build_operation(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        match self.tool {
            GuiSurfacingToolKind::Skin => self.build_skin(origin),
            GuiSurfacingToolKind::Rail => self.build_rail(origin),
            GuiSurfacingToolKind::Square => self.build_square(origin),
            GuiSurfacingToolKind::SurfaceRevolve => self.build_revolve(origin),
            GuiSurfacingToolKind::SurfacePrimitive => self.build_primitive(origin),
            GuiSurfacingToolKind::SurfaceFillet => self.build_surface_fillet(origin),
            GuiSurfacingToolKind::TrimSurface => self.build_trim_surface(origin),
            GuiSurfacingToolKind::UntrimSurface => self.build_untrim_surface(origin),
            GuiSurfacingToolKind::ExtendSurface => self.build_extend_surface(origin),
            GuiSurfacingToolKind::AlignSurface => self.build_align_surface(origin),
            GuiSurfacingToolKind::RebuildSurface => self.build_rebuild_surface(origin),
            GuiSurfacingToolKind::FairSurface => self.build_fair_surface(origin),
            GuiSurfacingToolKind::SubdSurface => self.build_subd_surface(),
            other => self.build_ext_operation(other, origin),
        }
    }

    fn build_skin(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let length = self.positive("length")?;
        let crown = self.param("crown")?;
        let count = self.usize_param("sections", 2, 16)?;
        let mut sections = Vec::with_capacity(count);
        for i in 0..count {
            let t = i as f64 / (count - 1) as f64;
            let y = origin[1] + t * length;
            let z_bump = if count >= 3 {
                crown * (std::f64::consts::PI * t).sin()
            } else {
                0.0
            };
            let curve = if crown.abs() > 1e-9 && count == 2 {
                NurbsCurve3D::from_cvs(
                    2,
                    vec![
                        [origin[0], y, origin[2]],
                        [origin[0] + 0.5 * width, y, origin[2] + crown],
                        [origin[0] + width, y, origin[2]],
                    ],
                    None,
                )?
            } else {
                NurbsCurve3D::line(
                    [origin[0], y, origin[2] + z_bump],
                    [origin[0] + width, y, origin[2] + z_bump],
                )
            };
            sections.push(curve);
        }
        Ok(SurfacingOperation::Skin {
            sections,
            options: self.skin_options(),
        })
    }

    fn build_rail(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let crown = self.param("crown")?;
        let continuity = Some(self.continuity_param("continuity"));
        let parallel = self
            .params
            .get("generation_mode")
            .copied()
            .unwrap_or(0.0)
            .round() as usize
            == 1;
        let profile = if crown.abs() > 1e-9 {
            NurbsCurve3D::from_cvs(
                2,
                vec![
                    origin,
                    [origin[0], origin[1] + 0.5 * height, origin[2] + crown],
                    [origin[0], origin[1] + height, origin[2]],
                ],
                None,
            )?
        } else {
            NurbsCurve3D::line(origin, [origin[0], origin[1] + height, origin[2]])
        };
        let rail_1 = NurbsCurve3D::line(origin, [origin[0] + width, origin[1], origin[2]]);
        Ok(SurfacingOperation::Rail {
            profile,
            rail_1,
            rail_2: None,
            crown,
            continuity,
            parallel,
        })
    }

    fn build_square(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let length = self.positive("length")?;
        let crown = self.param("crown")?;
        let boundary_continuity = Some(self.continuity_param("boundary_continuity"));
        let p00 = origin;
        let p10 = [origin[0] + width, origin[1], origin[2]];
        let p01 = [origin[0], origin[1] + length, origin[2]];
        let p11 = [origin[0] + width, origin[1] + length, origin[2]];
        let c0 = if crown.abs() > 1e-9 {
            NurbsCurve3D::from_cvs(
                2,
                vec![
                    p00,
                    [origin[0] + 0.5 * width, origin[1], origin[2] + crown],
                    p10,
                ],
                None,
            )?
        } else {
            NurbsCurve3D::line(p00, p10)
        };
        let c1 = NurbsCurve3D::line(p01, p11);
        let d0 = NurbsCurve3D::line(p00, p01);
        let d1 = NurbsCurve3D::line(p10, p11);
        Ok(SurfacingOperation::Square {
            c0,
            c1,
            d0,
            d1,
            crown,
            boundary_continuity,
        })
    }

    fn build_revolve(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let radius = self.positive("radius")?;
        let height = self.positive("height")?;
        let angle_deg = self.positive("angle_deg")?;
        if angle_deg > 360.0 {
            return Err(format!(
                "surfacing tool SurfaceRevolve: angle_deg must be in (0, 360] (got {angle_deg})"
            ));
        }
        let profile = NurbsCurve3D::line(
            [origin[0] + radius, origin[1], origin[2]],
            [origin[0] + radius, origin[1], origin[2] + height],
        );
        Ok(SurfacingOperation::Revolve {
            profile,
            axis_origin: origin,
            axis_dir: [0.0, 0.0, 1.0],
            angle_rad: angle_deg.to_radians(),
        })
    }

    fn build_primitive(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let kind = self.usize_param("primitive_kind", 0, 5)?;
        match kind {
            0 => Ok(SurfacingOperation::PrimitivePlane {
                origin,
                u_axis: [1.0, 0.0, 0.0],
                v_axis: [0.0, 1.0, 0.0],
                width: self.positive("width")?,
                height: self
                    .positive("length")
                    .or_else(|_| self.positive("height"))?,
                degree: None,
                spans: None,
            }),
            1 => Ok(SurfacingOperation::PrimitiveCylinder {
                origin,
                axis: [0.0, 0.0, 1.0],
                radius: self.positive("radius")?,
                height: self.positive("height")?,
                degree: None,
                spans: None,
                sweep: None,
                caps: None,
            }),
            2 => Ok(SurfacingOperation::PrimitiveSphere {
                center: origin,
                radius: self.positive("radius")?,
                degree: None,
                spans: None,
                sweep: None,
            }),
            3 => {
                let top_radius = self.param("top_radius")?;
                if top_radius < 0.0 {
                    return Err(format!(
                        "surfacing tool SurfacePrimitive: top_radius must be >= 0 (got {top_radius})"
                    ));
                }
                Ok(SurfacingOperation::PrimitiveCone {
                    origin,
                    axis: [0.0, 0.0, 1.0],
                    bottom_radius: self
                        .positive("bottom_radius")
                        .or_else(|_| self.positive("radius"))?,
                    top_radius,
                    height: self.positive("height")?,
                    degree: None,
                    spans: None,
                    sweep: None,
                    caps: None,
                })
            }
            4 => {
                let major_radius = self.positive("major_radius")?;
                let minor_radius = self.positive("minor_radius")?;
                if minor_radius >= major_radius {
                    return Err(format!(
                        "surfacing tool SurfacePrimitive: minor_radius ({minor_radius}) must be < major_radius ({major_radius})"
                    ));
                }
                Ok(SurfacingOperation::PrimitiveTorus {
                    center: origin,
                    axis: [0.0, 0.0, 1.0],
                    major_radius,
                    minor_radius,
                    degree: None,
                    spans: None,
                    sweep: None,
                })
            }
            _ => {
                let w = self.positive("width")?;
                let d = self.positive("depth").unwrap_or(w);
                let h = self.positive("height")?;
                Ok(SurfacingOperation::PrimitiveCube {
                    origin,
                    size_x: w,
                    size_y: d,
                    size_z: h,
                    degree: None,
                    spans: None,
                })
            }
        }
    }

    fn build_surface_fillet(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let radius = self.positive("radius")?;
        let form_factor = self.positive("form_factor")?;
        let u_samples = self.usize_param("u_samples", 3, 64)?;
        let (mode, continuity, flip_normal_a, flip_normal_b) = self.fillet_options()?;
        let span = (radius * 6.0).max(6.0);
        let sa = primitive_plane(origin, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], span, span)
            .map_err(|e| e.to_string())?;
        let sb = primitive_plane(origin, [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], span, span)
            .map_err(|e| e.to_string())?;
        Ok(SurfacingOperation::SurfaceFillet {
            spec: Box::new(SurfaceFilletSpec {
                surface_a: sa,
                surface_b: sb,
                mode,
                radius,
                radius_law: None,
                form_factor,
                continuity,
                trim_type: FilletTrimType::Automatic,
                flip_normal_a,
                flip_normal_b,
                u_samples,
            }),
        })
    }

    fn build_trim_surface(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let u_min = self.param("u_min")?;
        let u_max = self.param("u_max")?;
        let v_min = self.param("v_min")?;
        let v_max = self.param("v_max")?;
        if !(0.0 < u_min
            && u_min < u_max
            && u_max < 1.0
            && 0.0 < v_min
            && v_min < v_max
            && v_max < 1.0)
        {
            return Err(
                "surfacing tool TrimSurface: expected 0 < u_min < u_max < 1 and 0 < v_min < v_max < 1"
                    .into(),
            );
        }
        let base_surface = primitive_plane(origin, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], width, height)
            .map_err(|e| e.to_string())?;
        Ok(SurfacingOperation::TrimSurface {
            base_surface,
            base_body: None,
            tool: SurfaceTrimTool::UvLoop {
                uv_loop: vec![
                    [u_min, v_min],
                    [u_max, v_min],
                    [u_max, v_max],
                    [u_min, v_max],
                ],
            },
            keep: self.trim_keep_region()?,
        })
    }

    fn build_untrim_surface(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let face_index = self.usize_param("face_index", 0, 64)?;
        let base = primitive_plane(origin, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], width, height)
            .map_err(|e| e.to_string())?;
        let trimmed = trim_surface_with_uv_loop(
            &base,
            &[[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
            TrimKeepRegion::KeepInside,
        )
        .map_err(|e| e.to_string())?;
        Ok(SurfacingOperation::UntrimSurface {
            body: Box::new(trimmed),
            face_index,
        })
    }

    fn build_extend_surface(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let distance = self.positive("distance")?;
        let (mode, edge, merge) = self.extend_options()?;
        let base_surface = primitive_plane(origin, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], width, height)
            .map_err(|e| e.to_string())?;
        Ok(SurfacingOperation::ExtendSurface {
            base_surface,
            edge,
            distance: Some(distance),
            percent: None,
            mode,
            merge,
        })
    }

    fn build_align_surface(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let gap = self.param("gap")?;
        if !gap.is_finite() || !(0.0..=100.0).contains(&gap) {
            return Err(format!(
                "surfacing tool AlignSurface: gap must be finite and between 0.0 and 100.0 (got {gap})"
            ));
        }
        let continuity = self.align_continuity()?;
        let options = Some(self.align_options()?);
        Ok(SurfacingOperation::AlignSurface {
            master_surface: cubic_plane(origin, 0.0)?,
            master_edge: SurfaceBoundaryEdge::UMax,
            slave_surface: cubic_plane(origin, 3.0 + gap)?,
            slave_edge: SurfaceBoundaryEdge::UMin,
            continuity,
            gap: Some(gap),
            options,
        })
    }

    fn build_rebuild_surface(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let height = self.positive("height")?;
        let u_degree = self.usize_param("u_degree", 1, 7)?;
        let v_degree = self.usize_param("v_degree", 1, 7)?;
        let u_spans = self.usize_param("u_spans", 1, 64)?;
        let v_spans = self.usize_param("v_spans", 1, 64)?;
        let (non_rational, max_deviation) = self.rebuild_options()?;
        let base_surface = primitive_plane(origin, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], width, height)
            .map_err(|e| e.to_string())?;
        Ok(SurfacingOperation::RebuildSurface {
            base_surface,
            u_degree,
            v_degree,
            u_spans,
            v_spans,
            non_rational,
            max_deviation,
        })
    }

    fn build_fair_surface(&self, origin: [f64; 3]) -> Result<SurfacingOperation, String> {
        let smoothing_factor = self.positive("smoothing_factor")?;
        if smoothing_factor > 1.0 {
            return Err(format!(
                "surfacing tool FairSurface: smoothing_factor must be in (0, 1] (got {smoothing_factor})"
            ));
        }
        let iterations = self.usize_param("iterations", 1, 100)?;
        let lock_boundary = self.param("lock_boundary")? != 0.0;
        let (smooth_u, smooth_v, edge_influence) = self.fair_options();
        let mut noisy = cubic_plane(origin, 0.0)?;
        noisy.cv_grid[1][1][2] += 0.6;
        Ok(SurfacingOperation::FairSurface {
            base_surface: noisy,
            smoothing_factor,
            iterations,
            lock_boundary,
            smooth_u,
            smooth_v,
            edge_influence,
        })
    }

    fn build_subd_surface(&self) -> Result<SurfacingOperation, String> {
        let width = self.positive("width")?;
        let depth = self.positive("depth")?;
        let height = self.positive("height")?;
        let subdiv_levels = self.usize_param("subdiv_levels", 2, 4)?;
        let crease = self.param("crease_sharpness")?;
        if !(0.0..=1.0).contains(&crease) {
            return Err(format!(
                "surfacing tool SubdSurface: crease_sharpness must be in [0, 1] (got {crease})"
            ));
        }
        let cage = SubdCage::box_cage(width, depth, height).map_err(|e| e.to_string())?;
        let edge_creases = if crease > 0.0 {
            vec![SubdEdgeCrease {
                v0: 0,
                v1: 1,
                sharpness: crease,
            }]
        } else {
            Vec::new()
        };
        Ok(SurfacingOperation::SubdSurface {
            vertices: cage.vertices,
            faces: cage.faces,
            subdiv_levels,
            edge_creases,
            vertex_creases: BTreeMap::new(),
        })
    }
}

fn cubic_plane(origin: [f64; 3], x_offset: f64) -> Result<NurbsSurfacePatch, String> {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            *pt = [
                origin[0] + x_offset + 3.0 * (iu as f64 / 3.0),
                origin[1] + 4.0 * (iv as f64 / 3.0),
                origin[2],
            ];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).map_err(|e| e.to_string())
}

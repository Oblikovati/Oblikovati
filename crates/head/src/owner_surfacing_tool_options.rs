// SPDX-License-Identifier: GPL-2.0-only
//! Typed option-extraction helpers for `SurfacingToolSession` (split from `owner_surfacing_tools.rs`).

use super::SurfacingToolSession;
use oblikovati_gui::GuiSurfacingToolKind;
use oblikovati_model::{
    feature::surfacing_feature::CvSculptOffset,
    surfacing::{
        ContinuityOrder, SurfaceStructureMode,
        align_rebuild::{AlignModifyMode, AlignSurfaceOptions},
        fillets_blends::SurfaceFilletMode,
        primary_surfaces::{SkinCrownMode, SkinOptions},
        symmetry::SurfaceBoundaryEdge,
        trim_extend::{ExtendMode, TrimKeepRegion},
    },
};

impl SurfacingToolSession {
    pub(super) fn skin_options(&self) -> Option<SkinOptions> {
        let crown_val = self.param("crown").unwrap_or(0.0);
        let crown_mode = self
            .params
            .get("crown_mode")
            .copied()
            .unwrap_or(0.0)
            .round() as usize;
        let crown = if crown_val.abs() > 1e-9 {
            match crown_mode {
                1 => SkinCrownMode::Absolute(crown_val),
                _ => SkinCrownMode::Proportional(crown_val),
            }
        } else {
            SkinCrownMode::Off
        };
        let flow = |key: &str| match self.params.get(key).copied().unwrap_or(0.0).round() as usize {
            1 => ContinuityOrder::G1Tangent,
            2 => ContinuityOrder::G2Curvature,
            _ => ContinuityOrder::FreeBoundary,
        };
        let start_continuity = flow("flow_control_start");
        let end_continuity = flow("flow_control_end");
        let structure = match self.params.get("topology").copied().unwrap_or(0.0).round() as usize {
            1 => SurfaceStructureMode::MultipleSurfaces,
            _ => SurfaceStructureMode::SingleSurface,
        };
        let explicit_control = self.params.get("explicit_control").copied().unwrap_or(0.0) != 0.0;
        let rebuild = self.params.get("rebuild").copied().unwrap_or(0.0) != 0.0;
        let rebuild_spans = self
            .params
            .get("rebuild_spans")
            .copied()
            .unwrap_or(4.0)
            .round()
            .clamp(1.0, 32.0) as usize;
        let crown_flip = self.params.get("crown_flip").copied().unwrap_or(0.0) != 0.0;
        let crown_shape = self
            .params
            .get("crown_shape")
            .copied()
            .unwrap_or(0.0)
            .clamp(-1.0, 1.0);
        let crown_position = self
            .params
            .get("crown_position")
            .copied()
            .unwrap_or(0.5)
            .clamp(0.05, 0.95);
        let min_span = self
            .params
            .get("min_span")
            .copied()
            .unwrap_or(0.01)
            .max(1e-4);
        let has_custom = !matches!(crown, SkinCrownMode::Off)
            || crown_flip
            || crown_shape.abs() > 1e-6
            || (crown_position - 0.5).abs() > 1e-6
            || explicit_control
            || rebuild
            || start_continuity != ContinuityOrder::FreeBoundary
            || end_continuity != ContinuityOrder::FreeBoundary
            || (min_span - 0.01).abs() > 1e-6;
        has_custom.then(|| SkinOptions {
            crown,
            crown_flip,
            crown_shape,
            crown_position,
            explicit_control,
            rebuild_spans: rebuild.then_some(rebuild_spans),
            min_span_length: min_span,
            structure,
            start_continuity,
            end_continuity,
            ..Default::default()
        })
    }

    pub(super) fn extend_options(&self) -> Result<(ExtendMode, SurfaceBoundaryEdge, bool), String> {
        let mode = match self.usize_param("mode", 0, 3)? {
            0 => ExtendMode::Linear,
            1 => ExtendMode::Extrapolate,
            2 => ExtendMode::Circular,
            _ => ExtendMode::AlongEdge,
        };
        let edge = match self.usize_param("edge", 0, 3).unwrap_or(1) {
            0 => SurfaceBoundaryEdge::UMin,
            1 => SurfaceBoundaryEdge::UMax,
            2 => SurfaceBoundaryEdge::VMin,
            _ => SurfaceBoundaryEdge::VMax,
        };
        let merge = self.params.get("merge").copied().unwrap_or(0.0) != 0.0;
        Ok((mode, edge, merge))
    }

    pub(super) fn trim_keep_region(&self) -> Result<TrimKeepRegion, String> {
        Ok(match self.usize_param("trim_type", 0, 2).unwrap_or(0) {
            1 => TrimKeepRegion::KeepOutside,
            2 => TrimKeepRegion::Divide,
            _ => TrimKeepRegion::KeepInside,
        })
    }

    pub(super) fn align_continuity(&self) -> Result<ContinuityOrder, String> {
        Ok(match self.usize_param("continuity", 0, 3)? {
            0 => ContinuityOrder::G0Position,
            1 => ContinuityOrder::G1Tangent,
            2 => ContinuityOrder::G2Curvature,
            _ => ContinuityOrder::G3CurvatureRate,
        })
    }

    pub(super) fn align_options(&self) -> Result<AlignSurfaceOptions, String> {
        let modify = match self.usize_param("modify", 0, 1).unwrap_or(0) {
            1 => AlignModifyMode::Edge,
            _ => AlignModifyMode::Project,
        };
        let tangent_scale = self.positive("tangent_scale")?;
        let curvature_scale = self.positive("curvature_scale")?;
        Ok(AlignSurfaceOptions {
            modify,
            tangent_scale,
            curvature_scale,
        })
    }

    pub(super) fn rebuild_options(&self) -> Result<(bool, Option<f64>), String> {
        let non_rational = self.params.get("non_rational").copied().unwrap_or(0.0) != 0.0;
        let max_dev_raw = self.params.get("max_deviation").copied().unwrap_or(0.0);
        if !max_dev_raw.is_finite() || max_dev_raw < 0.0 {
            return Err(format!(
                "surfacing tool {:?}: max_deviation must be finite and >= 0 (got {max_dev_raw})",
                self.tool
            ));
        }
        let max_deviation = (max_dev_raw > 0.0).then_some(max_dev_raw);
        Ok((non_rational, max_deviation))
    }

    pub(super) fn continuity_param(&self, key: &str) -> ContinuityOrder {
        match self.params.get(key).copied().unwrap_or(1.0).round() as usize {
            0 => ContinuityOrder::G0Position,
            1 => ContinuityOrder::G1Tangent,
            2 => ContinuityOrder::G2Curvature,
            _ => ContinuityOrder::G3CurvatureRate,
        }
    }

    pub(super) fn deform_options(&self) -> (u8, f64, f64, Option<[usize; 3]>) {
        let axis =
            (self.params.get("axis").copied().unwrap_or(0.0).round() as i32).clamp(0, 2) as u8;
        let range_min = self
            .params
            .get("range_min")
            .copied()
            .unwrap_or(0.0)
            .clamp(0.0, 0.99);
        let range_max = self
            .params
            .get("range_max")
            .copied()
            .unwrap_or(1.0)
            .clamp(range_min + 0.01, 1.0);
        let lattice_counts = (self.tool == GuiSurfacingToolKind::LatticeFfd).then(|| {
            let lu = self
                .params
                .get("lattice_u")
                .copied()
                .unwrap_or(3.0)
                .round()
                .clamp(2.0, 8.0) as usize;
            let lv = self
                .params
                .get("lattice_v")
                .copied()
                .unwrap_or(3.0)
                .round()
                .clamp(2.0, 8.0) as usize;
            let lw = self
                .params
                .get("lattice_w")
                .copied()
                .unwrap_or(2.0)
                .round()
                .clamp(2.0, 8.0) as usize;
            [lu, lv, lw]
        });
        (axis, range_min, range_max, lattice_counts)
    }

    pub(super) fn fillet_options(
        &self,
    ) -> Result<(SurfaceFilletMode, ContinuityOrder, bool, bool), String> {
        let mode = match self.usize_param("section_mode", 0, 5).unwrap_or(1) {
            0 => SurfaceFilletMode::G0Chamfer,
            1 => SurfaceFilletMode::Circular,
            2 => SurfaceFilletMode::G1Tangent,
            3 => SurfaceFilletMode::Chordal,
            4 => SurfaceFilletMode::G2Curvature,
            _ => SurfaceFilletMode::G3Curvature,
        };
        let continuity = match self.usize_param("continuity", 0, 3).unwrap_or(1) {
            0 => ContinuityOrder::G0Position,
            1 => ContinuityOrder::G1Tangent,
            2 => ContinuityOrder::G2Curvature,
            _ => ContinuityOrder::G3CurvatureRate,
        };
        let flip_a = self.params.get("flip_normal_a").copied().unwrap_or(0.0) != 0.0;
        let flip_b = self.params.get("flip_normal_b").copied().unwrap_or(1.0) != 0.0;
        Ok((mode, continuity, flip_a, flip_b))
    }

    pub(super) fn fair_options(&self) -> (bool, bool, f64) {
        let smooth_u = self.params.get("smooth_u").copied().unwrap_or(1.0) != 0.0;
        let smooth_v = self.params.get("smooth_v").copied().unwrap_or(1.0) != 0.0;
        let edge_influence = self
            .params
            .get("edge_influence")
            .copied()
            .unwrap_or(1.0)
            .clamp(0.0, 1.0);
        (smooth_u, smooth_v, edge_influence)
    }

    pub(super) fn revolve_axis_dir(&self) -> [f64; 3] {
        match self.params.get("axis").copied().unwrap_or(0.0).round() as usize {
            1 => [1.0, 0.0, 0.0],
            2 => [0.0, 1.0, 0.0],
            _ => [0.0, 0.0, 1.0],
        }
    }

    pub(in super::super) fn edit_cvs_offset(&self) -> Result<CvSculptOffset, String> {
        let u_index = self.usize_param("u_index", 0, 64)?;
        let v_index = self.usize_param("v_index", 0, 64)?;
        let du = self.param("delta_u")?;
        let dv = self.param("delta_v")?;
        let dn = self.param("delta_n")?;
        Ok(CvSculptOffset {
            u_index,
            v_index,
            delta_uvn: [du, dv, dn],
        })
    }
}

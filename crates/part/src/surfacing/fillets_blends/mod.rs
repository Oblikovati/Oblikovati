// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Fillets, Freeform Surface Blends, Corner Blends, and Automotive/Tube Flanges
//! (Milestone M49 P1, #4252, #4261).

pub mod corner_blend;
#[cfg(test)]
mod corner_blend_tests;
pub mod corner_options;
pub mod edge_eval;
mod fillet_solver;
pub mod fillet_trim;
pub mod flange;
pub mod freeform_blend;
pub mod surface_fillet;
#[cfg(test)]
mod surface_fillet_tests;

pub use corner_blend::{
    CornerBlend3Spec, CornerBlend4Spec, CornerBlendReport, CornerBoundary, build_corner_blend_3,
    build_corner_blend_4, verify_corner_blend_3, verify_corner_blend_4,
};
pub use corner_options::{
    CornerBlendStyle, CornerFadeOut, CornerOptionBoundary, CornerOptionSpec,
    build_corner_blend_styled, verify_corner_blend_styled,
};
pub use edge_eval::{
    EdgePointFrame, SurfaceEdgeSide, SurfaceJunctionContinuity, eval_edge_frame,
    extract_edge_curve, extract_isoparam_across, measure_surface_junction_continuity,
};
pub use fillet_trim::{
    ShellEdgeFilletResult, ShellEdgeFilletSpec, ShellSharedEdge, SurfaceFilletResult,
    build_shell_edge_fillet, find_shell_shared_edges,
};
pub use flange::{
    FlangeDirection, FlangeMetrics, FlangeSpec, TubeFlangeSpec, build_flange, build_tube_flange,
    verify_flange_metrics,
};
pub use freeform_blend::{FreeformBlendSpec, build_freeform_blend};
pub use surface_fillet::{
    FilletContactReport, FilletRadiusLaw, FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec,
    build_surface_fillet, build_surface_fillet_with_trim, verify_fillet_contact,
};

impl SurfaceFilletSpec {
    /// Resolve `(flip_normal_a, flip_normal_b)` automatically for any unspecified side(s).
    ///
    /// Explicit flags (`Some(v)`) are strictly honored and never overridden. For any side
    /// passed as `None`, tries the default `(false, false)` first, then the mirrored `(true, true)`,
    /// then the remaining mixed-sign combinations, stopping at the first orientation where the
    /// rolling-ball solver finds valid fillet stations.
    pub fn resolve_normal_orientation(
        &mut self,
        explicit_flip_a: Option<bool>,
        explicit_flip_b: Option<bool>,
    ) -> Result<(), String> {
        let candidates: Vec<(bool, bool)> = match (explicit_flip_a, explicit_flip_b) {
            (Some(a), Some(b)) => {
                self.flip_normal_a = a;
                self.flip_normal_b = b;
                return Ok(());
            }
            (Some(a), None) => vec![(a, false), (a, true)],
            (None, Some(b)) => vec![(false, b), (true, b)],
            (None, None) => vec![(false, false), (true, true), (true, false), (false, true)],
        };
        if let Some(law) = &self.radius_law {
            law.validate()?;
        } else if !self.radius.is_finite() || self.radius <= crate::tolerances::SINGULARITY_TOL {
            return Err(format!(
                "surface fillet radius ({}) must be finite and > 0",
                self.radius
            ));
        }
        if !self.form_factor.is_finite() || self.form_factor <= crate::tolerances::SINGULARITY_TOL {
            return Err(format!(
                "surface fillet form_factor ({}) must be finite and > 0",
                self.form_factor
            ));
        }
        let n_stations = self.u_samples.max(2);
        let mid_r = self.effective_radius_at(0.5);
        let initial_r = if self.mode == SurfaceFilletMode::Chordal {
            mid_r / std::f64::consts::SQRT_2
        } else {
            mid_r
        };
        let mut first_err: Option<String> = None;
        for &(flip_a, flip_b) in &candidates {
            self.flip_normal_a = flip_a;
            self.flip_normal_b = flip_b;
            let sign_a = if flip_a { -1.0 } else { 1.0 };
            let sign_b = if flip_b { -1.0 } else { 1.0 };
            match fillet_solver::trace_fillet_stations_symmetric(
                self, sign_a, sign_b, initial_r, n_stations,
            ) {
                Ok(_) => return Ok(()),
                Err(err) => {
                    if first_err.is_none() {
                        first_err = Some(err);
                    }
                }
            }
        }
        if let Some((fa, fb)) =
            self.probe_working_flip_combination(&candidates, initial_r, n_stations)
        {
            return Err(format!(
                "No fillet: sets do not meet within radius (flipNormalA={fa}, flipNormalB={fb} succeeds)"
            ));
        }
        Err(first_err.unwrap_or_else(|| {
            "No fillet: sets do not meet within radius (try flipping surface normals)".into()
        }))
    }

    /// Probe `(flip_normal_a, flip_normal_b)` combinations not in `already_tried` and return the
    /// first combination where the rolling-ball solver succeeds.
    pub(crate) fn probe_working_flip_combination(
        &self,
        already_tried: &[(bool, bool)],
        initial_r: f64,
        n_stations: usize,
    ) -> Option<(bool, bool)> {
        const ALL: [(bool, bool); 4] = [(false, false), (true, true), (true, false), (false, true)];
        let mut probe = self.clone();
        for (flip_a, flip_b) in ALL {
            if already_tried.contains(&(flip_a, flip_b)) {
                continue;
            }
            probe.flip_normal_a = flip_a;
            probe.flip_normal_b = flip_b;
            let sign_a = if flip_a { -1.0 } else { 1.0 };
            let sign_b = if flip_b { -1.0 } else { 1.0 };
            if fillet_solver::trace_fillet_stations_symmetric(
                &probe, sign_a, sign_b, initial_r, n_stations,
            )
            .is_ok()
            {
                return Some((flip_a, flip_b));
            }
        }
        None
    }
}

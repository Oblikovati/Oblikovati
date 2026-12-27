// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Fillets, Freeform Surface Blends, and Flanges
//! (Milestone M49 P1, #4252, #4261).

pub mod edge_eval;
mod fillet_ball;
mod fillet_solver;
pub mod fillet_trim;
pub mod flange;
pub mod freeform_blend;
pub mod surface_fillet;
#[cfg(test)]
mod surface_fillet_tests;

pub use edge_eval::{SurfaceEdgeSide, extract_edge_curve};
pub use flange::{FlangeDirection, FlangeSpec, build_flange};
pub use freeform_blend::{FreeformBlendSpec, build_freeform_blend};
pub use surface_fillet::{
    FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec, build_surface_fillet,
    build_surface_fillet_with_trim,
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
        if let (Some(a), Some(b)) = (explicit_flip_a, explicit_flip_b) {
            (self.flip_normal_a, self.flip_normal_b) = (a, b);
            return Ok(());
        }
        let candidates = flip_candidates(explicit_flip_a, explicit_flip_b);
        self.validate_fillet_scalars()?;
        let (n_stations, initial_r) = self.initial_station_probe();
        let first_err = self.try_flip_candidates(&candidates, initial_r, n_stations);
        if first_err.is_none() {
            return Ok(());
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

    fn validate_fillet_scalars(&self) -> Result<(), String> {
        let tol = crate::tolerances::SINGULARITY_TOL;
        if let Some(law) = &self.radius_law {
            law.validate()?;
        } else if !self.radius.is_finite() || self.radius <= tol {
            return Err(format!(
                "surface fillet radius ({}) must be finite and > 0",
                self.radius
            ));
        }
        if !self.form_factor.is_finite() || self.form_factor <= tol {
            return Err(format!(
                "surface fillet form_factor ({}) must be finite and > 0",
                self.form_factor
            ));
        }
        Ok(())
    }

    fn initial_station_probe(&self) -> (usize, f64) {
        let mid_r = self.effective_radius_at(0.5);
        let r = if self.mode == SurfaceFilletMode::Chordal {
            mid_r / std::f64::consts::SQRT_2
        } else {
            mid_r
        };
        (self.u_samples.max(2), r)
    }

    fn try_flip_candidates(&mut self, cands: &[(bool, bool)], r: f64, n: usize) -> Option<String> {
        let mut first_err = None;
        for &(fa, fb) in cands {
            (self.flip_normal_a, self.flip_normal_b) = (fa, fb);
            let (sa, sb) = (if fa { -1.0 } else { 1.0 }, if fb { -1.0 } else { 1.0 });
            match fillet_solver::trace_fillet_stations_symmetric(self, sa, sb, r, n) {
                Ok(_) => return None,
                Err(err) => {
                    first_err.get_or_insert(err);
                }
            }
        }
        first_err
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
        ALL.into_iter().find(|&(fa, fb)| {
            if already_tried.contains(&(fa, fb)) {
                return false;
            }
            (probe.flip_normal_a, probe.flip_normal_b) = (fa, fb);
            let (sa, sb) = (if fa { -1.0 } else { 1.0 }, if fb { -1.0 } else { 1.0 });
            fillet_solver::trace_fillet_stations_symmetric(&probe, sa, sb, initial_r, n_stations)
                .is_ok()
        })
    }
}

fn flip_candidates(a: Option<bool>, b: Option<bool>) -> Vec<(bool, bool)> {
    match (a, b) {
        (Some(a), None) => vec![(a, false), (a, true)],
        (None, Some(b)) => vec![(false, b), (true, b)],
        _ => vec![(false, false), (true, true), (true, false), (false, true)],
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Fillets, Freeform Surface Blends, and Flanges
//! (Milestone M49 P1, #4252, #4261).

mod contact_build;
mod contact_line;
pub mod edge_eval;
pub mod edge_roll;
mod fillet_ball;
mod fillet_contact;
mod fillet_crown;
#[cfg(test)]
mod fillet_g3_tests;
mod fillet_size;
#[cfg(test)]
mod fillet_size_tests;
mod fillet_solver;
mod fillet_spans;
mod fillet_spine;
pub mod fillet_trim;
pub mod flange;
pub mod freeform_blend;
mod measured_radius;
mod measured_sides;
mod radius_law;
mod station_places;
pub mod surface_fillet;
#[cfg(test)]
mod surface_fillet_tests;

pub use contact_build::{ContactResult, contact_result};
pub use edge_eval::{SurfaceEdgeSide, extract_edge_curve, extract_isoparam_across};
pub use edge_roll::RolledEdgeSpec;
pub use fillet_crown::{CrownMode, FilletCrown};
pub use fillet_spans::FilletSpans;
pub use flange::{FlangeDirection, FlangeSpec, build_flange};
pub use freeform_blend::{FreeformBlendSpec, build_freeform_blend};
pub use measured_radius::measured_radius_stations;
pub use measured_sides::{FilletSide, measured_sides};
pub use surface_fillet::{
    FilletContact, FilletCurvatureSide, FilletRadiusLaw, FilletSize, FilletTrimType,
    SurfaceFilletMode, SurfaceFilletSpec, build_surface_fillet, build_surface_fillet_with_trim,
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
        let cands = flip_candidates(explicit_flip_a, explicit_flip_b);
        self.validate_fillet_scalars()?;
        let (n, r) = self.initial_station_probe();
        let Some(err) = self.try_flip_candidates(&cands, r, n) else {
            return Ok(());
        };
        Err(self.flip_failure_message(&cands, r, n, err))
    }

    fn flip_failure_message(
        &self,
        cands: &[(bool, bool)],
        r: f64,
        n: usize,
        fallback: String,
    ) -> String {
        match self.probe_working_flip_combination(cands, r, n) {
            Some((a, b)) => format!(
                "No fillet: sets do not meet within radius (flipNormalA={a}, flipNormalB={b} succeeds)"
            ),
            None => fallback,
        }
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
        (self.u_samples.max(2), self.initial_radius())
    }

    fn try_flip_candidates(&mut self, cands: &[(bool, bool)], r: f64, n: usize) -> Option<String> {
        let mut first_err = None;
        for &(fa, fb) in cands {
            (self.flip_normal_a, self.flip_normal_b) = (fa, fb);
            let (sa, sb) = (if fa { -1.0 } else { 1.0 }, if fb { -1.0 } else { 1.0 });
            match fillet_spine::FilletSpine::trace(self, (sa, sb), r, n) {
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
            fillet_spine::FilletSpine::trace(&probe, (sa, sb), initial_r, n_stations).is_ok()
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

// SPDX-License-Identifier: GPL-2.0-only
//! The radius of a surface fillet as a function of the position along the fillet (#4252, #4405).

use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;

/// Radius (or chordal-width) distribution law evaluated smoothly along the fillet spine `v in [0, 1]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FilletRadiusLaw {
    /// Constant radius along the entire fillet spine.
    Constant(f64),
    /// Linearly varying radius from `start` at `v = 0` to `end` at `v = 1`.
    Linear { start: f64, end: f64 },
    /// Smooth monotone cubic interpolation through sorted `(param, radius)` stations on `[0, 1]`.
    MultiStation(Vec<(f64, f64)>),
}

impl FilletRadiusLaw {
    /// Validate that all radii are finite and strictly positive and station parameters are sorted.
    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::Constant(r) => check_positive_radius(*r, "constant radius"),
            Self::Linear { start, end } => {
                check_positive_radius(*start, "linear start radius")?;
                check_positive_radius(*end, "linear end radius")
            }
            Self::MultiStation(stations) => validate_multi_station(stations),
        }
    }

    /// The positions that have a radius of their own; a law without them has the two ends.
    pub fn positions(&self) -> Vec<f64> {
        match self {
            Self::MultiStation(stations) => stations.iter().map(|station| station.0).collect(),
            Self::Constant(_) | Self::Linear { .. } => vec![0.0, 1.0],
        }
    }

    /// The radius of the station with this number, for an edit of that station.
    pub(crate) fn station_radius_mut(&mut self, index: usize) -> Option<&mut f64> {
        match self {
            Self::MultiStation(stations) => stations.get_mut(index).map(|station| &mut station.1),
            Self::Constant(_) | Self::Linear { .. } => None,
        }
    }

    /// Evaluate the smooth radius law at normalized spine parameter `v in [0, 1]`.
    pub fn eval(&self, v: f64) -> f64 {
        let vc = v.clamp(0.0, 1.0);
        match self {
            Self::Constant(r) => *r,
            Self::Linear { start, end } => start + (end - start) * vc,
            Self::MultiStation(stations) => eval_pchip_stations(stations, vc),
        }
    }
}

pub(super) fn check_positive_radius(r: f64, label: &str) -> Result<(), String> {
    if !r.is_finite() || r <= GEOM_EPS {
        return Err(format!(
            "surface fillet {label} ({r}) must be finite and > 0"
        ));
    }
    Ok(())
}

fn validate_multi_station(stations: &[(f64, f64)]) -> Result<(), String> {
    if stations.len() < 2 {
        return Err("multi-station radius law requires at least 2 stations".into());
    }
    for (i, &(t, r)) in stations.iter().enumerate() {
        if !t.is_finite() || !(0.0..=1.0).contains(&t) {
            return Err(format!("radius station[{i}] param ({t}) must be in [0, 1]"));
        }
        check_positive_radius(r, &format!("radius station[{i}]"))?;
        if i > 0 && t <= stations[i - 1].0 + GEOM_EPS {
            return Err(format!(
                "radius stations must be strictly increasing at index {i}"
            ));
        }
    }
    Ok(())
}

/// The value at `t` of the smooth function through the stations. It rises only between stations
/// that rise.
pub(super) fn eval_pchip_stations(stations: &[(f64, f64)], t: f64) -> f64 {
    let n = stations.len();
    if t <= stations[0].0 {
        return stations[0].1;
    }
    if t >= stations[n - 1].0 {
        return stations[n - 1].1;
    }
    if n == 2 {
        let (a, b) = (stations[0], stations[1]);
        return a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0);
    }
    let (h, m) = pchip_slopes(stations);
    let s = (0..n - 1)
        .find(|&i| t <= stations[i + 1].0)
        .unwrap_or(n - 2);
    eval_hermite_segment(stations[s], stations[s + 1], (m[s], m[s + 1]), h[s], t)
}

fn pchip_slopes(stations: &[(f64, f64)]) -> (Vec<f64>, Vec<f64>) {
    let n = stations.len();
    let h: Vec<f64> = (0..n - 1)
        .map(|i| stations[i + 1].0 - stations[i].0)
        .collect();
    let d: Vec<f64> = (0..n - 1)
        .map(|i| (stations[i + 1].1 - stations[i].1) / h[i])
        .collect();
    let mut m = vec![0.0; n];
    for k in 1..n - 1 {
        if d[k - 1] * d[k] > 0.0 {
            let (w1, w2) = (2.0 * h[k] + h[k - 1], h[k] + 2.0 * h[k - 1]);
            m[k] = (w1 + w2) / (w1 / d[k - 1] + w2 / d[k]);
        }
    }
    m[0] = pchip_endpoint_slope(h[0], h[1], d[0], d[1]);
    m[n - 1] = pchip_endpoint_slope(h[n - 2], h[n - 3], d[n - 2], d[n - 3]);
    (h, m)
}

fn eval_hermite_segment(
    (t0, y0): (f64, f64),
    (_, y1): (f64, f64),
    (m0, m1): (f64, f64),
    hk: f64,
    t: f64,
) -> f64 {
    let s = (t - t0) / hk;
    let (s2, s3) = (s * s, s * s * s);
    (2.0 * s3 - 3.0 * s2 + 1.0) * y0
        + (s3 - 2.0 * s2 + s) * hk * m0
        + (-2.0 * s3 + 3.0 * s2) * y1
        + (s3 - s2) * hk * m1
}

fn pchip_endpoint_slope(h0: f64, h1: f64, d0: f64, d1: f64) -> f64 {
    let mut slope = ((2.0 * h0 + h1) * d0 - h0 * d1) / (h0 + h1);
    if slope.signum() != d0.signum() {
        slope = 0.0;
    } else if d0.signum() != d1.signum() && slope.abs() > 3.0 * d0.abs() {
        slope = 3.0 * d0;
    }
    slope
}

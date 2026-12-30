// SPDX-License-Identifier: GPL-2.0-only
//! The scenarios give sizes in millimetres; the API contract gives plain sketch points in
//! centimetres (#4426).

/// One sketch point of a request, from a position in millimetres.
///
/// # Example
/// ```
/// assert_eq!(oblikovati_bdd_core::mm_point([20.0, 5.0]), Some(vec![2.0, 0.5]));
/// ```
pub fn mm_point(position: [f64; 2]) -> Option<Vec<f64>> {
    Some(position.map(|value| value / 10.0).to_vec())
}

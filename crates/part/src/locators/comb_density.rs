// SPDX-License-Identifier: GPL-2.0-only
//! How near the needles of a deviation are to each other, and how many digits its texts have (#4405).

use super::{
    LocatorOptions,
    table_fields::{DENSITY, PRECISION},
};
use crate::kernel::body_queries::deviation_range::Deviation;
use oblikovati_foundation::UnitsOfMeasure;
use std::borrow::Cow;

/// The `comb` with the density that the user chose. `more` measures at a larger number of places.
pub(super) fn with_density(
    options: &LocatorOptions,
    comb: Vec<Deviation>,
    more: impl FnOnce(usize) -> Result<Vec<Deviation>, String>,
) -> Result<Vec<Deviation>, String> {
    let part = DENSITY.of(options) / DENSITY.usual;
    let wanted = (comb.len() as f64 * part).ceil() as usize;
    match wanted.cmp(&comb.len()) {
        std::cmp::Ordering::Equal => Ok(comb),
        std::cmp::Ordering::Greater => more(wanted),
        std::cmp::Ordering::Less => Ok(thinned(&comb, wanted)),
    }
}

/// `count` needles at equal steps, with the first one and the last one.
fn thinned(comb: &[Deviation], count: usize) -> Vec<Deviation> {
    let last = comb.len().saturating_sub(1);
    let steps = count.saturating_sub(1).max(1);
    let needle = |index: usize| comb.get(index * last / steps).copied();
    (0..count).filter_map(needle).collect()
}

impl LocatorOptions {
    /// The units with the digits that the user chose, or the ones of the document.
    pub(super) fn units<'a>(&self, units: &'a UnitsOfMeasure) -> Cow<'a, UnitsOfMeasure> {
        let Some(digits) = self.numbers.get(PRECISION.id) else {
            return Cow::Borrowed(units);
        };
        let mut shown = units.clone();
        let mut display = units.display_options();
        (display.length_precision, display.angle_precision) = (*digits as i64, *digits as i64);
        match shown.set_display_options(display) {
            Ok(()) => Cow::Owned(shown),
            Err(_) => Cow::Borrowed(units),
        }
    }
}

#[cfg(test)]
#[path = "comb_density_tests.rs"]
mod tests;

// SPDX-License-Identifier: GPL-2.0-only
//! How a view draws the curvature combs of sketch curves (#4430).

/// The number of teeth of a comb at both ends of the density slider.
const TEETH: [f64; 2] = [24.0, 256.0];
/// The longest tooth at both ends of the height slider, as a part of the span of the curve.
const REACH: [f64; 2] = [0.1, 1.0];
/// A slider goes from 0 to this number.
const FULL: u8 = 100;

/// The density and the height of the combs, each one from 0 (minimum) to 100 (maximum).
///
/// # Example
/// ```
/// use oblikovati_command_core::CurvatureCombLook;
/// let dense = CurvatureCombLook { density: 100, ..Default::default() };
/// assert!(dense.teeth() > CurvatureCombLook::default().teeth());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurvatureCombLook {
    pub density: u8,
    pub height: u8,
}

impl Default for CurvatureCombLook {
    /// A sparse comb that does not hide the curve.
    fn default() -> Self {
        Self {
            density: 15,
            height: 15,
        }
    }
}

impl CurvatureCombLook {
    /// The number of teeth on one curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::CurvatureCombLook;
    /// let least = CurvatureCombLook { density: 0, height: 0 };
    /// assert_eq!(least.teeth(), 24);
    /// ```
    pub fn teeth(self) -> u16 {
        between(TEETH, self.density).round() as u16
    }

    /// The longest tooth as a part of the span of the curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::CurvatureCombLook;
    /// let highest = CurvatureCombLook { density: 0, height: 100 };
    /// assert_eq!(highest.reach(), 1.0);
    /// ```
    pub fn reach(self) -> f64 {
        between(REACH, self.height)
    }
}

/// A number above the end of the slider is the same as the end.
fn between([least, most]: [f64; 2], slider: u8) -> f64 {
    let part = f64::from(slider.min(FULL)) / f64::from(FULL);
    least * (1.0 - part) + most * part
}

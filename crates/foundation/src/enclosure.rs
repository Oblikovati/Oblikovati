// SPDX-License-Identifier: GPL-2.0-only
//! Project-owned boundary around directed binary64 subtraction.
use maryada::{Interval, IntervalOps};

#[derive(Clone, Copy)]
pub struct Enclosure(Interval);
impl Enclosure {
    /// Construct a closed finite interval from ordered `[lower, upper]` endpoints.
    pub fn new(bounds: [f64; 2]) -> Result<Self, String> {
        if !bounds[0].is_finite() || !bounds[1].is_finite() || bounds[0] > bounds[1] {
            return Err(format!(
                "interval {bounds:?}: expected ordered finite endpoints"
            ));
        }
        Ok(Self(Interval::new(bounds[0], bounds[1])))
    }
    /// Parse a finite decimal literal into an enclosing interval.
    pub fn decimal(text: &str) -> Result<Self, String> {
        let input = format!("[{text}]");
        let value = input
            .parse::<Interval>()
            .map_err(|_| format!("decimal {text:?}: expected a finite decimal literal"))?;
        Self::finite(Self(value), "decimal")
    }
    /// Widen this interval so that it also contains `value`.
    pub fn include(self, value: f64) -> Result<Self, String> {
        let [lower, upper] = self.bounds();
        Self::new([lower.min(value), upper.max(value)])
    }
    /// Subtract `rhs` from `self` using outward-rounded interval arithmetic.
    pub fn difference(self, rhs: Self) -> Result<Self, String> {
        let result = Self(self.0 - rhs.0);
        let bounds = result.bounds();
        if !bounds.iter().all(|value| value.is_finite()) {
            return Err(format!(
                "difference {bounds:?}: expected finite enclosing endpoints"
            ));
        }
        Ok(result)
    }
    /// Multiply `self` by `rhs` using outward-rounded interval arithmetic.
    pub fn product(self, rhs: Self) -> Result<Self, String> {
        Self::finite(Self(self.0 * rhs.0), "product")
    }
    /// Add `rhs` to `self` using outward-rounded interval arithmetic.
    pub fn sum(self, rhs: Self) -> Result<Self, String> {
        Self::finite(Self(self.0 + rhs.0), "sum")
    }
    /// Divide `self` by `rhs`, failing if `rhs` contains zero.
    pub fn quotient(self, rhs: Self) -> Result<Self, String> {
        let [lower, upper] = rhs.bounds();
        if lower <= 0.0 && upper >= 0.0 {
            return Err(format!(
                "divisor [{lower:?}, {upper:?}]: expected an interval excluding zero"
            ));
        }
        Self::finite(Self(self.0 / rhs.0), "quotient")
    }
    /// Scale `self` by `0.5` using outward-rounded interval arithmetic.
    pub fn half(self) -> Result<Self, String> {
        Self::finite(Self(self.0 * Interval::new(0.5, 0.5)), "half")
    }
    /// Negate both endpoints of `self`.
    pub fn negate(self) -> Self {
        Self(-self.0)
    }
    fn finite(value: Self, operation: &str) -> Result<Self, String> {
        let bounds = value.bounds();
        if !bounds.iter().all(|item| item.is_finite()) {
            return Err(format!(
                "{operation} {bounds:?}: expected finite enclosing endpoints"
            ));
        }
        Ok(value)
    }
    /// Return the `[lower, upper]` endpoints of this interval.
    pub fn bounds(self) -> [f64; 2] {
        let (lower, upper) = self.0.bounds();
        [lower, upper]
    }
}

#[cfg(test)]
#[path = "enclosure_tests.rs"]
mod tests;

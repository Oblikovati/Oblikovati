// SPDX-License-Identifier: GPL-2.0-only
//! Pure dimensional quantity arithmetic and named-unit conversion registry.

use crate::diagnostics::DomainError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Physical dimension category for working-unit quantities.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Dimension {
    Unitless,
    Length,
    Area,
    Volume,
    Angle,
    Mass,
    Time,
    Text,
    Boolean,
}

impl Dimension {
    pub const fn canonical_name(self) -> &'static str {
        match self {
            Self::Unitless => "ul",
            Self::Length => "length",
            Self::Area => "area",
            Self::Volume => "volume",
            Self::Angle => "angle",
            Self::Mass => "mass",
            Self::Time => "time",
            Self::Text => "text",
            Self::Boolean => "boolean",
        }
    }

    pub fn combine(self, other: Self, sign: i8) -> Option<Self> {
        let l1 = length_exponent(self)?;
        let l2 = length_exponent(other)?;
        let total = l1 + l2 * sign;
        match total {
            0 if self == Self::Angle && other == Self::Unitless => Some(Self::Angle),
            0 if self == Self::Unitless && other == Self::Angle && sign == 1 => Some(Self::Angle),
            0 if self == Self::Angle && other == Self::Angle && sign == -1 => Some(Self::Unitless),
            0 => Some(Self::Unitless),
            1 if self != Self::Angle && other != Self::Angle => Some(Self::Length),
            2 if self != Self::Angle && other != Self::Angle => Some(Self::Area),
            3 if self != Self::Angle && other != Self::Angle => Some(Self::Volume),
            _ => None,
        }
    }
}

const fn length_exponent(dim: Dimension) -> Option<i8> {
    match dim {
        Dimension::Unitless | Dimension::Angle => Some(0),
        Dimension::Length => Some(1),
        Dimension::Area => Some(2),
        Dimension::Volume => Some(3),
        Dimension::Mass | Dimension::Time | Dimension::Text | Dimension::Boolean => None,
    }
}

/// Immutable numeric value in document working units (`cm`, `rad`, `kg`, `s`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Quantity {
    pub value: f64,
    pub dimension: Dimension,
}

impl Quantity {
    pub const fn new(value: f64, dimension: Dimension) -> Self {
        Self { value, dimension }
    }

    pub fn checked_add(self, other: Self) -> Result<Self, DomainError> {
        self.same_dimension(other, "+", self.value + other.value)
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, DomainError> {
        self.same_dimension(other, "-", self.value - other.value)
    }

    pub fn checked_mul(self, other: Self) -> Result<Self, DomainError> {
        let dim = self.dimension.combine(other.dimension, 1).ok_or_else(|| {
            DomainError::InvalidQuantity {
                operation: "*",
                detail: format!("{:?} * {:?}", self.dimension, other.dimension),
            }
        })?;
        Ok(Self::new(self.value * other.value, dim))
    }

    pub fn checked_div(self, other: Self) -> Result<Self, DomainError> {
        if other.value == 0.0 {
            return Err(DomainError::InvalidQuantity {
                operation: "/",
                detail: format!("division of {} by zero", self.value),
            });
        }
        let dim = self.dimension.combine(other.dimension, -1).ok_or_else(|| {
            DomainError::InvalidQuantity {
                operation: "/",
                detail: format!("{:?} / {:?}", self.dimension, other.dimension),
            }
        })?;
        Ok(Self::new(self.value / other.value, dim))
    }

    pub fn negated(self) -> Self {
        Self::new(-self.value, self.dimension)
    }

    fn same_dimension(
        self,
        other: Self,
        operation: &'static str,
        value: f64,
    ) -> Result<Self, DomainError> {
        if self.dimension != other.dimension {
            return Err(DomainError::InvalidQuantity {
                operation,
                detail: format!(
                    "incompatible dimensions {:?} and {:?}",
                    self.dimension, other.dimension
                ),
            });
        }
        Ok(Self::new(value, self.dimension))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct UnitSpec {
    canonical: &'static str,
    dimension: Dimension,
    to_working: f64,
}

const BUILTIN_UNITS: &[(&str, UnitSpec)] = &[
    (
        "ul",
        UnitSpec {
            canonical: "ul",
            dimension: Dimension::Unitless,
            to_working: 1.0,
        },
    ),
    (
        "mm",
        UnitSpec {
            canonical: "mm",
            dimension: Dimension::Length,
            to_working: 0.1,
        },
    ),
    (
        "cm",
        UnitSpec {
            canonical: "cm",
            dimension: Dimension::Length,
            to_working: 1.0,
        },
    ),
    (
        "m",
        UnitSpec {
            canonical: "m",
            dimension: Dimension::Length,
            to_working: 100.0,
        },
    ),
    (
        "in",
        UnitSpec {
            canonical: "in",
            dimension: Dimension::Length,
            to_working: 2.54,
        },
    ),
    (
        "ft",
        UnitSpec {
            canonical: "ft",
            dimension: Dimension::Length,
            to_working: 30.48,
        },
    ),
    (
        "mm^2",
        UnitSpec {
            canonical: "mm^2",
            dimension: Dimension::Area,
            to_working: 0.01,
        },
    ),
    (
        "cm^2",
        UnitSpec {
            canonical: "cm^2",
            dimension: Dimension::Area,
            to_working: 1.0,
        },
    ),
    (
        "m^2",
        UnitSpec {
            canonical: "m^2",
            dimension: Dimension::Area,
            to_working: 10_000.0,
        },
    ),
    (
        "in^2",
        UnitSpec {
            canonical: "in^2",
            dimension: Dimension::Area,
            to_working: 6.4516,
        },
    ),
    (
        "mm^3",
        UnitSpec {
            canonical: "mm^3",
            dimension: Dimension::Volume,
            to_working: 0.001,
        },
    ),
    (
        "cm^3",
        UnitSpec {
            canonical: "cm^3",
            dimension: Dimension::Volume,
            to_working: 1.0,
        },
    ),
    (
        "m^3",
        UnitSpec {
            canonical: "m^3",
            dimension: Dimension::Volume,
            to_working: 1_000_000.0,
        },
    ),
    (
        "deg",
        UnitSpec {
            canonical: "deg",
            dimension: Dimension::Angle,
            to_working: std::f64::consts::PI / 180.0,
        },
    ),
    (
        "rad",
        UnitSpec {
            canonical: "rad",
            dimension: Dimension::Angle,
            to_working: 1.0,
        },
    ),
    (
        "g",
        UnitSpec {
            canonical: "g",
            dimension: Dimension::Mass,
            to_working: 0.001,
        },
    ),
    (
        "kg",
        UnitSpec {
            canonical: "kg",
            dimension: Dimension::Mass,
            to_working: 1.0,
        },
    ),
    (
        "lb",
        UnitSpec {
            canonical: "lb",
            dimension: Dimension::Mass,
            to_working: 0.453_592_37,
        },
    ),
    (
        "ms",
        UnitSpec {
            canonical: "ms",
            dimension: Dimension::Time,
            to_working: 0.001,
        },
    ),
    (
        "s",
        UnitSpec {
            canonical: "s",
            dimension: Dimension::Time,
            to_working: 1.0,
        },
    ),
];

/// Document unit preferences and named-unit conversion registry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnitRegistry {
    preferred: BTreeMap<Dimension, String>,
    precision: u8,
}

impl Default for UnitRegistry {
    fn default() -> Self {
        let mut preferred = BTreeMap::new();
        preferred.insert(Dimension::Length, "mm".into());
        preferred.insert(Dimension::Area, "mm^2".into());
        preferred.insert(Dimension::Volume, "mm^3".into());
        preferred.insert(Dimension::Angle, "deg".into());
        preferred.insert(Dimension::Mass, "kg".into());
        preferred.insert(Dimension::Time, "s".into());
        Self {
            preferred,
            precision: 3,
        }
    }
}

impl UnitRegistry {
    /// Convert a numeric value from a named unit into working units (`cm`, `rad`, `kg`, `s`).
    pub fn to_working(&self, value: f64, unit_name: &str) -> Result<Quantity, DomainError> {
        let spec = lookup_unit(unit_name)?;
        Ok(Quantity::new(value * spec.to_working, spec.dimension))
    }

    /// Convert a working-unit quantity into a named target unit of matching dimension.
    pub fn from_working(&self, quantity: Quantity, unit_name: &str) -> Result<f64, DomainError> {
        let spec = lookup_unit(unit_name)?;
        if spec.dimension != quantity.dimension {
            return Err(DomainError::InvalidUnit {
                unit: unit_name.to_owned(),
                expected: quantity.dimension.canonical_name(),
            });
        }
        Ok(quantity.value / spec.to_working)
    }

    /// Convert directly between two compatible named units.
    pub fn convert(&self, value: f64, from_unit: &str, to_unit: &str) -> Result<f64, DomainError> {
        let working = self.to_working(value, from_unit)?;
        self.from_working(working, to_unit)
    }

    /// Set the display preference for a dimension without mutating stored quantities.
    pub fn set_preferred(
        &mut self,
        dimension: Dimension,
        unit_name: &str,
    ) -> Result<(), DomainError> {
        let spec = lookup_unit(unit_name)?;
        if spec.dimension != dimension {
            return Err(DomainError::InvalidUnit {
                unit: unit_name.to_owned(),
                expected: dimension.canonical_name(),
            });
        }
        self.preferred.insert(dimension, spec.canonical.to_owned());
        Ok(())
    }

    pub fn preferred_unit(&self, dimension: Dimension) -> &str {
        self.preferred
            .get(&dimension)
            .map(String::as_str)
            .unwrap_or("ul")
    }

    pub fn format(&self, quantity: Quantity) -> String {
        let unit = self.preferred_unit(quantity.dimension);
        let scaled = self.from_working(quantity, unit).unwrap_or(quantity.value);
        format!("{scaled:.*} {unit}", usize::from(self.precision))
    }

    pub fn set_precision(&mut self, precision: u8) {
        self.precision = precision.min(9);
    }
}

fn lookup_unit(name: &str) -> Result<UnitSpec, DomainError> {
    let key = name.trim();
    BUILTIN_UNITS
        .iter()
        .find(|(alias, _)| *alias == key)
        .map(|(_, spec)| *spec)
        .ok_or_else(|| DomainError::InvalidUnit {
            unit: name.to_owned(),
            expected: "a registered unit (mm, cm, m, in, ft, deg, rad, mm^2, mm^3, kg, g, s)",
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantity_arithmetic_enforces_dimensions_and_zero_division() {
        let a = Quantity::new(4.0, Dimension::Length);
        let b = Quantity::new(3.0, Dimension::Length);
        let angle = Quantity::new(1.0, Dimension::Angle);
        assert_eq!(a.checked_add(b).unwrap().value, 7.0);
        assert_eq!(a.checked_sub(b).unwrap().value, 1.0);
        assert_eq!(a.negated().value, -4.0);
        let area = a.checked_mul(b).unwrap();
        assert_eq!(area.dimension, Dimension::Area);
        assert_eq!(area.value, 12.0);
        let ratio = a.checked_div(b).unwrap();
        assert_eq!(ratio.dimension, Dimension::Unitless);
        assert!(a.checked_add(angle).is_err());
        assert!(a.checked_mul(angle).is_err());
        assert!(
            a.checked_div(Quantity::new(0.0, Dimension::Length))
                .is_err()
        );
    }

    #[test]
    fn unit_registry_converts_and_formats_preferred_units() {
        let mut units = UnitRegistry::default();
        let len = units.to_working(25.4, "mm").unwrap();
        assert!((len.value - 2.54).abs() < 1e-12);
        let inches = units.from_working(len, "in").unwrap();
        assert!((inches - 1.0).abs() < 1e-12);
        assert!((units.convert(180.0, "deg", "rad").unwrap() - std::f64::consts::PI).abs() < 1e-12);
        units.set_preferred(Dimension::Length, "in").unwrap();
        units.set_precision(2);
        assert_eq!(units.format(len), "1.00 in");
        assert!(units.set_preferred(Dimension::Length, "deg").is_err());
        assert!(units.to_working(1.0, "cubit").is_err());
        assert!(units.from_working(len, "kg").is_err());
    }
}

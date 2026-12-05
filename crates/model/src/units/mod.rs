// SPDX-License-Identifier: GPL-2.0-only
//! Strangler re-exports of unit conversion/formatting moved to `oblikovati-foundation`,
//! plus `CustomPropertyFormat::format_numeric` retained on `oblikovati-model`.

#[path = "display/property.rs"]
mod property_format;

pub use oblikovati_foundation::{
    AngleFormat, DisplayOptions, UnitError, UnitsOfMeasure, category_name, convert_value,
    numeric_prefix_len, parse_category, unit_category,
};

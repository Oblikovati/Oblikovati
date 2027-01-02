// SPDX-License-Identifier: GPL-2.0-only

use oblikovati_api::types::VariantValue;

/// Validate that a metadata variant is initialized and contains only finite numbers.
pub fn validate(value: &VariantValue) -> Result<(), &'static str> {
    if matches!(value, VariantValue::Uninitialized)
        || matches!(value, VariantValue::Double(number) if !number.is_finite())
    {
        return Err("a Boolean, integer, finite number, string, or byte array");
    }
    Ok(())
}

/// Normalize empty byte arrays to their canonical default representation.
pub fn normalize(value: VariantValue) -> VariantValue {
    // Go BytesValue copies onto a nil slice; empty input therefore has one canonical form.
    match value {
        VariantValue::Bytes(bytes) if bytes.is_empty() => VariantValue::Bytes(Default::default()),
        value => value,
    }
}

/// Compare two metadata variants using bitwise equality for floating-point values.
pub fn same(left: &VariantValue, right: &VariantValue) -> bool {
    match (left, right) {
        (VariantValue::Double(left), VariantValue::Double(right)) => {
            left.to_bits() == right.to_bits()
        }
        _ => left == right,
    }
}

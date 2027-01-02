// SPDX-License-Identifier: GPL-2.0-only
//! The part of the curves that has a roll. The names of the fields and of the arguments are the same.
use super::{
    super::{
        panel_parts::{number, quantity, toggle},
        source_args::SourceArgs,
    },
    is_on,
};
use crate::features::{panel_input::PanelInput, spec::prelude::*};
use serde_json::{Value, json};

/// The switch of the panel, and the start and the end of the range.
pub(super) struct RangeFields {
    pub(super) modify: &'static str,
    pub(super) ends: [&'static str; 2],
}

pub(super) const RANGE: RangeFields = RangeFields {
    modify: "modifyRange",
    ends: ["rangeStart", "rangeEnd"],
};

/// The fields of a range with their texts in the panel.
pub(super) const fn range_fields(
    range: &RangeFields,
    [modify, start, end]: [&'static str; 3],
) -> [FieldBlueprint; 3] {
    [
        toggle(range.modify, modify, false),
        quantity(range.ends[0], start, Dimension::Unitless, "0"),
        quantity(range.ends[1], end, Dimension::Unitless, "1"),
    ]
}

/// The range is a part of the panel only while the user changes it.
pub(super) fn is_shown(
    range: &RangeFields,
    field: &str,
    values: &InitialPanelValues,
) -> Option<bool> {
    range
        .ends
        .contains(&field)
        .then(|| is_on(values, range.modify))
}

pub(super) fn add_range(
    input: &mut PanelInput<'_>,
    range: &'static RangeFields,
    args: &mut Value,
) -> Result<(), DomainError> {
    input.not_applicable(&range.ends);
    if input.toggle(range.modify)? {
        for end in range.ends {
            args[end] = json!(input.number(end)?);
        }
    }
    Ok(())
}

pub(super) fn shown_range(range: &RangeFields, [start, end]: [f64; 2]) -> InitialPanelValues {
    let is_modified = start > 0.0 || end < 1.0;
    panel_map([
        (range.modify, PanelValue::Toggle(is_modified)),
        (range.ends[0], number(start)),
        (range.ends[1], number(end)),
    ])
}

/// The range that the arguments give, or the complete curve.
pub(super) fn range_of(
    source: SourceArgs<'_>,
    range: &RangeFields,
) -> Result<[f64; 2], DomainError> {
    let [start, end] = range.ends;
    Ok([source.number(start, 0.0)?, source.number(end, 1.0)?])
}

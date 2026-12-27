// SPDX-License-Identifier: GPL-2.0-only
//! The window for the notation of the values in a note or in a leader text, which the menu of the
//! text opens (#4434).

use super::{PanelInput, section_edit::menu_spec, view_values::choice};
use crate::{
    model::{COMMA, DISPLAY_STYLES, DrawingDocument, DrawingLeaderUnitAttributes},
    slices::{
        spec::{DrawingSliceSpec, FieldBlueprint, SectionBlueprint},
        tool::DrawingInteractiveTool,
        view_panel,
        wire::wire_err,
    },
};
use oblikovati_api::types::DRAFTING_ANSI;
use oblikovati_command_core::{InteractiveTool, PanelValue, PropertyPanelSpec, ToolLaunchMode};
use oblikovati_foundation::{DomainError, FeatureId};
use std::collections::BTreeMap;

pub(in crate::slices) const COMMAND: &str = "Drawing.EditUnitAttributes";
const STANDARDS: &[&str] = &["ANSI", "ISO"];
const LENGTHS: &[&str] = &["mm", "cm", "m", "in", "ft"];
const MARKERS: &[&str] = &["Period", COMMA];
const PRECISIONS: &[&str] = &["0", "1", "2", "3", "4", "5", "6"];
/// The fields that an own notation has, and the fields that also need the alternate units.
const OWN: [&str; 6] = [
    "linear",
    "decimal",
    "unit_string",
    "leading",
    "trailing",
    "alternate",
];
const ALTERNATE: [&str; 7] = [
    "alternate_linear",
    "alternate_precision",
    "alternate_decimal",
    "alternate_unit_string",
    "alternate_leading",
    "alternate_trailing",
    "display_style",
];

const NOTATION_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::toggle("standards", "Use Standards Notation", true),
    FieldBlueprint::choice("standard", "Standard", STANDARDS, STANDARDS[0]),
];
const PRIMARY_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::choice("linear", "Linear", LENGTHS, "mm"),
    FieldBlueprint::choice("decimal", "Decimal", MARKERS, MARKERS[0]),
    FieldBlueprint::toggle("unit_string", "Unit String", false),
    FieldBlueprint::toggle("leading", "Leading Zeros", true),
    FieldBlueprint::toggle("trailing", "Trailing Zeros", false),
];
const ALTERNATE_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::toggle("alternate", "Alternate Units", false),
    FieldBlueprint::choice("alternate_linear", "Alternate Linear", LENGTHS, "in"),
    FieldBlueprint::choice(
        "alternate_precision",
        "Alternate Precision",
        PRECISIONS,
        "2",
    ),
    FieldBlueprint::choice(
        "alternate_decimal",
        "Alternate Decimal",
        MARKERS,
        MARKERS[0],
    ),
    FieldBlueprint::toggle("alternate_unit_string", "Alternate Unit String", false),
    FieldBlueprint::toggle("alternate_leading", "Alternate Leading Zeros", true),
    FieldBlueprint::toggle("alternate_trailing", "Alternate Trailing Zeros", false),
    FieldBlueprint::choice(
        "display_style",
        "Display Style",
        DISPLAY_STYLES,
        DISPLAY_STYLES[0],
    ),
];
const SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint::new("notation", "Notation", NOTATION_FIELDS),
    SectionBlueprint::new("primary", "Primary Units", PRIMARY_FIELDS),
    SectionBlueprint::new("alternate_units", "Alternate", ALTERNATE_FIELDS),
];
const SPEC: DrawingSliceSpec = menu_spec(COMMAND, "Edit Unit Attributes", SECTIONS);

/// The notation that the values of a text of the active sheet have now.
pub(in crate::slices) fn unit_attributes_tool(
    doc: &DrawingDocument,
    name: &str,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let annotations = &doc.sheets()[doc.active_sheet()].annotations;
    let index = annotations.iter().position(|own| own.name() == name);
    let found = index.and_then(|index| Some((index, doc.unit_attributes_of(index)?)));
    let missing = || {
        wire_err(
            "unitAttributes",
            format!("a text of the sheet, got {name:?}"),
        )
    };
    let (index, own) = found.ok_or_else(missing)?;
    let mut values = values_of(own);
    let is_ansi = doc.recipe().standard == DRAFTING_ANSI;
    values.insert("standard", choice(STANDARDS[usize::from(!is_ansi)]));
    let target_id = FeatureId::new(index as u64 + 1)?;
    let tool = DrawingInteractiveTool::new(&SPEC, ToolLaunchMode::Edit { target_id });
    let values = values.into_iter().map(|(id, value)| (id.to_owned(), value));
    Ok(Box::new(tool.with_values(values.collect())))
}

fn values_of(own: &DrawingLeaderUnitAttributes) -> BTreeMap<&'static str, PanelValue> {
    let on = PanelValue::Toggle;
    BTreeMap::from([
        ("standards", on(own.use_standards_notation)),
        ("linear", choice(&own.primary_linear_units)),
        ("decimal", choice(&own.primary_decimal_marker)),
        ("unit_string", on(own.primary_unit_string)),
        ("leading", on(own.primary_leading_zeros)),
        ("trailing", on(own.primary_trailing_zeros)),
        ("alternate", on(own.alternate_units_enabled)),
        ("alternate_linear", choice(&own.alternate_linear_units)),
        (
            "alternate_precision",
            choice(&own.alternate_precision.to_string()),
        ),
        ("alternate_decimal", choice(&own.alternate_decimal_marker)),
        ("alternate_unit_string", on(own.alternate_unit_string)),
        ("alternate_leading", on(own.alternate_leading_zeros)),
        ("alternate_trailing", on(own.alternate_trailing_zeros)),
        ("display_style", choice(&own.alternate_display_style)),
    ])
}

/// The notation of the standard has no fields to change.
pub(in crate::slices) fn adapt(panel: &mut PropertyPanelSpec) {
    let is_own = !view_panel::is_checked(panel, "standards");
    let has_alternate = is_own && view_panel::is_checked(panel, "alternate");
    panel.set_enabled("standard", false);
    for field in OWN {
        panel.set_enabled(field, is_own);
    }
    for field in ALTERNATE {
        panel.set_enabled(field, has_alternate);
    }
}

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let ToolLaunchMode::Edit { target_id } = mode else {
        return Err(wire_err("unitAttributes", "a text that the user selected"));
    };
    let changed = attributes_of(input)?;
    let own = doc.unit_attributes_mut(target_id.raw() as usize - 1);
    *own.map_err(|cause| wire_err("unitAttributes", cause))? = changed;
    Ok("Changed the unit attributes".to_owned())
}

fn attributes_of(input: &PanelInput) -> Result<DrawingLeaderUnitAttributes, DomainError> {
    let on = |id: &str| input.picks.get(id) == Some(&PanelValue::Toggle(true));
    let own = |id: &str| input.shown(id).map(str::to_owned);
    let precision = input.shown("alternate_precision")?;
    let unknown = |cause| wire_err("alternatePrecision", format!("{precision:?}: {cause}"));
    Ok(DrawingLeaderUnitAttributes {
        use_standards_notation: on("standards"),
        primary_linear_units: own("linear")?,
        primary_decimal_marker: own("decimal")?,
        primary_unit_string: on("unit_string"),
        primary_leading_zeros: on("leading"),
        primary_trailing_zeros: on("trailing"),
        alternate_units_enabled: on("alternate"),
        alternate_linear_units: own("alternate_linear")?,
        alternate_decimal_marker: own("alternate_decimal")?,
        alternate_unit_string: on("alternate_unit_string"),
        alternate_leading_zeros: on("alternate_leading"),
        alternate_trailing_zeros: on("alternate_trailing"),
        alternate_display_style: own("display_style")?,
        alternate_precision: precision.parse().map_err(unknown)?,
    })
}

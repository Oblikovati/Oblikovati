// SPDX-License-Identifier: GPL-2.0-only
//! The panel fields of one side: its section and its flange.
use super::{
    super::panel_parts::{choice, number, quantity, toggle},
    ENDS, MEASURES, MODES, SECTIONS, SPECIFIES, chosen, place,
    side_names::{Field, SideNames},
};
use crate::{
    features::{panel_input::PanelInput, spec::prelude::*},
    surfacing::fillets_blends::edge_roll::{RollEnd, RollFlange, RollSection, RollSide},
};
use serde_json::{Value, json};

const SECTION_TEXTS: &[&str] = &[SECTIONS[0].0, SECTIONS[1].0, SECTIONS[2].0];
const SPECIFY_TEXTS: &[&str] = &[SPECIFIES[0].0, SPECIFIES[1].0, SPECIFIES[2].0];

/// The fields of a section. `size` and `factor` are the first values of the panel.
pub(super) const fn section_fields(
    side: &SideNames,
    size: &'static str,
    factor: &'static str,
) -> [FieldBlueprint; 6] {
    let [mode, measure] = side.first;
    [
        options(side.mode, SECTION_TEXTS, SECTIONS[mode].0),
        options(side.specify, SPECIFY_TEXTS, SPECIFIES[measure].0),
        quantity_of(side.sizes[0], Dimension::Length, size),
        quantity_of(side.sizes[1], Dimension::Length, size),
        quantity_of(side.sizes[2], Dimension::Length, size),
        quantity_of(side.factor, Dimension::Unitless, factor),
    ]
}

/// The fields of a flange that ends as one of the texts `ends`.
pub(super) const fn flange_fields(
    side: &SideNames,
    ends: &'static [&'static str],
) -> [FieldBlueprint; 4] {
    [
        toggle(side.create.id, side.create.label, true),
        options(side.end, ends, ENDS[0].0),
        quantity_of(side.angles[0], Dimension::Angle, "90 deg"),
        quantity_of(side.length, Dimension::Length, "10 mm"),
    ]
}

const fn options(
    field: Field,
    texts: &'static [&'static str],
    first: &'static str,
) -> FieldBlueprint {
    choice(field.id, field.label, texts, first)
}

pub(super) const fn quantity_of(
    field: Field,
    dimension: Dimension,
    first: &'static str,
) -> FieldBlueprint {
    quantity(field.id, field.label, dimension, first)
}

/// True when the panel shows `field`, and nothing for a field of another part of the panel. A
/// circular arc has one radius and no form factor.
pub(super) fn is_shown(side: &SideNames, field: &str, values: &InitialPanelValues) -> Option<bool> {
    let [mode, measure] = side.first;
    let is_circular = chosen(values, side.mode.id, SECTIONS[mode].0) == SECTIONS[0].0;
    let specified = chosen(values, side.specify.id, SPECIFIES[measure].0);
    let end = chosen(values, side.end.id, ENDS[0].0);
    if field == side.specify.id {
        return Some(!is_circular || specified != SPECIFIES[0].0);
    }
    if field == side.factor.id {
        return Some(!is_circular);
    }
    if let Some(at) = side.sizes.iter().position(|size| size.id == field) {
        return Some(SPECIFIES[at].0 == specified);
    }
    let angle = side.angles.iter().position(|angle| angle.id == field)?;
    Some(end == [ENDS[0].0, ENDS[2].0][angle])
}

/// The section of a side as an argument.
pub(super) fn section_args(
    input: &mut PanelInput<'_>,
    side: &'static SideNames,
) -> Result<Value, DomainError> {
    let mut args = json!({
        "sectionMode": input.choice_as(side.mode.id, &SECTIONS)?,
        "specify": input.choice_as(side.specify.id, &SPECIFIES)?,
    });
    for (field, key) in side.optional() {
        if is_shown(side, field.id, input.values()) == Some(true) {
            args[key] = json!(input.expression(field.id)?);
        }
        input.not_applicable(&[field.id]);
    }
    Ok(args)
}

/// The flange of a side as an argument. The roll has its angle also without a flange.
pub(super) fn flange_args(
    input: &mut PanelInput<'_>,
    side: &'static SideNames,
) -> Result<Value, DomainError> {
    let end = input.choice_as(side.end.id, &ENDS)?;
    let mut args = json!({
        "create": input.toggle(side.create.id)?,
        "type": end,
        "length": input.expression(side.length.id)?,
    });
    input.not_applicable(&side.angles.map(|field| field.id));
    if let Some(angle) = angle_field(side, end) {
        args["angle"] = json!(input.expression(angle.id)?);
    }
    Ok(args)
}

/// The field of the angle for an end with this API name. A tangent end has no angle.
fn angle_field(side: &SideNames, end: &str) -> Option<Field> {
    let names = [ENDS[0].1, ENDS[2].1].into_iter();
    let found = names.zip(side.angles).find(|(name, _)| *name == end);
    found.map(|(_, field)| field)
}

/// The values of the two parts of a side.
pub(super) fn shown_side(names: &SideNames, side: &RollSide) -> InitialPanelValues {
    let mut shown = shown_section(names, &side.section);
    shown.extend(shown_flange(names, &side.flange));
    shown
}

fn shown_section(names: &SideNames, section: &RollSection) -> InitialPanelValues {
    let mode = place(&MODES, &section.mode);
    let measure = place(&MEASURES, &section.measure);
    let size = expr_val(section.size.value(), "cm");
    panel_map([
        (names.mode.id, choice_value(SECTIONS[mode].0)),
        (names.specify.id, choice_value(SPECIFIES[measure].0)),
        (names.sizes[measure].id, size),
        (names.factor.id, number(section.form_factor)),
    ])
}

fn shown_flange(names: &SideNames, flange: &RollFlange) -> InitialPanelValues {
    let (text, name) = match flange.end {
        RollEnd::Sweep => ENDS[0],
        RollEnd::Tangent => ENDS[1],
        RollEnd::Draft(_) => ENDS[2],
    };
    let angle = angle_field(names, name).map(|field| {
        let angle = expr_val(flange.angle.value(), "deg");
        (field.id.to_owned(), angle)
    });
    let mut shown = panel_map([
        (names.create.id, PanelValue::Toggle(flange.create)),
        (names.end.id, choice_value(text)),
        (names.length.id, expr_val(flange.length.value(), "cm")),
    ]);
    shown.extend(angle);
    shown
}

#[cfg(test)]
#[path = "side_fields_tests.rs"]
mod tests;

// SPDX-License-Identifier: GPL-2.0-only
//! The options of a circular pattern: orientation, irregular angles, creation method, and extents
//! (#4432).
use crate::{
    feature::circular_pattern::{
        CircularPatternComputeMethod as Method, CircularPatternExtents,
        CircularPatternInclusion as Inclusion, CircularPatternIrregularMember,
        CircularPatternOrientation as Orientation, CircularPatternPointRef, CircularPatternRecipe,
    },
    features::{
        field::{FieldBlueprint, choice, picks, quantity},
        list_field::StepSpec,
        panel_input::PanelInput,
        panel_values::choice_value,
        pattern_fields::{
            BOUNDARY, BY_POINT, OCCURRENCE, OCCURRENCE_BASE, OFFSET, boundary_value,
            creation_method, irregular, point_value, row_texts, show_rows,
        },
        spec::{InitialPanelValues, expr_val, panel_map, sel_val},
        wire_helpers::wire_err,
    },
};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{Dimension, DomainError};
use serde::{Deserialize, Serialize};

pub(super) const ORIENTATION: FieldBlueprint = choice(
    "orientation",
    "Orientation",
    &["Rotational", "Fixed"],
    "Rotational",
);
pub(super) const BASE_POINT: FieldBlueprint =
    picks("base_point", "Base Point", SelectorKind::Vertex, 0, Some(1));
const ROW: [&str; 2] = ["members", "member_angle"];
const IRREGULAR: StepSpec = irregular("Irregular Angle", &ROW, |row| row_texts(row, ROW));
pub(super) const ROWS: FieldBlueprint = FieldBlueprint::Steps {
    id: "irregular",
    spec: &IRREGULAR,
};
pub(super) const MEMBERS: FieldBlueprint =
    picks(ROW[0], "Select Members", SelectorKind::Occurrence, 1, None);
pub(super) const MEMBER_ANGLE: FieldBlueprint =
    quantity(ROW[1], "Member Angle", Dimension::Angle, "0 deg");
const CENTROID: &str = "Centroid";
pub(super) const EXTENTS: &[FieldBlueprint] = &[
    BOUNDARY,
    OFFSET,
    choice(
        "inclusion",
        "Inclusion",
        &[CENTROID, "Entire", BY_POINT],
        CENTROID,
    ),
    OCCURRENCE_BASE,
];
pub(super) const ADVANCED: &[FieldBlueprint] = &[creation_method("Identical")];

/// The options that the contract has no names for; the recipe stores them in this form.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct CircularOptions {
    orientation: Orientation,
    base_point: Option<CircularPatternPointRef>,
    irregular_members: Vec<CircularPatternIrregularMember>,
    compute_method: Method,
    extents: Option<CircularPatternExtents>,
}

impl CircularOptions {
    pub(super) fn put_into(self, recipe: &mut CircularPatternRecipe) {
        recipe.orientation = self.orientation;
        recipe.base_point = self.base_point;
        recipe.irregular_members = self.irregular_members;
        recipe.compute_method = self.compute_method;
        recipe.extents = self.extents;
    }

    pub(super) fn from_panel(input: &mut PanelInput<'_>) -> Result<Self, DomainError> {
        let orientation = match input.choice("orientation")?.as_str() {
            "Fixed" => Orientation::Fixed,
            _ => Orientation::Rotational,
        };
        let base_point = match orientation {
            Orientation::Fixed => input.pattern_point("base_point")?,
            Orientation::Rotational => None,
        };
        input.not_applicable(&["base_point"]);
        Ok(Self {
            orientation,
            base_point,
            irregular_members: irregular_members(input)?,
            compute_method: compute_method(input)?,
            extents: panel_extents(input)?,
        })
    }
}

fn compute_method(input: &mut PanelInput<'_>) -> Result<Method, DomainError> {
    let choice = input.choice("creation_method")?;
    let methods = [Method::Optimized, Method::Identical, Method::Adjust];
    let found = methods.into_iter().find(|method| method.label() == choice);
    found.ok_or_else(|| input.refuse("creation_method", "Optimized, Identical, or Adjust"))
}

fn irregular_row_members(
    row: &mut PanelInput<'_>,
) -> Result<Vec<CircularPatternIrregularMember>, DomainError> {
    let angle = row.expression("member_angle")?;
    let angle = row.evaluate("member_angle", &angle)?;
    if angle.dimension != Dimension::Angle {
        return Err(row.refuse("member_angle", "an angle, for example 60 deg"));
    }
    row.occurrences("members")?
        .into_iter()
        .map(|number| {
            let refused = |_| wire_err(format!("occurrence {number:?}"), "a whole number");
            Ok(CircularPatternIrregularMember {
                member_index: number.parse().map_err(refused)?,
                angle_radians: angle.value,
            })
        })
        .collect()
}

fn irregular_members(
    input: &mut PanelInput<'_>,
) -> Result<Vec<CircularPatternIrregularMember>, DomainError> {
    let mut members = Vec::new();
    for row in input.steps("irregular", &IRREGULAR) {
        members.extend(irregular_row_members(&mut input.with_values(&row))?);
    }
    Ok(members)
}

fn panel_extents(
    input: &mut PanelInput<'_>,
) -> Result<Option<CircularPatternExtents>, DomainError> {
    let boundary = input.pattern_boundary(CENTROID)?;
    Ok(boundary.map(|boundary| CircularPatternExtents {
        boundary_face: Some(boundary.face),
        offset_cm: boundary.offset_cm,
        inclusion: match boundary.inclusion.as_str() {
            "Entire" => Inclusion::Entire,
            BY_POINT => Inclusion::BasePoint,
            _ => Inclusion::Centroid,
        },
        occurrence_base: boundary.base,
    }))
}

/// The panel values of the options of an existing pattern.
pub(super) fn shown_options(recipe: &CircularPatternRecipe) -> InitialPanelValues {
    let mut values = panel_map([
        ("orientation", choice_value(recipe.orientation.label())),
        ("base_point", point_value(recipe.base_point)),
        (
            "creation_method",
            choice_value(recipe.compute_method.label()),
        ),
    ]);
    show_rows(&mut values, ("irregular", &IRREGULAR), shown_rows(recipe));
    if let Some(extents) = &recipe.extents {
        values.extend(shown_extents(extents));
    }
    values
}

/// One row for each angle; its members are in the sequence of the recipe.
fn shown_rows(recipe: &CircularPatternRecipe) -> Vec<InitialPanelValues> {
    let mut rows: Vec<(f64, Vec<String>)> = Vec::new();
    for member in &recipe.irregular_members {
        let item = format!("{OCCURRENCE}{}", member.member_index);
        match rows.last_mut() {
            Some((angle, items)) if *angle == member.angle_radians => items.push(item),
            _ => rows.push((member.angle_radians, vec![item])),
        }
    }
    let row = |(angle, items): (f64, Vec<String>)| {
        let angle = expr_val(angle.to_degrees(), "deg");
        panel_map([(ROW[0], sel_val(items)), (ROW[1], angle)])
    };
    rows.into_iter().map(row).collect()
}

fn shown_extents(extents: &CircularPatternExtents) -> InitialPanelValues {
    let inclusion = match extents.inclusion {
        Inclusion::Centroid => CENTROID,
        Inclusion::Entire => "Entire",
        Inclusion::BasePoint => BY_POINT,
    };
    let face = extents.boundary_face.as_deref().unwrap_or_default();
    panel_map([
        ("boundary", boundary_value(face)),
        ("boundary_offset", expr_val(extents.offset_cm, "cm")),
        ("inclusion", choice_value(inclusion)),
        ("occurrence_base", point_value(extents.occurrence_base)),
    ])
}

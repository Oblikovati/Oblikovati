// SPDX-License-Identifier: GPL-2.0-only
//! The options of a rectangular pattern: the distribution and the irregular distances of each
//! direction, the creation method, and the extents (#4432).
use crate::{
    feature::{
        circular_pattern::CircularPatternPointRef,
        rectangular_pattern::{
            IrregularPatternDistance, PatternBoundaryInclusion as Inclusion,
            PatternBoundaryOptions, PatternCreationMethod as Method, PatternPointRef,
            RectangularDistribution, RectangularPatternOptions, RectangularPatternRecipe,
        },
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

const ROW_1: [&str; 2] = ["members1", "member_distance1"];
const ROW_2: [&str; 2] = ["members2", "member_distance2"];
const FIELDS: [[&str; 2]; 2] = [ROW_1, ROW_2];
const LISTS: [&str; 2] = ["irregular1", "irregular2"];
const DISTRIBUTIONS: [&str; 2] = ["distribution1", "distribution2"];
static IRREGULAR: [StepSpec; 2] = [
    irregular("Irregular Distance 1", &ROW_1, |row| row_texts(row, ROW_1)),
    irregular("Irregular Distance 2", &ROW_2, |row| row_texts(row, ROW_2)),
];

pub(super) const fn distribution(id: &'static str, label: &'static str) -> FieldBlueprint {
    choice(id, label, &["Spacing", "Distance", "MidPlane"], "Spacing")
}

pub(super) const ROWS_1: FieldBlueprint = FieldBlueprint::Steps {
    id: LISTS[0],
    spec: &IRREGULAR[0],
};
pub(super) const ROWS_2: FieldBlueprint = FieldBlueprint::Steps {
    id: LISTS[1],
    spec: &IRREGULAR[1],
};

pub(super) const fn members(id: &'static str) -> FieldBlueprint {
    picks(id, "Select Members", SelectorKind::Occurrence, 1, None)
}

pub(super) const fn member_distance(id: &'static str) -> FieldBlueprint {
    quantity(id, "Member Distance", Dimension::Length, "0 mm")
}

const ALL_INSIDE: &str = "All Inside";
pub(super) const EXTENTS: &[FieldBlueprint] = &[
    BOUNDARY,
    OFFSET,
    choice(
        "inclusion",
        "Inclusion",
        &[ALL_INSIDE, "Centroid", BY_POINT],
        ALL_INSIDE,
    ),
    OCCURRENCE_BASE,
];
pub(super) const ADVANCED: &[FieldBlueprint] = &[creation_method("Optimized")];

/// The options that the contract has no names for, and the directions with a middle seed.
pub(super) fn from_panel(
    input: &mut PanelInput<'_>,
) -> Result<(RectangularPatternOptions, [bool; 2]), DomainError> {
    let mut options = RectangularPatternOptions::default();
    let mut mid_plane = [false; 2];
    for axis in 0..2 {
        let choice = input.choice(DISTRIBUTIONS[axis])?;
        mid_plane[axis] = choice == "MidPlane";
        if choice == "Distance" {
            options.distribution[axis] = RectangularDistribution::Distance;
        }
        options.irregular_distances[axis] = irregular_distances(input, axis)?;
    }
    options.creation_method = panel_method(input)?;
    options.boundary = panel_boundary(input)?;
    Ok((options, mid_plane))
}

fn panel_method(input: &mut PanelInput<'_>) -> Result<Method, DomainError> {
    let choice = input.choice("creation_method")?;
    let methods = [Method::Optimized, Method::Identical, Method::Adjust];
    let found = methods.into_iter().find(|method| method.label() == choice);
    found.ok_or_else(|| input.refuse("creation_method", "Optimized, Identical, or Adjust"))
}

fn irregular_distances(
    input: &mut PanelInput<'_>,
    axis: usize,
) -> Result<Vec<IrregularPatternDistance>, DomainError> {
    let mut distances = Vec::new();
    let [members, distance] = FIELDS[axis];
    for row in input.steps(LISTS[axis], &IRREGULAR[axis]) {
        let mut row = input.with_values(&row);
        let cells = row.occurrences(members)?;
        distances.push(IrregularPatternDistance {
            members: cells
                .iter()
                .map(|cell| read_cell(cell))
                .collect::<Result<_, _>>()?,
            distance_cm: row.length_cm(distance)?,
        });
    }
    Ok(distances)
}

/// Read the place of an occurrence from the seed, for example "1,0".
fn read_cell(cell: &str) -> Result<[i64; 2], DomainError> {
    let numbers = cell
        .split(',')
        .map(str::parse)
        .collect::<Result<Vec<i64>, _>>();
    let cell_of = numbers.ok().and_then(|numbers| numbers.try_into().ok());
    cell_of.ok_or_else(|| wire_err(format!("occurrence {cell:?}"), "two whole numbers"))
}

fn boundary_base_point(
    input: &mut PanelInput<'_>,
    base: Option<CircularPatternPointRef>,
) -> Result<Option<PatternPointRef>, DomainError> {
    match base {
        None => Ok(None),
        Some(CircularPatternPointRef::OriginCenter) => Ok(Some(PatternPointRef::OriginCenter)),
        // The recipe has no link to a work point, thus it stores the place.
        Some(_) => Ok(input
            .points("occurrence_base")?
            .first()
            .copied()
            .map(PatternPointRef::Point)),
    }
}

fn panel_boundary(
    input: &mut PanelInput<'_>,
) -> Result<Option<PatternBoundaryOptions>, DomainError> {
    let Some(boundary) = input.pattern_boundary(ALL_INSIDE)? else {
        return Ok(None);
    };
    let occurrence_base = boundary_base_point(input, boundary.base)?;
    let inclusion = match boundary.inclusion.as_str() {
        "Centroid" => Inclusion::Centroid,
        BY_POINT => Inclusion::OccurrenceBase,
        _ => Inclusion::AllInside,
    };
    Ok(Some(PatternBoundaryOptions {
        face: boundary.face,
        offset_cm: boundary.offset_cm,
        inclusion,
        occurrence_base,
    }))
}

/// The panel values of the options of an existing pattern.
pub(super) fn shown_options(recipe: &RectangularPatternRecipe) -> InitialPanelValues {
    let options = &recipe.options;
    let method = choice_value(options.creation_method.label());
    let mut values = panel_map([("creation_method", method)]);
    for axis in 0..2 {
        let distribution = choice_value(shown_distribution(recipe, axis));
        values.insert(DISTRIBUTIONS[axis].into(), distribution);
        let rows = options.irregular_distances[axis].iter();
        let rows = rows.map(|row| shown_row(row, FIELDS[axis])).collect();
        show_rows(&mut values, (LISTS[axis], &IRREGULAR[axis]), rows);
    }
    if let Some(boundary) = &options.boundary {
        values.extend(shown_boundary(boundary));
    }
    values
}

fn shown_distribution(recipe: &RectangularPatternRecipe, axis: usize) -> &'static str {
    let own = recipe.options.distribution[axis];
    match (recipe.mid_plane[axis], own) {
        (true, _) => "MidPlane",
        (false, RectangularDistribution::Distance) => "Distance",
        _ if recipe.fitted => "Distance",
        _ => "Spacing",
    }
}

fn shown_row(row: &IrregularPatternDistance, [members, distance]: [&str; 2]) -> InitialPanelValues {
    let cells = row.members.iter();
    let cells = cells.map(|[x, y]| format!("{OCCURRENCE}{x},{y}")).collect();
    let mut shown = InitialPanelValues::new();
    shown.insert(members.into(), sel_val(cells));
    shown.insert(distance.into(), expr_val(row.distance_cm, "cm"));
    shown
}

fn shown_boundary(boundary: &PatternBoundaryOptions) -> InitialPanelValues {
    let inclusion = match boundary.inclusion {
        Inclusion::AllInside => ALL_INSIDE,
        Inclusion::Centroid => "Centroid",
        Inclusion::OccurrenceBase => BY_POINT,
    };
    let base = boundary.occurrence_base.map(|point| match point {
        PatternPointRef::OriginCenter => CircularPatternPointRef::OriginCenter,
        PatternPointRef::Point(at) => CircularPatternPointRef::Custom(at),
    });
    panel_map([
        ("boundary", boundary_value(&boundary.face)),
        ("boundary_offset", expr_val(boundary.offset_cm, "cm")),
        ("inclusion", choice_value(inclusion)),
        ("occurrence_base", point_value(base)),
    ])
}

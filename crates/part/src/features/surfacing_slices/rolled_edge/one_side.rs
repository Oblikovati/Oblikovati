// SPDX-License-Identifier: GPL-2.0-only
//! What Fillet Flange and Tube Flange have in common: one line, one side, and the tables of its
//! sizes (#4405).
use super::{
    super::{curve_input::shown_curves, curve_line::CONTACT_CURVES, source_args::SourceArgs},
    TRIMS, place,
    range_fields::{RANGE, shown_range},
    roll_args::{Part, SideArgs, SidePicks, add_rolled_edge, check_structure, read_line},
    side_fields::shown_side,
    side_names::SideNames,
    stations::{LAWS, VARIABLE, VARIABLES, shown_side_stations},
    trim_of,
};
use crate::{
    features::{add_registry::AddedFeature, spec::prelude::*},
    surfacing::fillets_blends::edge_roll::{
        RollPiece, RollSide, RollStart, RollVariable, RolledEdgeSpec,
    },
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;

pub(super) const CHAIN: &str = "chainSelect";
pub(super) const SHOW_WALL: &str = "showWall";

/// Make the feature of a tool with one side. `place` is the place of the ball, and the pull direction
/// of a draft angle. The two tools name their common options in the same way.
pub(super) fn add_one_side(
    (doc, eval): Part<'_>,
    (source, names): (SourceArgs<'_>, &'static SideNames),
    (name, items): (&str, Option<&[SurfacingEntityRef]>),
    place: (RollStart, Option<[f64; 3]>),
) -> AddedFeature {
    check_structure(source)?;
    let (key, chain) = (CONTACT_CURVES, source.args[CHAIN] == true);
    let on = read_line((&mut *doc, eval), source, &SidePicks { items, key, chain })?;
    let side = SideArgs { doc, source, names }.side(&on, &RANGE, place)?;
    add_rolled_edge(
        doc,
        (source.kind, name),
        spec_of(source, side)?,
        vec![on.line],
    )
}

fn spec_of(source: SourceArgs<'_>, side: RollSide) -> Result<RolledEdgeSpec, DomainError> {
    Ok(RolledEdgeSpec {
        sides: vec![side],
        gap: None,
        trim: trim_of(source.choice_or_first("trimType", &TRIMS)?),
        show_wall: source.args[SHOW_WALL] == true,
        variable: variable_of(source)?,
        chain: source.args[CHAIN] == true,
        piece: RollPiece::FirstRoll,
    })
}

fn variable_of(source: SourceArgs<'_>) -> Result<RollVariable, DomainError> {
    let given = source.choice_or_first(VARIABLE, &VARIABLES)?;
    Ok(LAWS[place(&VARIABLES.map(|(_, name)| name), &given)])
}

/// The panel values of the side and of its curves.
pub(super) fn shown_one_side(
    (def, doc): (&PartFeatureDefinition, &PartDocument),
    spec: &RolledEdgeSpec,
    names: &SideNames,
) -> InitialPanelValues {
    let side = &spec.sides[0];
    let variable = VARIABLES[place(&LAWS, &spec.variable)].0;
    let mut shown = shown_side(names, side);
    shown.extend(shown_range(&RANGE, side.range));
    shown.extend(shown_side_stations((def, doc), side));
    shown.extend(panel_map([
        (CONTACT_CURVES, shown_curves(def)),
        (VARIABLE, choice_value(variable)),
    ]));
    shown
}

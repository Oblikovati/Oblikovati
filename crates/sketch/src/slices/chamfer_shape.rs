// SPDX-License-Identifier: GPL-2.0-only
//! The three methods of Chamfer: what its panel shows for each one, and the size that it gives to
//! the corner (#4430).

use super::{
    SketchToolKind, tool_panel::toggle, tool_recipe::SketchToolRecipe, transform_stage::is_on,
};
use crate::sketch::{Sketch2D, SketchCornerSize, SketchEntityId};
use oblikovati_command_core::PanelControlSpec;
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

pub(super) const METHOD: &str = "method";
/// The switch for the dimensions of a new chamfer.
pub(super) const CREATE_DIMENSIONS: &str = "create_dimensions";
/// The switch with the equal sign. While it is on, new corners follow the sizes of the first one.
pub(super) const LINKED_CORNERS: &str = "equal";
pub(super) const METHODS: &[&str] = &["Single Distance", "Two Distances", "Distance and Angle"];
/// The text of a switch that is on, as `is_on` reads it.
const ON: &str = "on";
const PRIMARY: &str = "primary";
const SECONDARY: &str = "secondary";
const ANGLE: &str = "angle";
/// The first values of the fields that only one method has.
const FIRST_VALUES: [(&str, &str); 2] = [(SECONDARY, "2 mm"), (ANGLE, "45 deg")];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ChamferMethod {
    SingleDistance,
    TwoDistances,
    DistanceAngle,
}

/// The method that the user selected. A program and the command line give only the values, thus
/// the values then tell the method.
pub(super) fn method_of(recipe: &SketchToolRecipe) -> ChamferMethod {
    use ChamferMethod as M;
    let is_given = |id| !recipe.text(id).is_empty();
    match METHODS.iter().position(|it| *it == recipe.text(METHOD)) {
        Some(0) => M::SingleDistance,
        Some(1) => M::TwoDistances,
        Some(_) => M::DistanceAngle,
        None if is_given(ANGLE) => M::DistanceAngle,
        None if is_given(SECONDARY) => M::TwoDistances,
        None => M::SingleDistance,
    }
}

pub(super) fn has_switch(kind: SketchToolKind, id: &str) -> bool {
    kind == SketchToolKind::Chamfer && matches!(id, CREATE_DIMENSIONS | LINKED_CORNERS)
}

/// A new Chamfer makes dimensions until the user changes the switch.
pub(super) fn first_switches(kind: SketchToolKind) -> Option<(String, String)> {
    (kind == SketchToolKind::Chamfer).then(|| (CREATE_DIMENSIONS.into(), ON.into()))
}

/// Keep the method and its values together after the field `id` changed: a selected method has a
/// value in each of its fields, and a value from the command line selects its method.
pub(super) fn follow_field(recipe: &mut SketchToolRecipe, id: &str) {
    if recipe.kind != SketchToolKind::Chamfer {
        return;
    }
    let has_method = !recipe.text(METHOD).is_empty();
    match id {
        METHOD => fill_empty_values(recipe),
        SECONDARY if has_method => set_method(recipe, ChamferMethod::TwoDistances),
        ANGLE if has_method => set_method(recipe, ChamferMethod::DistanceAngle),
        _ => {}
    }
}

fn set_method(recipe: &mut SketchToolRecipe, method: ChamferMethod) {
    let name = METHODS[method as usize];
    recipe.fields.insert(METHOD.into(), name.into());
}

fn fill_empty_values(recipe: &mut SketchToolRecipe) {
    for (id, value) in FIRST_VALUES {
        if recipe.text(id).is_empty() {
            recipe.fields.insert(id.into(), value.into());
        }
    }
}

pub(super) fn method_choice(recipe: &SketchToolRecipe) -> Option<PanelControlSpec> {
    (recipe.kind == SketchToolKind::Chamfer).then(|| PanelControlSpec::EnumChoice {
        id: METHOD.into(),
        label: "Method".into(),
        options: METHODS.iter().map(|name| (*name).into()).collect(),
        selected: METHODS[method_of(recipe) as usize].into(),
        radio: true,
    })
}

/// The two switches of the panel. Without dimensions, a corner has no size that can follow.
pub(super) fn switches(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    if recipe.kind != SketchToolKind::Chamfer {
        return Vec::new();
    }
    let shown = [
        (CREATE_DIMENSIONS, "Create Dimensions"),
        (LINKED_CORNERS, "Equal"),
    ];
    let shown = shown.into_iter();
    shown
        .map(|(id, label)| toggle(id, label, is_on(recipe, id)))
        .collect()
}

/// The panel shows only the values of the selected method.
pub(super) fn hides_value(recipe: &SketchToolRecipe, id: &str) -> bool {
    recipe.kind == SketchToolKind::Chamfer && id != PRIMARY && !uses_value(recipe, id)
}

fn uses_value(recipe: &SketchToolRecipe, id: &str) -> bool {
    match method_of(recipe) {
        ChamferMethod::SingleDistance => id == PRIMARY,
        ChamferMethod::TwoDistances => matches!(id, PRIMARY | SECONDARY),
        ChamferMethod::DistanceAngle => matches!(id, PRIMARY | ANGLE),
    }
}

/// The text of a value, or an empty text when the method does not have this value.
pub(super) fn used_text<'a>(recipe: &'a SketchToolRecipe, id: &str) -> &'a str {
    if uses_value(recipe, id) {
        recipe.text(id)
    } else {
        ""
    }
}

/// The first value of the method that no chamfer can have.
pub(super) fn refused_size(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Option<&'static str> {
    let used = [PRIMARY, SECONDARY, ANGLE].into_iter();
    let mut used = used.filter(|id| uses_value(recipe, id));
    used.find(|id| !recipe.value(id, sheet).is_ok_and(|size| size > 0.0))
}

pub(super) fn corner_size(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Result<SketchCornerSize, DomainError> {
    require_one_method(recipe)?;
    let distance = recipe.value(PRIMARY, sheet)?;
    Ok(match method_of(recipe) {
        ChamferMethod::SingleDistance => SketchCornerSize::Chamfer([distance; 2]),
        ChamferMethod::TwoDistances => {
            SketchCornerSize::Chamfer([distance, recipe.value(SECONDARY, sheet)?])
        }
        ChamferMethod::DistanceAngle => SketchCornerSize::ChamferDistanceAngle {
            distance,
            angle: recipe.value(ANGLE, sheet)?,
        },
    })
}

/// Without a selected method, a second distance and an angle together have no meaning.
fn require_one_method(recipe: &SketchToolRecipe) -> Result<(), DomainError> {
    let is_given = |id: &&str| !recipe.text(id).is_empty();
    if !is_given(&METHOD) && [SECONDARY, ANGLE].iter().all(is_given) {
        return Err(recipe.refused("either a second distance or an angle, not both"));
    }
    Ok(())
}

/// The two lines of the corner at the point `corner`, when only two lines end there.
pub(super) fn lines_at_corner(
    sketch: &Sketch2D,
    corner: SketchEntityId,
) -> Option<[SketchEntityId; 2]> {
    let is_corner = |end: &SketchEntityId| {
        *end == corner || sketch.points_coincident(*end, corner).unwrap_or(false)
    };
    let ends_here = sketch
        .lines()
        .iter()
        .filter(|line| line.endpoints.iter().any(is_corner));
    let found: Vec<_> = ends_here.map(|line| line.id).collect();
    found.try_into().ok()
}

#[cfg(test)]
#[path = "chamfer_shape_tests.rs"]
mod tests;

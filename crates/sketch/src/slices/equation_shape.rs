// SPDX-License-Identifier: GPL-2.0-only
//! The four forms of Equation Curve: what its panel shows for each one, the values that no curve
//! can have, and the curve that the values give (#4430).

use super::{
    SketchToolKind,
    tool_eval::{SketchEvalContext, ToolEdit},
    tool_recipe::{SketchToolRecipe, default_tool_fields},
};
use crate::sketch::{
    Sketch2D, SketchEntityId, SketchEquationCoordinateSystem, SketchEquationCurveInput,
    SketchEquationRepresentation, SketchError, entity_id, equation_expr::EquationExprStatus,
    equation_range, evaluate_sketch_equation_curve, name_literal_units,
};
use oblikovati_command_core::{PanelControlSpec, SketchPickCheck};
use oblikovati_foundation::{DomainError, RecipeIdAllocator};
use oblikovati_parameters::ParameterSheet;

mod editor;
pub(super) use editor::{has_state, has_switch};

/// The bound that the user changed last. A wrong range shows the other bound in red.
const CHANGED_BOUND: &str = "changed_bound";
pub(super) const FORM: &str = "form";
pub(super) const SYSTEM: &str = "system";
const FORMS: &[&str] = &["Parametric", "Explicit"];
const SYSTEMS: &[&str] = &["Cartesian", "Polar"];
const FIRST: &str = "text";
pub(super) const SECOND: &str = "second";
const MINIMUM: &str = "primary";
const MAXIMUM: &str = "secondary";
/// The equations together are not complete, and no field alone is wrong.
const EQUATION: &str = "equation";
/// The last angle of an explicit polar curve is a full turn, and not 1.
const FULL_TURN: &str = "360deg";

/// The choices of the panel, and the names of the four inputs in each form. An explicit curve has
/// one equation.
type Labels = [Option<&'static str>; 4];

fn is_equation(recipe: &SketchToolRecipe) -> bool {
    recipe.kind == SketchToolKind::EquationCurve
}

fn is_explicit(recipe: &SketchToolRecipe) -> bool {
    recipe.text(FORM) == FORMS[1]
}

fn is_polar(recipe: &SketchToolRecipe) -> bool {
    recipe.text(SYSTEM) == SYSTEMS[1]
}

/// The values of the choice `id`; `None` when the field is not a choice of Equation Curve.
pub(super) fn choices(kind: SketchToolKind, id: &str) -> Option<&'static [&'static str]> {
    match id {
        _ if kind != SketchToolKind::EquationCurve => None,
        FORM => Some(FORMS),
        SYSTEM => Some(SYSTEMS),
        _ => None,
    }
}

/// The variable has a different name and unit in each form, thus a new form starts with new
/// equations and bounds.
pub(super) fn follow_field(recipe: &mut SketchToolRecipe, id: &str) {
    if is_equation(recipe) && matches!(id, MINIMUM | MAXIMUM) {
        recipe.fields.insert(CHANGED_BOUND.into(), id.into());
    }
    editor::hide_units(recipe, id);
    if choices(recipe.kind, id).is_none() {
        return;
    }
    recipe.fields.extend(default_tool_fields(recipe.kind));
    if is_explicit(recipe) && is_polar(recipe) {
        recipe.fields.insert(MAXIMUM.into(), FULL_TURN.into());
    }
}

fn labels(recipe: &SketchToolRecipe) -> Labels {
    match (is_explicit(recipe), is_polar(recipe)) {
        (false, false) => [Some("x(t)"), Some("y(t)"), Some("tmin"), Some("tmax")],
        (false, true) => [Some("r(t)"), Some("a(t)"), Some("tmin"), Some("tmax")],
        (true, false) => [Some("y(x)"), None, Some("xmin"), Some("xmax")],
        (true, true) => [Some("r(a)"), None, Some("amin"), Some("amax")],
    }
}

/// The controls of the panel; `None` for the other tools.
pub(super) fn equation_controls(recipe: &SketchToolRecipe) -> Option<Vec<PanelControlSpec>> {
    if !is_equation(recipe) {
        return None;
    }
    let explicit = usize::from(is_explicit(recipe));
    let polar = usize::from(is_polar(recipe));
    let form = choice(FORM, "Form", FORMS, explicit);
    let system = choice(SYSTEM, "Coordinates", SYSTEMS, polar);
    let inputs = [FIRST, SECOND, MINIMUM, MAXIMUM].into_iter();
    let inputs = inputs.zip(labels(recipe));
    let inputs = inputs.filter_map(|(id, label)| Some(text_input(recipe, id, label?)));
    let controls = [form, system].into_iter().chain(inputs);
    Some(controls.chain(editor::view_controls(recipe)).collect())
}

fn text_input(recipe: &SketchToolRecipe, id: &str, label: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: recipe.text(id).into(),
        required: true,
    }
}

fn choice(id: &str, label: &str, names: &[&str], selected: usize) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: names.iter().map(|name| (*name).into()).collect(),
        selected: names[selected].into(),
        radio: true,
    }
}

fn input(recipe: &SketchToolRecipe) -> SketchEquationCurveInput {
    use SketchEquationCoordinateSystem as C;
    use SketchEquationRepresentation as R;
    let explicit = is_explicit(recipe);
    SketchEquationCurveInput {
        representation: if explicit { R::Explicit } else { R::Parametric },
        coordinate_system: if is_polar(recipe) {
            C::Polar
        } else {
            C::Cartesian
        },
        expr_a: recipe.text(FIRST).into(),
        expr_b: (!explicit).then(|| recipe.text(SECOND).into()),
        min_expr: recipe.text(MINIMUM).into(),
        max_expr: recipe.text(MAXIMUM).into(),
        offset: [0.0; 2],
        rotation_deg: 0.0,
    }
}

/// The field that stops the curve. Units that do not fit, and equations that give only one point,
/// have no wrong field: they give the name of the equations together.
pub(super) fn refused_equation(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Option<&'static str> {
    let input = input(recipe);
    let found = evaluate_sketch_equation_curve(&input, sheet);
    let is_malformed =
        |status: &EquationExprStatus| matches!(status, EquationExprStatus::SyntaxError(_));
    if is_malformed(&found.status_a) {
        return Some(FIRST);
    }
    if found.status_b.as_ref().is_some_and(is_malformed) {
        return Some(SECOND);
    }
    if equation_range(&input, sheet).is_none() {
        let keeps_low = recipe.text(CHANGED_BOUND) != MAXIMUM;
        return Some([MINIMUM, MAXIMUM][usize::from(keeps_low)]);
    }
    (!found.can_accept).then_some(EQUATION)
}

/// Why the open Equation Curve has no curve; `None` for the other tools, and when a field is red.
pub(super) fn equation_check(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Option<SketchPickCheck> {
    if !is_equation(recipe) || refused_equation(recipe, sheet) != Some(EQUATION) {
        return None;
    }
    let found = evaluate_sketch_equation_curve(&input(recipe), sheet);
    let reason = found.unit_warning().map(str::to_owned);
    Some(SketchPickCheck::Refused {
        field: None,
        reason,
    })
}

/// Add the curve, or change the one that the user edits.
pub(super) fn place_equation(
    recipe: &SketchToolRecipe,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<ToolEdit, DomainError> {
    let mut input = input(recipe);
    let edited = editor::edited_curve(recipe)?;
    if edited.is_none() {
        name_literal_units(&mut input, ctx.parameters);
    }
    let curve = match edited {
        Some(id) => change_curve(id, input, ctx).map(|()| id),
        None => add_curve(input, recipe.construction, ctx),
    };
    Ok(ToolEdit {
        entities: vec![curve.map_err(SketchError::into_domain_error)?],
        sizes: Vec::new(),
    })
}

fn change_curve(
    id: SketchEntityId,
    input: SketchEquationCurveInput,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<(), SketchError> {
    let ids = &mut *ctx.ids;
    ctx.sketch
        .redefine_equation_curve(id, input, ctx.parameters, || new_id(ids))
}

fn add_curve(
    input: SketchEquationCurveInput,
    construction: bool,
    ctx: &mut SketchEvalContext<'_>,
) -> Result<SketchEntityId, SketchError> {
    let ids = &mut *ctx.ids;
    let made = ctx
        .sketch
        .insert_equation_input(input, construction, ctx.parameters, || new_id(ids));
    made.map(|(id, _)| id)
}

fn new_id(ids: &mut RecipeIdAllocator) -> Result<SketchEntityId, SketchError> {
    entity_id(ids).map_err(|cause| SketchError::Definition(cause.to_string()))
}

/// The curve that OK makes, in a sketch of its own; `None` for the other tools.
pub(super) fn equation_preview(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Option<(Sketch2D, Vec<SketchEntityId>)> {
    if !is_equation(recipe) {
        return None;
    }
    let mut sketch = Sketch2D::default();
    let mut ids = RecipeIdAllocator::default();
    let made = sketch.insert_equation_input(input(recipe), false, sheet, || new_id(&mut ids));
    let (curve, _) = made.ok()?;
    Some((sketch, vec![curve]))
}

#[cfg(test)]
#[path = "equation_shape_tests.rs"]
mod tests;

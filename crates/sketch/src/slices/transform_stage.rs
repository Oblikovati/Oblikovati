// SPDX-License-Identifier: GPL-2.0-only
//! The steps that Copy, Rotate, Scale, and Stretch share (#4430): the geometry, then the base point
//! or the center, then the end point, the angle, or the factor.

use super::{
    SketchToolKind, auto_dimension_tool, block_stage, equation_shape, fillet_memory::OWN_RADIUS,
    offset_stage, pattern_stage, tool_panel::toggle, tool_recipe::SketchToolRecipe,
    transform_policy::BASE_POLICIES,
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_foundation::Dimension;

/// The button that ends the selection of the geometry. The recipe has a field with this name when
/// the selection has ended.
pub(super) const BASE_POINT: &str = "base_point";
/// One selected item is enough.
const OPTIMIZE: &str = "optimize";
/// The user types the positions in the Precise Input window.
const PRECISE: &str = "precise";
/// A paste can use the selected geometry later.
const CLIPBOARD: &str = "clipboard";
/// The answer of the user to the question about the relations: remove them, or keep them.
pub(super) const BREAK: &str = "break";
pub(super) const KEEP: &str = "keep";
/// The answer of the user to the question about the dimensions: change them, or keep them.
pub(super) const RELAX: &str = "relax";
pub(super) const HOLD: &str = "hold";
const ON: &str = "on";
/// The angle of Rotate or the factor of Scale, which the tool asks for after the center.
pub(super) const ANGLE: &str = "primary";
const POLICIES: [&str; 2] = ["dimensions", "relations"];

/// True for a tool with these steps.
pub(super) fn is_staged(kind: SketchToolKind) -> bool {
    kind == SketchToolKind::Copy || changes_geometry(kind)
}

/// The tool changes the picked geometry, thus it has policies for what connects that geometry.
pub(super) fn changes_geometry(kind: SketchToolKind) -> bool {
    use SketchToolKind as K;
    matches!(kind, K::Rotate | K::Scale | K::Stretch)
}

/// The user types the last value of the tool.
fn takes_value(kind: SketchToolKind) -> bool {
    matches!(kind, SketchToolKind::Rotate | SketchToolKind::Scale)
}

/// The tool still waits for its center, thus the keys do not go to its value.
pub(super) fn waits_for_center(recipe: &SketchToolRecipe) -> bool {
    takes_value(recipe.kind) && recipe.points.is_empty()
}

/// The tool takes curves; after this step, each click is a position.
pub(super) fn takes_geometry(recipe: &SketchToolRecipe) -> bool {
    is_staged(recipe.kind) && recipe.points.is_empty() && !is_on(recipe, BASE_POINT)
}

/// The tool has no geometry yet, thus a position is of no use (stretch-08).
pub(super) fn needs_geometry(recipe: &SketchToolRecipe) -> bool {
    takes_geometry(recipe) && recipe.entities.is_empty()
}

pub(super) fn is_on(recipe: &SketchToolRecipe, id: &str) -> bool {
    recipe.text(id) == ON
}

/// The tool has a switch or a button with this name.
pub(super) fn has_switch(kind: SketchToolKind, id: &str) -> bool {
    let is_shared = matches!(id, OPTIMIZE | PRECISE | BASE_POINT);
    let is_own = match kind {
        SketchToolKind::Copy => id == CLIPBOARD,
        kind if changes_geometry(kind) => matches!(id, BREAK | KEEP | RELAX | HOLD),
        SketchToolKind::Fillet => id == OWN_RADIUS,
        _ => false,
    };
    is_own || (is_staged(kind) && is_shared)
}

/// Give a switch its state. The selection of the geometry cannot end before it has an item. Only
/// Stretch lets the user look for the base point first (stretch-55).
pub(super) fn switch(recipe: &mut SketchToolRecipe, id: &str, on: bool) {
    let needs_item = id == BASE_POINT && recipe.kind != SketchToolKind::Stretch;
    if on && needs_item && recipe.entities.is_empty() {
        return;
    }
    let state = if on { ON } else { "" };
    recipe.fields.insert(id.into(), state.into());
}

/// Stretch has a click for its base point, but no geometry: the selection opens again
/// (stretch-55). False for each other step.
pub(super) fn reopen_empty_selection(recipe: &mut SketchToolRecipe) -> bool {
    let is_empty = recipe.entities.is_empty() && recipe.points.is_empty();
    let reopens = recipe.kind == SketchToolKind::Stretch && is_empty && is_on(recipe, BASE_POINT);
    if reopens {
        switch(recipe, BASE_POINT, false);
    }
    reopens
}

/// The function that gives a switch of only this tool its state.
pub(super) fn own_switch(
    kind: SketchToolKind,
    id: &str,
) -> Option<fn(&mut SketchToolRecipe, &str, bool)> {
    match () {
        () if block_stage::has_switch(kind, id) => Some(block_stage::switch),
        () if pattern_stage::has_switch(kind, id) => Some(pattern_stage::switch),
        () if offset_stage::has_switch(kind, id) => Some(switch),
        () if auto_dimension_tool::has_switch(kind, id) => Some(auto_dimension_tool::switch),
        () if has_switch(kind, id) || equation_shape::has_switch(kind, id) => Some(switch),
        () => None,
    }
}

/// The next click is the base point or the center, also when it is on a curve.
pub(super) fn selection_ended(recipe: &SketchToolRecipe) -> bool {
    offset_stage::takes_position(recipe) || (is_staged(recipe.kind) && !takes_geometry(recipe))
}

/// Add a picked entity. The tools with these steps take each curve one time, and with the optimization the
/// first one ends the selection.
pub(super) fn add_entity(recipe: &mut SketchToolRecipe, picked: &str) {
    if recipe.kind == SketchToolKind::Offset {
        return offset_stage::add_source(recipe, picked);
    }
    if !is_staged(recipe.kind) {
        recipe.entities.push(picked.into());
        return;
    }
    let curve = |pick: &str| pick.split('@').next().map(str::to_owned);
    let mut taken = recipe.entities.iter();
    if !taken.any(|entity| curve(entity) == curve(picked)) {
        recipe.entities.push(picked.into());
    }
    if is_on(recipe, OPTIMIZE) {
        switch(recipe, BASE_POINT, true);
    }
}

/// A pick that is removed after the last point is a curve, thus the selection is open again.
pub(super) fn undo_selection_end(recipe: &mut SketchToolRecipe) {
    if recipe.points.is_empty() {
        switch(recipe, BASE_POINT, false);
    }
    // The answer was about the center that goes now.
    let kept = BASE_POLICIES.map(|(_, base)| base);
    for answer in [BREAK, KEEP, RELAX, HOLD].into_iter().chain(kept) {
        recipe.fields.remove(answer);
    }
}

/// The tool keeps its base point or its axis for the next copies.
/// Stretch needs its base point again when a relation holds the end point (stretch-14).
pub(super) fn keeps_point(kind: SketchToolKind) -> bool {
    use SketchToolKind as K;
    matches!(kind, K::Copy | K::CircularPattern | K::Stretch)
}

/// Rotate or Scale has its center, and only the angle or the factor can change.
pub(super) fn has_center(recipe: &SketchToolRecipe) -> bool {
    takes_value(recipe.kind) && !recipe.points.is_empty()
}

/// The user looks at the value after the center of Rotate or Scale. A value of the command line that
/// came before the center (`is_typed`) needs no more input. A value from the menu of the field stays
/// in the panel until Apply (scale-18). True when the tool now waits for the value.
pub(super) fn waits_for_angle(recipe: &mut SketchToolRecipe, is_typed: bool) -> bool {
    let is_empty = recipe.text(ANGLE).is_empty();
    let waits = has_center(recipe) && (is_empty || !is_typed);
    if waits && is_empty {
        recipe.fields.insert(ANGLE.into(), "0".into());
    }
    waits
}

/// The text of the status bar for the next pick.
pub(super) fn staged_prompt(recipe: &SketchToolRecipe) -> &'static str {
    let turns = recipe.kind == SketchToolKind::Rotate;
    match (takes_geometry(recipe), recipe.entities.len()) {
        (true, 0) => first_prompt(recipe.kind),
        (true, _) if turns => "Select more geometry, or specify the rotation center",
        (true, _) => "Select more geometry, or specify the base point",
        (false, _) => position_prompt(recipe.kind, !recipe.points.is_empty()),
    }
}

fn first_prompt(kind: SketchToolKind) -> &'static str {
    match kind {
        SketchToolKind::Copy => "Select sketch geometry to copy",
        SketchToolKind::Rotate => "Select sketch geometry to rotate",
        SketchToolKind::Scale => "Select sketch geometry to scale",
        _ => "Select sketch geometry to stretch",
    }
}

fn position_prompt(kind: SketchToolKind, has_point: bool) -> &'static str {
    match (kind, has_point) {
        (SketchToolKind::Rotate, false) => "Specify the rotation center",
        (SketchToolKind::Rotate, true) => "Specify the rotation angle",
        (_, false) => "Specify the base point",
        (SketchToolKind::Scale, true) => "Specify the scale factor",
        (SketchToolKind::Copy, true) => "Specify the destination",
        (_, true) => "Specify the endpoint",
    }
}

/// The button and the switches below the selection.
pub(super) fn staged_controls(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    let switch = |id, label| toggle(id, label, is_on(recipe, id));
    let first = match recipe.kind {
        SketchToolKind::Copy => switch(CLIPBOARD, "Clipboard"),
        _ => toggle("copy", "Copy", recipe.copy),
    };
    let precise = switch(PRECISE, "Precise Input");
    let optimize = switch(OPTIMIZE, "Optimize for Single Selection");
    vec![point_button(recipe), first, precise, optimize]
}

fn point_button(recipe: &SketchToolRecipe) -> PanelControlSpec {
    let label = match recipe.kind {
        SketchToolKind::Rotate => "Center Point",
        _ => "Base Point",
    };
    PanelControlSpec::Button {
        id: BASE_POINT.into(),
        label: label.into(),
        enabled: takes_geometry(recipe)
            && (recipe.kind == SketchToolKind::Stretch || !recipe.entities.is_empty()),
    }
}

/// The end of the panel: the policies, and the buttons that this step can use. Each click of Copy
/// makes a copy and each stretch ends with a click, thus only Rotate and Scale have something to
/// apply.
pub(super) fn finish_staged_panel(recipe: &SketchToolRecipe, spec: &mut PropertyPanelSpec) {
    if !is_staged(recipe.kind) {
        return;
    }
    let has_angle = has_center(recipe);
    spec.actions.can_ok = false;
    spec.actions.can_apply = has_angle;
    spec.actions.cancel_label = "Done";
    if takes_value(recipe.kind) {
        spec.set_enabled(ANGLE, has_angle);
    }
    if changes_geometry(recipe.kind) {
        finish_change_panel(recipe.kind, spec);
    }
}

fn finish_change_panel(kind: SketchToolKind, spec: &mut PropertyPanelSpec) {
    let policies = take_policies(spec);
    let dimension = match kind {
        SketchToolKind::Rotate => Dimension::Angle,
        _ => Dimension::Unitless,
    };
    if let Some(inputs) = spec.sections.first_mut() {
        let controls = inputs.controls.iter_mut();
        controls.for_each(|control| as_quantity(control, dimension));
    }
    spec.sections.push(PanelSection {
        id: "policies".into(),
        title: "Constraint Policies".into(),
        collapsed: true,
        controls: policies,
    });
}

fn take_policies(spec: &mut PropertyPanelSpec) -> Vec<PanelControlSpec> {
    let Some(inputs) = spec.sections.first_mut() else {
        return Vec::new();
    };
    let controls = std::mem::take(&mut inputs.controls).into_iter();
    let (policies, others) = controls.partition(|control| POLICIES.contains(&control.id()));
    inputs.controls = others;
    policies
}

/// The value is always a quantity, because its menu is available also before the center (rotate-12,
/// scale-17).
fn as_quantity(control: &mut PanelControlSpec, dimension: Dimension) {
    if let PanelControlSpec::TextInput {
        id, label, value, ..
    } = control
        && id == ANGLE
    {
        *control = PanelControlSpec::QuantityInput {
            id: std::mem::take(id),
            label: std::mem::take(label),
            dimension,
            expression: std::mem::take(value),
            parameter_menu: true,
        };
    }
}

#[cfg(test)]
#[path = "transform_stage_tests.rs"]
mod tests;

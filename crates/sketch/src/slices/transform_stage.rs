// SPDX-License-Identifier: GPL-2.0-only
//! The steps that Copy and Rotate share (#4430): the geometry, then the base point or the center,
//! then the end point or the angle.

use super::{
    SketchToolKind, auto_dimension_tool, block_stage, equation_shape, fillet_memory::OWN_RADIUS,
    offset_stage, pattern_stage, tool_panel::toggle, tool_recipe::SketchToolRecipe,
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
const ON: &str = "on";
/// The angle of Rotate, which the tool asks for after the center.
pub(super) const ANGLE: &str = "primary";
const POLICIES: [&str; 2] = ["dimensions", "relations"];

/// True for a tool with these steps.
pub(super) fn is_staged(kind: SketchToolKind) -> bool {
    matches!(kind, SketchToolKind::Copy | SketchToolKind::Rotate)
}

/// The tool takes curves; after this step, each click is a position.
pub(super) fn takes_geometry(recipe: &SketchToolRecipe) -> bool {
    is_staged(recipe.kind) && recipe.points.is_empty() && !is_on(recipe, BASE_POINT)
}

pub(super) fn is_on(recipe: &SketchToolRecipe, id: &str) -> bool {
    recipe.text(id) == ON
}

/// The tool has a switch or a button with this name.
pub(super) fn has_switch(kind: SketchToolKind, id: &str) -> bool {
    let is_shared = matches!(id, OPTIMIZE | PRECISE | BASE_POINT);
    let is_own = match kind {
        SketchToolKind::Copy => id == CLIPBOARD,
        SketchToolKind::Rotate => matches!(id, BREAK | KEEP),
        SketchToolKind::Fillet => id == OWN_RADIUS,
        _ => false,
    };
    is_own || (is_staged(kind) && is_shared)
}

/// Give a switch its state. The selection of the geometry cannot end before it has an item.
pub(super) fn switch(recipe: &mut SketchToolRecipe, id: &str, on: bool) {
    if on && id == BASE_POINT && recipe.entities.is_empty() {
        return;
    }
    let state = if on { ON } else { "" };
    recipe.fields.insert(id.into(), state.into());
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

/// Add a picked entity. Copy and Rotate take each curve one time, and with the optimization the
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
    for answer in [BREAK, KEEP] {
        recipe.fields.remove(answer);
    }
}

/// The tool keeps its base point or its axis for the next copies.
pub(super) fn is_copy_or_pattern(kind: SketchToolKind) -> bool {
    matches!(kind, SketchToolKind::Copy | SketchToolKind::CircularPattern)
}

/// Rotate has its center, and only the angle can change.
pub(super) fn has_center(recipe: &SketchToolRecipe) -> bool {
    recipe.kind == SketchToolKind::Rotate && !recipe.points.is_empty()
}

/// The user looks at the angle after the center of Rotate. An angle that came before the center
/// needs no more input. True when the tool now waits for the angle.
pub(super) fn waits_for_angle(recipe: &mut SketchToolRecipe) -> bool {
    let waits = has_center(recipe) && recipe.text(ANGLE).is_empty();
    if waits {
        recipe.fields.insert(ANGLE.into(), "0".into());
    }
    waits
}

/// The text of the status bar for the next pick.
pub(super) fn staged_prompt(recipe: &SketchToolRecipe) -> &'static str {
    let copies = recipe.kind == SketchToolKind::Copy;
    match (takes_geometry(recipe), recipe.entities.len(), copies) {
        (true, 0, true) => "Select sketch geometry to copy",
        (true, 0, false) => "Select sketch geometry to rotate",
        (true, _, true) => "Select more geometry, or specify the base point",
        (true, _, false) => "Select more geometry, or specify the rotation center",
        (false, ..) => position_prompt(copies, !recipe.points.is_empty()),
    }
}

fn position_prompt(copies: bool, has_point: bool) -> &'static str {
    match (copies, has_point) {
        (true, false) => "Specify the base point",
        (true, true) => "Specify the destination",
        (false, false) => "Specify the rotation center",
        (false, true) => "Specify the rotation angle",
    }
}

/// The button and the switches below the selection.
pub(super) fn staged_controls(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    let is_copy = recipe.kind == SketchToolKind::Copy;
    let switch = |id, label| toggle(id, label, is_on(recipe, id));
    let first = match is_copy {
        true => switch(CLIPBOARD, "Clipboard"),
        false => toggle("copy", "Copy", recipe.copy),
    };
    let precise = switch(PRECISE, "Precise Input");
    let optimize = switch(OPTIMIZE, "Optimize for Single Selection");
    vec![point_button(recipe), first, precise, optimize]
}

fn point_button(recipe: &SketchToolRecipe) -> PanelControlSpec {
    let label = match recipe.kind {
        SketchToolKind::Copy => "Base Point",
        _ => "Center Point",
    };
    PanelControlSpec::Button {
        id: BASE_POINT.into(),
        label: label.into(),
        enabled: takes_geometry(recipe) && !recipe.entities.is_empty(),
    }
}

/// The end of the panel: the policies, and the buttons that this step can use. Each click of Copy
/// makes a copy, thus only Rotate has something to apply.
pub(super) fn finish_staged_panel(recipe: &SketchToolRecipe, spec: &mut PropertyPanelSpec) {
    if !is_staged(recipe.kind) {
        return;
    }
    let has_angle = has_center(recipe);
    spec.actions.can_ok = false;
    spec.actions.can_apply = has_angle;
    spec.actions.cancel_label = "Done";
    if recipe.kind == SketchToolKind::Rotate {
        finish_rotate_panel(spec, has_angle);
    }
}

fn finish_rotate_panel(spec: &mut PropertyPanelSpec, has_angle: bool) {
    spec.set_enabled(ANGLE, has_angle);
    let policies = take_policies(spec);
    if let Some(inputs) = spec.sections.first_mut() {
        inputs.controls.iter_mut().for_each(as_quantity);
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

/// The angle is always a quantity, because its menu is available also before the center (rotate-12).
fn as_quantity(control: &mut PanelControlSpec) {
    if let PanelControlSpec::TextInput {
        id, label, value, ..
    } = control
        && id == ANGLE
    {
        *control = PanelControlSpec::QuantityInput {
            id: std::mem::take(id),
            label: std::mem::take(label),
            dimension: Dimension::Angle,
            expression: std::mem::take(value),
            parameter_menu: true,
        };
    }
}

#[cfg(test)]
#[path = "transform_stage_tests.rs"]
mod tests;

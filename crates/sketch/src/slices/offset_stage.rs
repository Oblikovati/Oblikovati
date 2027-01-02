// SPDX-License-Identifier: GPL-2.0-only
//! The steps of the tool Offset (#4430): the source curves, then the position of the result or a
//! typed distance. The two switches are in the menu of the right mouse button and in the panel.

use super::{
    SketchToolKind,
    tool_panel::toggle,
    tool_recipe::SketchToolRecipe,
    transform_stage::{is_on, switch as set},
};
use oblikovati_command_core::PanelControlSpec;

/// One click takes the full connected chain.
pub(super) const LOOP_SELECT: &str = "loop_select";
/// The result keeps its distance and its direction from the source.
pub(super) const CONSTRAIN: &str = "constrain_offset";
/// The source is complete, and the next click is the position.
const POSITION: &str = "offset_position";
pub(super) const DISTANCE: &str = "primary";

/// A new Offset takes loops and constrains them, until the user changes a switch.
pub(super) fn first_offset_switches(kind: SketchToolKind) -> Vec<(String, String)> {
    if kind != SketchToolKind::Offset {
        return Vec::new();
    }
    [LOOP_SELECT, CONSTRAIN]
        .map(|id| (id.to_owned(), "on".to_owned()))
        .into()
}

pub(super) fn has_switch(kind: SketchToolKind, id: &str) -> bool {
    kind == SketchToolKind::Offset && matches!(id, LOOP_SELECT | CONSTRAIN)
}

/// Offset waits for its source curves.
pub(super) fn takes_source(recipe: &SketchToolRecipe) -> bool {
    recipe.kind == SketchToolKind::Offset && !is_on(recipe, POSITION)
}

/// Offset has its source, and the next click is the position of the result.
pub(super) fn takes_position(recipe: &SketchToolRecipe) -> bool {
    recipe.kind == SketchToolKind::Offset && is_on(recipe, POSITION)
}

/// Add a source curve. With Loop Select, one curve is the full source.
pub(super) fn add_source(recipe: &mut SketchToolRecipe, picked: &str) {
    recipe.entities.push(picked.into());
    if is_on(recipe, LOOP_SELECT) {
        set(recipe, POSITION, true);
    }
}

/// Continue: go to the position when there is a source. A distance that the user typed before is
/// enough to finish, thus false then.
pub(super) fn ends_source(recipe: &mut SketchToolRecipe) -> bool {
    let ends =
        takes_source(recipe) && !recipe.entities.is_empty() && recipe.text(DISTANCE).is_empty();
    if ends {
        set(recipe, POSITION, true);
    }
    ends
}

/// The source is open again after the user removes a pick.
pub(super) fn reopen_source(recipe: &mut SketchToolRecipe) {
    if recipe.kind == SketchToolKind::Offset {
        set(recipe, POSITION, false);
    }
}

/// The text of the status bar for the next pick; `None` for each other tool.
pub(super) fn offset_prompt(recipe: &SketchToolRecipe) -> Option<&'static str> {
    if takes_position(recipe) {
        return Some("Select the offset position, or enter the distance");
    }
    let has_curve = takes_source(recipe) && !recipe.entities.is_empty();
    has_curve.then_some("Select more connected curves, or Continue to the offset position")
}

pub(super) fn offset_switches(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    if recipe.kind != SketchToolKind::Offset {
        return Vec::new();
    }
    [
        (LOOP_SELECT, "Loop Select"),
        (CONSTRAIN, "Constrain Offset"),
    ]
    .map(|(id, label)| toggle(id, label, is_on(recipe, id)))
    .into()
}

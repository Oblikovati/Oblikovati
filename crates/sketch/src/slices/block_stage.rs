// SPDX-License-Identifier: GPL-2.0-only
//! Create Block (#4430): its picks are geometry, or the insertion point after the user asks for it.

use super::{
    SketchToolKind, SketchToolSlice, tool_panel::toggle, tool_recipe::SketchToolRecipe,
    transform_stage::is_on,
};
use crate::document_sketch::{BlockGrouping, DocumentSketchId, DocumentSketches};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{DomainError, RecipeIdAllocator};
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

/// The next click selects geometry.
const GEOMETRY: &str = "select_geometry";
/// The next click gives the insertion point.
const INSERTION: &str = "insert_point";
const VISIBILITY: &str = "insertion_visibility";
/// The field with the name of the block.
pub(super) const NAME: &str = "text";
pub(super) const DESCRIPTION: &str = "description";

/// The tool has a switch with this name.
pub(super) fn has_switch(kind: SketchToolKind, id: &str) -> bool {
    kind == SketchToolKind::CreateBlock && [GEOMETRY, INSERTION, VISIBILITY].contains(&id)
}

/// Geometry and Insert Point exclude each other, thus a click on the active one has no effect.
pub(super) fn switch(recipe: &mut SketchToolRecipe, id: &str, on: bool) {
    let (field, on) = match id {
        GEOMETRY => (INSERTION, false),
        INSERTION => (INSERTION, true),
        other => (other, on),
    };
    let state = if on { "on" } else { "" };
    recipe.fields.insert(field.into(), state.into());
}

/// The next click gives the insertion point, also when it is on a curve.
pub(super) fn takes_insertion(recipe: &SketchToolRecipe) -> bool {
    recipe.kind == SketchToolKind::CreateBlock && is_on(recipe, INSERTION)
}

/// Take the insertion point in place of the old one. Then the clicks select geometry again.
pub(super) fn set_insertion(recipe: &mut SketchToolRecipe, point: String) {
    recipe.points = vec![point];
    switch(recipe, GEOMETRY, true);
}

/// A second click on a curve leaves it out, because these tools take any number of curves.
pub(super) fn toggles_picks(kind: SketchToolKind) -> bool {
    matches!(
        kind,
        SketchToolKind::CreateBlock | SketchToolKind::AutoDimension | SketchToolKind::CloseLoop
    )
}

/// Take a curve, or leave out one that the user selected before.
pub(super) fn toggle_geometry(recipe: &mut SketchToolRecipe, picked: &str) {
    let entity = |pick: &str| pick.split('@').next().map(str::to_owned);
    let before = recipe.entities.len();
    recipe.entities.retain(|it| entity(it) != entity(picked));
    if recipe.entities.len() == before {
        recipe.entities.push(picked.into());
    }
}

/// The switches between the list of the geometry and the name.
pub(super) fn pick_switches(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    let waits = is_on(recipe, INSERTION);
    vec![
        toggle(GEOMETRY, "Select", !waits),
        toggle(INSERTION, "Insert Point", waits),
        toggle(VISIBILITY, "Visibility", is_on(recipe, VISIBILITY)),
    ]
}

/// A block needs geometry.
pub(super) fn finish_block_panel(recipe: &SketchToolRecipe, spec: &mut PropertyPanelSpec) {
    if recipe.kind == SketchToolKind::CreateBlock {
        spec.actions.can_ok = !recipe.entities.is_empty();
        spec.actions.can_apply = spec.actions.can_ok;
    }
}

impl SketchToolSlice {
    /// The field of Create Block with the name of the block.
    pub const BLOCK_NAME_FIELD: &'static str = NAME;

    /// The name that Create Block proposes for the next block.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketches, SketchToolSlice};
    /// let sketches = DocumentSketches::default();
    /// assert_eq!(SketchToolSlice::proposed_block_name(&sketches), "Block1");
    /// ```
    pub fn proposed_block_name(sketches: &DocumentSketches) -> String {
        sketches.next_block_name()
    }

    /// Group the geometry that the user gave to Create Block; returns the new instance.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketchId, DocumentSketches, SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let mut sketches = DocumentSketches::default();
    /// let refused = SketchToolSlice::new(SketchToolKind::CreateBlock).group_block(
    ///     &Default::default(),
    ///     (&mut sketches, DocumentSketchId(1)),
    ///     &sheet,
    ///     &mut Default::default(),
    /// );
    /// assert!(refused.is_err());
    /// ```
    pub fn group_block(
        &self,
        values: &BTreeMap<String, PanelValue>,
        (sketches, sketch): (&mut DocumentSketches, DocumentSketchId),
        parameters: &ParameterSheet,
        ids: &mut RecipeIdAllocator,
    ) -> Result<u64, DomainError> {
        let refused = crate::sketch::SketchError::into_domain_error;
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let geometry = sketches.get(sketch).map_err(refused)?.geometry();
        let points = recipe.resolve_points(geometry, parameters)?;
        let entities = recipe.resolve_entities(parameters)?.into_iter();
        let mut block = grouping_of(&recipe);
        block.insertion_point = points.first().map_or([0.0; 2], |point| point.at);
        block.entities = entities.map(|entity| entity.id).collect();
        let made = sketches.group_into_block(sketch, &block, ids);
        made.map(|instance| instance.0).map_err(refused)
    }
}

/// The name, the description and the mark, without the geometry.
fn grouping_of(recipe: &SketchToolRecipe) -> BlockGrouping {
    BlockGrouping {
        name: recipe.text(NAME).into(),
        description: recipe.text(DESCRIPTION).into(),
        insertion_point_visible: is_on(recipe, VISIBILITY),
        ..BlockGrouping::default()
    }
}

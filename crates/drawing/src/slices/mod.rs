// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive Drawing `FeatureSlice` / `CommandSlice` registry and `drawing.*` wire entrypoint.

mod spec;
mod spec_table;
mod tool;
mod wire;
mod wire_annotations_ext;
mod wire_derived_views;
mod wire_dimensions;
mod wire_dimensions_fmt;
mod wire_sheets;
mod wire_views_ext;

pub use wire::DRAWING_COMMAND_METHODS;

use crate::{
    model::{DrawingDocument, DrawingRecipe},
    projection::{DrawingProjectionService, ProjectedDrawingView},
};
use oblikovati_command_core::{
    BindableOperation, CommandBarGrammar, CommandDescriptor, CommandSlice, FeatureSlice,
    InteractiveTool, PropertyPanelSpec, RecipeCodec, Surface, ToolLaunchMode, WireEndpoint,
};
use oblikovati_foundation::{DomainError, FeatureId};
use oblikovati_part::EvaluatedPart;
use spec::{build_bindings, build_descriptor, build_grammar, build_panel, drawing_recipe_codec};
use spec_table::spec_for;
use std::collections::BTreeMap;
use tool::DrawingInteractiveTool;

/// Exhaustive enumeration of Drawing Bounded-Context vertical command slices.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DrawingCommandKind {
    BaseView,
    ProjectedView,
    SectionView,
    DetailView,
    AddSheet,
    SetModelReference,
    AddNote,
    AddCenterline,
    SetStandard,
}

impl DrawingCommandKind {
    /// Complete ordered list of every Drawing command slice.
    pub const ALL: &'static [Self] = &[
        Self::BaseView,
        Self::ProjectedView,
        Self::SectionView,
        Self::DetailView,
        Self::AddSheet,
        Self::SetModelReference,
        Self::AddNote,
        Self::AddCenterline,
        Self::SetStandard,
    ];

    /// Return the canonical command identifier for this drawing command slice.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::DrawingCommandKind;
    /// assert_eq!(DrawingCommandKind::BaseView.command_id(), "Drawing.BaseView");
    /// ```
    pub const fn command_id(self) -> &'static str {
        spec_for(self).meta.command_id
    }
}

/// Complete vertical `CommandSlice` + `FeatureSlice` for one [`DrawingCommandKind`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DrawingCommandSlice {
    kind: DrawingCommandKind,
}

impl DrawingCommandSlice {
    /// Construct a vertical slice wrapper for `kind`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandKind, DrawingCommandSlice};
    /// let _slice = DrawingCommandSlice::new(DrawingCommandKind::BaseView);
    /// ```
    pub const fn new(kind: DrawingCommandKind) -> Self {
        Self { kind }
    }

    /// Return all registered drawing command slices in canonical order.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::DrawingCommandSlice;
    /// assert!(!DrawingCommandSlice::all().is_empty());
    /// ```
    pub fn all() -> Vec<Self> {
        DrawingCommandKind::ALL
            .iter()
            .copied()
            .map(Self::new)
            .collect()
    }

    /// Dispatch any canonical `drawing.*` wire request against a live [`DrawingDocument`].
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// fn run(doc: &mut DrawingDocument) {
    ///     let _ = DrawingCommandSlice::dispatch_wire(doc, None, "drawing.listSheets", "{}");
    /// }
    /// ```
    pub fn dispatch_wire(
        doc: &mut DrawingDocument,
        source_part: Option<&EvaluatedPart>,
        method: &str,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire::dispatch_wire(doc, source_part, method, request_json)
    }

    /// Dispatch a read-only `drawing.*` wire query without mutating the document.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// fn query(doc: &DrawingDocument) {
    ///     let _ = DrawingCommandSlice::dispatch_query(doc, None, "drawing.listSheets", "{}");
    /// }
    /// ```
    pub fn dispatch_query(
        doc: &DrawingDocument,
        source_part: Option<&EvaluatedPart>,
        method: &str,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire::dispatch_query(doc, source_part, method, request_json)
    }
}

impl CommandSlice for DrawingCommandSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        Surface::Provided(build_descriptor(spec_for(self.kind)))
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(build_bindings(spec_for(self.kind)))
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        Surface::Provided(build_grammar(spec_for(self.kind)))
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(build_panel(
            spec_for(self.kind),
            ToolLaunchMode::Create,
            &BTreeMap::new(),
        ))
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(DrawingInteractiveTool::new(
            spec_for(self.kind),
            mode,
        )))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        Surface::Provided(spec_for(self.kind).meta.wire_endpoints.to_vec())
    }
}

impl FeatureSlice for DrawingCommandSlice {
    type Recipe = DrawingRecipe;
    type EvalContext<'a> = (&'a DrawingDocument, &'a EvaluatedPart);
    type EvalOutput = Vec<ProjectedDrawingView>;

    fn codec(&self) -> Surface<RecipeCodec<Self::Recipe>> {
        Surface::Provided(drawing_recipe_codec())
    }

    fn evaluate(
        &self,
        _feature_id: FeatureId,
        recipe: &Self::Recipe,
        ctx: &mut Self::EvalContext<'_>,
    ) -> Surface<Result<Self::EvalOutput, DomainError>> {
        Surface::Provided(evaluate_drawing_slice(recipe, ctx.1))
    }
}

fn evaluate_drawing_slice(
    recipe: &DrawingRecipe,
    part: &EvaluatedPart,
) -> Result<Vec<ProjectedDrawingView>, DomainError> {
    let doc =
        DrawingDocument::from_recipe(recipe.clone()).map_err(|e| DomainError::Validation {
            subject: "drawing.evaluate".into(),
            expected: e.to_string(),
        })?;
    let active = &doc.sheets()[doc.active_sheet()];
    active
        .views
        .iter()
        .map(|view| DrawingProjectionService::project_part(view, part))
        .collect()
}

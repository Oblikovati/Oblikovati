// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive Drawing `FeatureSlice` / `CommandSlice` registry and `drawing.*` wire entrypoint.

mod followed_dimensions;
#[cfg(test)]
mod followed_dimensions_tests;
mod panel_commit;
mod sheet_drawing;
mod sheet_model;
mod spec;
mod spec_table;
mod spec_table_annotations;
mod spec_table_views;
mod spec_view_fields;
mod tool;
mod wire;
mod wire_annotations_ext;
mod wire_annotations_markup;
mod wire_derived_views;
mod wire_dimensions;
mod wire_dimensions_ext;
#[cfg(test)]
mod wire_dimensions_ext_tests;
mod wire_dimensions_fmt;
mod wire_dxf;
#[cfg(test)]
mod wire_dxf_tests;
mod wire_radial_dimensions;
mod wire_sheet_formats;
mod wire_sheets;
mod wire_view_geom;
#[cfg(test)]
mod wire_view_geom_tests;
mod wire_views_ext;

pub use sheet_model::DrawingSheetModel;
pub use wire::DRAWING_COMMAND_METHODS;

use crate::{
    model::{DrawingDocument, DrawingRecipe},
    projection::{DrawingProjectionService, ProjectedDrawingView},
};
use oblikovati_command_core::{
    BindableOperation, CommandBarGrammar, CommandDescriptor, CommandSlice, FeatureSlice,
    InteractiveTool, PropertyPanelSpec, RecipeCodec, Surface, ToolLaunchMode, WireEndpoint,
};
use oblikovati_foundation::{DomainError, FeatureId, SheetScene};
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
    AuxiliaryView,
    BreakView,
    BreakOutView,
    SliceView,
    OverlayView,
    AddSheet,
    SetModelReference,
    AddNote,
    AddCenterline,
    SetStandard,
    LeaderText,
    GeneralTable,
    GeneralDimension,
}

impl DrawingCommandKind {
    /// Complete ordered list of every Drawing command slice.
    pub const ALL: &'static [Self] = &[
        Self::BaseView,
        Self::ProjectedView,
        Self::SectionView,
        Self::DetailView,
        Self::AuxiliaryView,
        Self::BreakView,
        Self::BreakOutView,
        Self::SliceView,
        Self::OverlayView,
        Self::AddSheet,
        Self::SetModelReference,
        Self::AddNote,
        Self::AddCenterline,
        Self::SetStandard,
        Self::LeaderText,
        Self::GeneralTable,
        Self::GeneralDimension,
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

    /// Resolve a canonical command identifier back into its [`DrawingCommandKind`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::DrawingCommandKind;
    /// assert_eq!(
    ///     DrawingCommandKind::from_command_id("Drawing.AuxiliaryView"),
    ///     Some(DrawingCommandKind::AuxiliaryView)
    /// );
    /// ```
    pub fn from_command_id(command_id: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|kind| kind.command_id() == command_id)
    }

    /// Return the interactive status-bar prompt for this drawing command slice.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::DrawingCommandKind;
    /// assert!(!DrawingCommandKind::BaseView.prompt().is_empty());
    /// ```
    pub const fn prompt(self) -> &'static str {
        spec_for(self).meta.prompt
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

    /// Resolve a drawing command slice by canonical command identifier (e.g. `"Drawing.BaseView"`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::DrawingCommandSlice;
    /// assert!(DrawingCommandSlice::from_command_id("Drawing.BreakView").is_some());
    /// ```
    pub fn from_command_id(command_id: &str) -> Option<Self> {
        DrawingCommandKind::from_command_id(command_id).map(Self::new)
    }

    /// Build the [`PropertyPanelSpec`] for this drawing command in `Create` or `Edit` launch mode.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_drawing::{DrawingCommandKind, DrawingCommandSlice};
    /// let spec = DrawingCommandSlice::new(DrawingCommandKind::BaseView)
    ///     .panel_spec(ToolLaunchMode::Create);
    /// assert_eq!(spec.command_id, "Drawing.BaseView");
    /// ```
    pub fn panel_spec(&self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        build_panel(spec_for(self.kind), mode, &BTreeMap::new())
    }

    /// Resolve a drawing command identifier directly into its [`PropertyPanelSpec`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_drawing::DrawingCommandSlice;
    /// let spec = DrawingCommandSlice::panel_spec_for_command(
    ///     "Drawing.OverlayView",
    ///     ToolLaunchMode::Create,
    /// );
    /// assert!(spec.is_some());
    /// ```
    pub fn panel_spec_for_command(
        command_id: &str,
        mode: ToolLaunchMode,
    ) -> Option<PropertyPanelSpec> {
        Self::from_command_id(command_id).map(|slice| slice.panel_spec(mode))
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
        wire::dispatch_wire(doc, source_part, &[], method, request_json)
    }

    /// Dispatch a `drawing.*` wire request with source-part retrievable parameters `(name, value_mm)`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// fn run(doc: &mut DrawingDocument) {
    ///     let params = vec![("d0".to_owned(), oblikovati_foundation::Quantity { value: 4.0, dimension: oblikovati_foundation::Dimension::Length })];
    ///     let _ = DrawingCommandSlice::dispatch_wire_with_params(
    ///         doc, None, &params, "drawingDimensions.retrieve", r#"{"viewName":"Front"}"#,
    ///     );
    /// }
    /// ```
    pub fn dispatch_wire_with_params(
        doc: &mut DrawingDocument,
        source_part: Option<&EvaluatedPart>,
        source_params: &[(String, oblikovati_foundation::Quantity)],
        method: &str,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire::dispatch_wire(doc, source_part, source_params, method, request_json)
    }

    /// Put the item of a finished panel on the active sheet. `source` is the text of the file
    /// that the panel names. The reply tells the user what changed.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandSlice, Surface, ToolLaunchMode, ToolPick};
    /// use oblikovati_drawing::{DrawingCommandKind, DrawingCommandSlice, DrawingDocument};
    /// let slice = DrawingCommandSlice::new(DrawingCommandKind::GeneralTable);
    /// let Surface::Provided(mut tool) = slice.start_tool(ToolLaunchMode::Create) else { return };
    /// tool.on_viewport_pick(ToolPick::Point2D([80.0, 220.0]));
    /// let mut drawing = DrawingDocument::new();
    /// DrawingCommandSlice::commit_panel(&mut drawing, tool.as_ref(), None).unwrap();
    /// assert_eq!(drawing.sheets()[0].annotations.len(), 1);
    /// ```
    pub fn commit_panel(
        doc: &mut DrawingDocument,
        tool: &dyn InteractiveTool,
        source: Option<&str>,
    ) -> Result<String, DomainError> {
        panel_commit::commit_panel(doc, tool, source)
    }

    /// The panel of a dimension of the active sheet, with the values that the dimension has now.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let missing = DrawingCommandSlice::dimension_tool(&DrawingDocument::new(), "DIM1");
    /// assert!(missing.is_err());
    /// ```
    pub fn dimension_tool(
        doc: &DrawingDocument,
        name: &str,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::dimension_tool(doc, name)
    }

    /// The panel of a view of the drawing, with the values that the view has now. `ordinal` is the
    /// one-based position of the view, counted through all sheets.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// assert!(DrawingCommandSlice::view_tool(&DrawingDocument::new(), 1).is_err());
    /// ```
    pub fn view_tool(
        doc: &DrawingDocument,
        ordinal: u64,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::view_tool(doc, ordinal)
    }

    /// The panel of the table at a point of the active sheet, or `None` where the sheet has no
    /// table.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let tool = DrawingCommandSlice::table_tool_at(&DrawingDocument::new(), [10.0, 10.0]);
    /// assert!(tool.unwrap().is_none(), "a new sheet has no table");
    /// ```
    pub fn table_tool_at(
        doc: &DrawingDocument,
        point_mm: [f64; 2],
    ) -> Result<Option<Box<dyn InteractiveTool>>, DomainError> {
        let tables = doc.general_tables_on_sheet(doc.active_sheet());
        let found = sheet_drawing::table_at(&tables, point_mm);
        found
            .map(|index| panel_commit::table_tool(doc, index))
            .transpose()
    }

    /// The panel of a sheet, with the values that the sheet has now. `ordinal` is the one-based
    /// position of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let tool = DrawingCommandSlice::sheet_tool(&DrawingDocument::new(), 1).unwrap();
    /// assert_eq!(tool.command_id(), "Drawing.AddSheet");
    /// ```
    pub fn sheet_tool(
        doc: &DrawingDocument,
        ordinal: u64,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::sheet_tool(doc, ordinal)
    }

    /// All that the active sheet shows now, in sheet millimetres.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument, DrawingSheetModel};
    /// let model = DrawingSheetModel::default();
    /// let scene = DrawingCommandSlice::sheet_scene(&DrawingDocument::new(), &model).unwrap();
    /// assert_eq!(scene.size_mm, [420.0, 297.0]);
    /// ```
    pub fn sheet_scene(
        doc: &DrawingDocument,
        model: &DrawingSheetModel<'_>,
    ) -> Result<SheetScene, DomainError> {
        sheet_drawing::sheet_scene(doc, model)
    }

    /// Answer `drawing.exportDXF`: write the active sheet, as the display shows it, to a file.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument, DrawingSheetModel};
    /// let (drawing, model) = (DrawingDocument::new(), DrawingSheetModel::default());
    /// let refused = DrawingCommandSlice::export_dxf(&drawing, &model, r#"{"path": ""}"#);
    /// assert!(refused.is_err());
    /// ```
    pub fn export_dxf(
        doc: &DrawingDocument,
        model: &DrawingSheetModel<'_>,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire_sheet_formats::export_dxf(doc, model, request_json)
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
        wire::dispatch_query(doc, source_part, &[], method, request_json)
    }

    /// Dispatch a read-only `drawing.*` query with typed source-part parameters `(name, Quantity)`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// fn query(doc: &DrawingDocument) {
    ///     let params = vec![("d0".to_owned(), oblikovati_foundation::Quantity { value: 4.0, dimension: oblikovati_foundation::Dimension::Length })];
    ///     let _ = DrawingCommandSlice::dispatch_query_with_params(
    ///         doc, None, &params, "drawingDimensions.listRetrievable", r#"{"viewName":"Front"}"#,
    ///     );
    /// }
    /// ```
    pub fn dispatch_query_with_params(
        doc: &DrawingDocument,
        source_part: Option<&EvaluatedPart>,
        source_params: &[(String, oblikovati_foundation::Quantity)],
        method: &str,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire::dispatch_query(doc, source_part, source_params, method, request_json)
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
        .map(|view| DrawingProjectionService::project_part_on_sheet(&active.views, view, part))
        .collect()
}

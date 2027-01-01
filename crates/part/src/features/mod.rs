// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive vertical `FeatureSlice` registry for every Part feature and Datum constructor.

mod add_registry;
mod arg_edit;
mod arg_schema;
mod bend_part;
mod body_name;
mod body_rows;
mod broken_history;
mod chamfer;
mod circular_pattern;
mod coil;
mod combine;
mod copy_object;
mod datum_refs;
mod decal;
#[cfg(test)]
mod decal_tests;
mod definition_kind;
mod delete_body;
mod delete_face;
#[cfg(test)]
mod derive_component_tests;
#[cfg(test)]
mod derive_plane_tests;
mod direct_edit;
mod draft;
mod emboss;
mod extended_name;
mod extrude;
mod feature_args;
mod field;
mod fillet;
mod finish;
mod fit_mesh_face;
mod hole;
mod imate;
mod kind;
mod linked_args;
mod list_field;
mod loft;
mod mark;
mod mirror;
mod move_body;
mod own_sizes;
#[cfg(test)]
mod own_sizes_tests;
mod panel_edit;
pub(crate) mod panel_input;
mod panel_requests;
mod panel_values;
mod pattern_args;
mod pattern_fields;
mod pattern_occurrences;
mod quantity_check;
mod rectangular_pattern;
mod registry;
mod repair_body;
mod replace_face;
mod revolve;
mod rib;
mod sculpt;
mod selection;
mod shell;
mod shown_fields;
mod simplify;
mod sized_datum;
mod sketch_driven_pattern;
mod slot;
mod source_files;
#[cfg(test)]
mod source_files_tests;
mod spec;
mod split;
mod surfacing_slices;
mod sweep;
mod thicken_offset;
mod thread;
mod tool;
mod ucs;
mod unwrap;
mod wire;
mod wire_body_analysis;
mod wire_body_queries;
pub(crate) mod wire_continuity;
mod wire_continuity_curve;
mod wire_cut_edges;
mod wire_documents;
pub(crate) mod wire_ext;
pub(crate) mod wire_freeform;
pub(crate) mod wire_helpers;
mod wire_index;
mod wire_kinds;
mod wire_lifecycle;
mod wire_measure;
mod wire_perf;
mod wire_plane_ref;
mod wire_sketch_frame;
mod wire_surfacing;
mod wire_surfacing_align;
mod wire_surfacing_boundary_patch;
mod wire_surfacing_curves;
mod wire_surfacing_curves_snap;
mod wire_surfacing_cv;
mod wire_surfacing_deform;
mod wire_surfacing_fill;
mod wire_surfacing_fillets;
mod wire_surfacing_inspect;
mod wire_surfacing_locators;
mod wire_surfacing_mesh;
mod wire_surfacing_network;
mod wire_surfacing_primary;
mod wire_surfacing_refs;
mod wire_surfacing_ruled;
mod wire_surfacing_ruled_sketch;
mod wire_surfacing_selected;
mod wire_surfacing_side;
mod wire_surfacing_studio;
mod wire_surfacing_subd;
mod wire_surfacing_trim;
mod wire_threads_model;
mod work_axis;
mod work_plane;
mod work_point;

#[cfg(test)]
mod add_registry_tests;
#[cfg(test)]
mod arg_schema_tests;
#[cfg(test)]
mod bend_pattern_ucs_tests;
#[cfg(test)]
mod crossed_profile_tests;
#[cfg(test)]
mod dressup_args_tests;
#[cfg(test)]
mod edge_curve_tests;
#[cfg(test)]
mod edit_tests;
#[cfg(test)]
mod emboss_wrap_tests;
#[cfg(test)]
mod export_objects_tests;
#[cfg(test)]
mod extended_name_tests;
#[cfg(test)]
mod extrude_direction_tests;
#[cfg(test)]
mod extrude_ends_tests;
#[cfg(test)]
mod extrude_scope_tests;
#[cfg(test)]
mod extrude_side_tests;
#[cfg(test)]
mod finish_mark_tests;
#[cfg(test)]
mod fit_mesh_face_tests;
#[cfg(test)]
mod imate_simplify_repair_tests;
#[cfg(test)]
mod ipart_author_tests;
#[cfg(test)]
mod item_outline_tests;
#[cfg(test)]
mod item_pick_tests;
#[cfg(test)]
mod linked_args_tests;
#[cfg(test)]
mod live_surface_tests;
#[cfg(test)]
mod mirror_options_tests;
#[cfg(test)]
mod panel_body_tools_tests;
#[cfg(test)]
mod panel_datum_tests;
#[cfg(test)]
mod panel_dressup_tests;
#[cfg(test)]
mod panel_edit_tests;
#[cfg(test)]
mod panel_freeform_face_tests;
#[cfg(test)]
mod panel_freeform_tests;
#[cfg(test)]
mod panel_linked_datum_tests;
#[cfg(test)]
mod panel_lists_tests;
#[cfg(test)]
mod panel_loft_tests;
#[cfg(test)]
mod panel_requests_tests;
#[cfg(test)]
mod panel_surface_between_tests;
#[cfg(test)]
mod panel_surface_curve_tests;
#[cfg(test)]
mod panel_surface_cut_tests;
#[cfg(test)]
mod panel_surface_primary_tests;
#[cfg(test)]
mod panel_surface_refine_tests;
#[cfg(test)]
mod panel_surface_tools_tests;
#[cfg(test)]
mod panel_vertex_edge_datum_tests;
#[cfg(test)]
mod part_kinds_tests;
#[cfg(test)]
mod pattern_options_tests;
#[cfg(test)]
mod repeated_cut_tests;
#[cfg(test)]
mod revolve_direction_tests;
#[cfg(test)]
mod sized_datum_tests;
#[cfg(test)]
mod slot_tests;
#[cfg(test)]
mod spatial_item_tests;
#[cfg(test)]
mod test_args_fixture;
#[cfg(test)]
mod test_modify_fixture;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod text_emboss_tests;
#[cfg(test)]
mod thread_tests;
#[cfg(test)]
mod tool_tests;
#[cfg(test)]
mod wire_plane_ref_tests;
#[cfg(test)]
mod wire_surfacing_assoc_tests;
#[cfg(test)]
mod wire_surfacing_boundary_r11_tests;
#[cfg(test)]
mod wire_surfacing_boundary_r13_tests;
#[cfg(test)]
mod wire_surfacing_dto_tests;
#[cfg(test)]
mod wire_surfacing_rim_r11_tests;
#[cfg(test)]
mod wire_wave4_r17_tests;
#[cfg(test)]
mod wire_wave4_tests;

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{FeatureId as PartFeatureId, part::PartFeatureDefinition},
};
pub use kind::PartFeatureKind;
use oblikovati_command_core::{
    BindableOperation, BindingError, CommandBarGrammar, CommandCatalog, CommandDescriptor,
    CommandError, CommandRepl, CommandSlice, FeatureSlice, InteractiveTool, KeyboardRouter,
    PropertyPanelSpec, RecipeCodec, Surface, ToolLaunchMode, WireEndpoint,
};
use oblikovati_foundation::{DomainError, FeatureId, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use registry::evaluate_part_slice;
pub(crate) use registry::spec_for;

use spec::{
    InitialPanelValues, build_bindings, build_descriptor, build_grammar, build_panel,
    part_recipe_codec,
};
use tool::PartInteractiveTool;

/// Exhaustive compile-time vertical `FeatureSlice` for any [`PartFeatureKind`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartFeatureSlice {
    kind: PartFeatureKind,
}

impl PartFeatureSlice {
    /// Construct the vertical slice owning `kind`.
    pub const fn new(kind: PartFeatureKind) -> Self {
        Self { kind }
    }

    /// Return the underlying [`PartFeatureKind`].
    pub const fn kind(&self) -> PartFeatureKind {
        self.kind
    }

    /// Describe each kind that `features.add` can make.
    ///
    /// # Example
    /// ```
    /// let kinds = oblikovati_part::PartFeatureSlice::addable_kinds();
    /// assert!(kinds.iter().any(|info| info.kind == "combine"));
    /// ```
    pub fn addable_kinds() -> Vec<oblikovati_api::wire::FeatureKindInfo> {
        add_registry::feature_kinds()
    }

    /// Register all 24 Part feature and Datum slices into one [`CommandCatalog`].
    pub fn register_slices(catalog: &mut CommandCatalog) -> Result<(), CommandError> {
        for &kind in PartFeatureKind::ALL {
            catalog.register_slice(&Self::new(kind))?;
        }
        Ok(())
    }

    /// Register interactive tool factories for all Part slices on [`CommandRepl`] using default
    /// units; prefer [`Self::register_tool_factories_with_parameters`] for live documents.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// let mut repl = CommandRepl::new(CommandCatalog::new());
    /// oblikovati_part::PartFeatureSlice::register_tool_factories(&mut repl);
    /// ```
    pub fn register_tool_factories(repl: &mut CommandRepl) {
        let units = UnitsOfMeasure::default();
        Self::register_tool_factories_with_parameters(repl, move || {
            ParameterSheet::new(units.clone())
        });
    }

    /// Register interactive tool factories resolving live parameters from `parameters_provider`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// use oblikovati_foundation::UnitsOfMeasure;
    /// use oblikovati_parameters::ParameterSheet;
    /// let mut repl = CommandRepl::new(CommandCatalog::new());
    /// oblikovati_part::PartFeatureSlice::register_tool_factories_with_parameters(&mut repl, || ParameterSheet::new(UnitsOfMeasure::default()));
    /// ```
    pub fn register_tool_factories_with_parameters<F>(
        repl: &mut CommandRepl,
        parameters_provider: F,
    ) where
        F: Fn() -> ParameterSheet + 'static,
    {
        let provider = std::rc::Rc::new(parameters_provider);
        for &kind in PartFeatureKind::ALL {
            tool::register_one_factory(repl, Self::new(kind), std::rc::Rc::clone(&provider));
        }
    }

    /// Register all Part slice bindable keyboard operations into [`KeyboardRouter`].
    pub fn register_bindings(router: &mut KeyboardRouter) -> Result<(), BindingError> {
        for &kind in PartFeatureKind::ALL {
            router.register_slice(&Self::new(kind))?;
        }
        Ok(())
    }

    /// Open a pre-populated Browser Edit [`InteractiveTool`] (`PropertyPanelSpec`) for `feature_id`.
    /// Shared by both Browser right-click Edit and Browser double-click Edit.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentId, FeatureId};
    /// use oblikovati_part::{PartDocument, PartFeatureSlice};
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(PartFeatureSlice::edit_tool(&doc, FeatureId::new(1).unwrap()).is_err());
    /// ```
    pub fn edit_tool(
        doc: &PartDocument,
        feature_id: FeatureId,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        let id = PartFeatureId(feature_id.raw());
        let (slice, initial) = panel_edit::shown_values(doc, id)?;
        let spec = spec_for(slice.kind());
        let mode = ToolLaunchMode::Edit {
            target_id: feature_id,
        };
        Ok(Box::new(PartInteractiveTool::new(
            spec,
            mode,
            initial,
            doc.parameters().clone(),
        )))
    }

    /// Start an [`InteractiveTool`] bound to a live [`oblikovati_parameters::ParameterSheet`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_foundation::UnitsOfMeasure;
    /// use oblikovati_parameters::ParameterSheet;
    /// use oblikovati_part::{PartFeatureKind, PartFeatureSlice};
    /// let tool = PartFeatureSlice::new(PartFeatureKind::Extrude)
    ///     .start_tool_with_parameters(ToolLaunchMode::Create, ParameterSheet::new(UnitsOfMeasure::default()));
    /// assert_eq!(tool.command_id(), "Create.Extrude");
    /// ```
    pub fn start_tool_with_parameters(
        &self,
        mode: ToolLaunchMode,
        parameters: oblikovati_parameters::ParameterSheet,
    ) -> Box<dyn InteractiveTool> {
        Box::new(PartInteractiveTool::new(
            spec_for(self.kind),
            mode,
            InitialPanelValues::new(),
            parameters,
        ))
    }

    /// Dispatch one canonical `oblikovati_api::wire::METHOD_*` request against `doc` and `eval`.
    pub fn dispatch_wire(
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        method: &str,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire::dispatch_wire(doc, eval, method, request_json)
    }

    /// Answer `documents.import` with the bytes of the exchange file. The host reads the file,
    /// because it knows where the files of its documents are.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureSlice};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut eval = PartEvaluationService::new();
    /// let request = r#"{"path": "bolt.dwg", "format": "dwg"}"#;
    /// let refused = PartFeatureSlice::import_file(&mut part, &mut eval, request, Vec::new());
    /// assert!(refused.unwrap_err().to_string().contains("dwg"));
    /// ```
    pub fn import_file(
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        request_json: &str,
        file: Vec<u8>,
    ) -> Result<String, DomainError> {
        wire_documents::import::handle_import(doc, eval, request_json, file)
    }

    /// Synchronize associative `CutEdge` sketch projections in place without disturbing authored geometry.
    pub fn sync_cut_edge_projections(
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
    ) -> Result<bool, DomainError> {
        wire_cut_edges::sync_cut_edge_projections(doc, eval)
    }
}

impl CommandSlice for PartFeatureSlice {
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
        let init = InitialPanelValues::new();
        Surface::Provided(build_panel(
            spec_for(self.kind),
            ToolLaunchMode::Create,
            &init,
        ))
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        let units = UnitsOfMeasure::default();
        let params = ParameterSheet::new(units);
        let tool = self.start_tool_with_parameters(mode, params);
        Surface::Provided(tool)
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        Surface::Provided(spec_for(self.kind).meta.wire_endpoints.to_vec())
    }
}

impl FeatureSlice for PartFeatureSlice {
    type Recipe = PartFeatureDefinition;
    type EvalContext<'a> = (&'a mut PartDocument, &'a mut PartEvaluationService);
    type EvalOutput = EvaluatedPart;

    fn codec(&self) -> Surface<RecipeCodec<Self::Recipe>> {
        Surface::Provided(part_recipe_codec())
    }

    fn evaluate(
        &self,
        feature_id: FeatureId,
        recipe: &Self::Recipe,
        ctx: &mut Self::EvalContext<'_>,
    ) -> Surface<Result<Self::EvalOutput, DomainError>> {
        Surface::Provided(evaluate_part_slice(self.kind, feature_id, recipe, ctx))
    }
}

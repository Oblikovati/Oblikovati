// SPDX-License-Identifier: GPL-2.0-only
//! The traits that connect a Part feature to the commands, the panels, and the recipe codec.

use super::{
    PartFeatureSlice,
    registry::{evaluate_part_slice, spec_for},
    spec::{
        InitialPanelValues, build_bindings, build_descriptor, build_grammar, build_panel,
        part_recipe_codec,
    },
};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::part::PartFeatureDefinition,
};
use oblikovati_command_core::{
    BindableOperation, CommandBarGrammar, CommandDescriptor, CommandSlice, FeatureSlice,
    InteractiveTool, PropertyPanelSpec, RecipeCodec, Surface, ToolLaunchMode, WireEndpoint,
};
use oblikovati_foundation::{DomainError, FeatureId, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;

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

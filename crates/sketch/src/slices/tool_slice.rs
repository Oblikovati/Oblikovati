// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive `CommandSlice` + `FeatureSlice` implementation for all 27 2D sketch tools.

use super::{
    SketchEvalContext, SketchEvalOutput, SketchToolKind, SketchToolRecipe,
    tool_eval::evaluate_tool_recipe,
    tool_meta::meta_for,
    tool_panel::{ToolPanelState, build_tool_panel},
    tool_session::SketchInteractiveTool,
};
use oblikovati_api::types::{LARGE_ICON_BUTTON, PART_RIBBON, SKETCH_ENVIRONMENT};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, FeatureSlice, InteractiveTool, PropertyPanelSpec, RecipeCodec, ShortcutChord,
    Surface, ToolLaunchMode, TriggerMode, WireEndpoint,
};
use oblikovati_foundation::{DomainError, FeatureId};

/// Exhaustive vertical feature slice for one [`SketchToolKind`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SketchToolSlice {
    kind: SketchToolKind,
}

impl SketchToolSlice {
    /// Construct the vertical slice for `kind`.
    ///
    /// # Example
    /// ```no_run
    /// let slice = oblikovati_sketch::SketchToolSlice::new(oblikovati_sketch::SketchToolKind::Line); assert_eq!(slice.kind(), oblikovati_sketch::SketchToolKind::Line);
    /// ```
    pub const fn new(kind: SketchToolKind) -> Self {
        Self { kind }
    }

    /// Return the underlying [`SketchToolKind`].
    ///
    /// # Example
    /// ```no_run
    /// let slice = oblikovati_sketch::SketchToolSlice::new(oblikovati_sketch::SketchToolKind::Circle); assert_eq!(slice.kind(), oblikovati_sketch::SketchToolKind::Circle);
    /// ```
    pub const fn kind(&self) -> SketchToolKind {
        self.kind
    }

    /// All 60 extended 2D sketch and exchange wire methods dispatched by [`Self::dispatch_extra_wire`].
    pub const EXTRA_WIRE_METHODS: &'static [&'static str] = super::wire::EXTRA_WIRE_METHODS;

    /// The part of [`Self::EXTRA_WIRE_METHODS`] that leaves the document unchanged; a host must
    /// not record an undo step for them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchToolSlice;
    /// assert!(SketchToolSlice::DOCUMENT_QUERY_METHODS.contains(&"sketch.list"));
    /// assert!(!SketchToolSlice::DOCUMENT_QUERY_METHODS.contains(&"sketch.delete"));
    /// ```
    pub const DOCUMENT_QUERY_METHODS: &'static [&'static str] =
        super::wire::queries::DOCUMENT_QUERY_METHODS;

    /// Dispatch any of the 60 extended 2D sketch and exchange wire methods against `sketches`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::{DocumentGuid, RecipeIdAllocator, UnitsOfMeasure};
    /// use oblikovati_sketch::{DocumentSketches, SketchToolSlice, SketchWireSession};
    /// let mut sketches = DocumentSketches::default();
    /// let mut alloc = RecipeIdAllocator::default();
    /// let mut session = SketchWireSession::default();
    /// let _ = SketchToolSlice::dispatch_extra_wire(
    ///     &mut sketches, &mut alloc, DocumentGuid::from_bytes([0; 16]),
    ///     UnitsOfMeasure::default(), &mut session, "sketch.list", b"{}",
    /// );
    /// ```
    pub fn dispatch_extra_wire(
        sketches: &mut crate::DocumentSketches,
        allocator: &mut oblikovati_foundation::RecipeIdAllocator,
        guid: oblikovati_foundation::DocumentGuid,
        units: oblikovati_foundation::UnitsOfMeasure,
        session: &mut super::SketchWireSession,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, oblikovati_api::Error>> {
        super::wire::dispatch_extra_wire(sketches, allocator, guid, units, session, method, request)
    }
}

pub(super) fn create_sketch_tool(
    kind: SketchToolKind,
    mode: ToolLaunchMode,
) -> Box<dyn InteractiveTool> {
    Box::new(SketchInteractiveTool::new(kind, mode))
}

impl CommandSlice for SketchToolSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let meta = meta_for(self.kind);
        let mut desc = CommandDescriptor::builtin(meta.command_id, meta.label);
        desc.ribbon = PART_RIBBON;
        desc.tab = "Sketch".into();
        desc.category = meta.category.into();
        desc.alias = meta.aliases.first().copied().unwrap_or_default().into();
        desc.button_style = LARGE_ICON_BUTTON;
        desc.availability = CommandAvailability::RequiresEnvironment(SKETCH_ENVIRONMENT);
        desc.tooltip_title = meta.label.into();
        desc.keywords = keywords_for(self.kind);
        Surface::Provided(desc)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        let meta = meta_for(self.kind);
        let mut ops = vec![BindableOperation {
            operation_id: meta.command_id.into(),
            command_id: meta.command_id.into(),
            display_name: meta.label.into(),
            scope: BindingScope::Environment(SKETCH_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: meta
                .default_chord
                .and_then(|raw| ShortcutChord::parse(raw).ok()),
        }];
        if self.kind == SketchToolKind::Line {
            ops.push(line_tangent_arc_op());
        }
        Surface::Provided(ops)
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        let meta = meta_for(self.kind);
        Surface::Provided(CommandBarGrammar {
            primary_word: meta.primary_word.into(),
            aliases: meta.aliases.iter().map(|s| (*s).into()).collect(),
            syntax: meta.syntax.into(),
            prompt_options: meta.options.iter().map(|s| (*s).into()).collect(),
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        let state = ToolPanelState::for_kind(self.kind);
        Surface::Provided(build_tool_panel(self.kind, &state))
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(create_sketch_tool(self.kind, mode))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        let meta = meta_for(self.kind);
        Surface::Provided(vec![WireEndpoint::host_command(
            meta.wire_method,
            meta.wire_desc,
        )])
    }
}

impl FeatureSlice for SketchToolSlice {
    type Recipe = SketchToolRecipe;
    type EvalContext<'a> = SketchEvalContext<'a>;
    type EvalOutput = SketchEvalOutput;

    fn codec(&self) -> Surface<RecipeCodec<Self::Recipe>> {
        Surface::Provided(RecipeCodec {
            section: "sketchTool",
            schema_version: 1,
            encode: encode_tool_recipe,
            decode: decode_tool_recipe,
        })
    }

    fn evaluate(
        &self,
        feature_id: FeatureId,
        recipe: &Self::Recipe,
        ctx: &mut Self::EvalContext<'_>,
    ) -> Surface<Result<Self::EvalOutput, DomainError>> {
        if recipe.kind != self.kind {
            return Surface::Provided(Err(DomainError::Validation {
                subject: "sketchTool.kind".into(),
                expected: format!("{:?}", self.kind),
            }));
        }
        Surface::Provided(evaluate_tool_recipe(feature_id, recipe, ctx))
    }
}

fn line_tangent_arc_op() -> BindableOperation {
    BindableOperation {
        operation_id: "Sketch.Line.TangentArc".into(),
        command_id: "Sketch.Line".into(),
        display_name: "Line Tangent Arc".into(),
        scope: BindingScope::ActiveTool("Sketch.Line".into()),
        trigger: TriggerMode::PressOnce,
        default_chord: ShortcutChord::parse("Alt+A").ok(),
    }
}

fn keywords_for(kind: SketchToolKind) -> Vec<String> {
    let meta = meta_for(kind);
    let mut words = vec![
        "sketch".into(),
        meta.label.to_ascii_lowercase(),
        meta.primary_word.to_ascii_lowercase(),
    ];
    for alias in meta.aliases {
        words.push(alias.to_ascii_lowercase());
    }
    words
}

fn encode_tool_recipe(recipe: &SketchToolRecipe) -> Result<Vec<u8>, DomainError> {
    serde_json::to_vec(recipe).map_err(|err| DomainError::Validation {
        subject: "sketchTool.encode".into(),
        expected: err.to_string(),
    })
}

fn decode_tool_recipe(bytes: &[u8]) -> Result<SketchToolRecipe, DomainError> {
    serde_json::from_slice(bytes).map_err(|err| DomainError::Validation {
        subject: "sketchTool.decode".into(),
        expected: err.to_string(),
    })
}

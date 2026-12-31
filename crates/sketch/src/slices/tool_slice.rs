// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive `CommandSlice` + `FeatureSlice` implementation for all 27 2D sketch tools.

use super::{
    SketchEvalContext, SketchEvalOutput, SketchToolKind, SketchToolRecipe,
    line_inference::LineInference,
    new_curve_format::NewCurveFormat,
    tool_eval::{ToolEdit, draws_shape, edit_sketch, evaluate_tool_recipe},
    tool_frame::frame_sketch,
    tool_meta::meta_for,
    tool_panel::build_tool_panel,
    tool_request::{project_request, tool_request, uses_contract},
    tool_session::SketchInteractiveTool,
};
use oblikovati_api::types::{LARGE_ICON_BUTTON, PART_RIBBON, SKETCH_ENVIRONMENT};
use oblikovati_api::wire::AddDimensionArgs;
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, FeatureSlice, InteractiveTool, PanelValue, PropertyPanelSpec, RecipeCodec,
    ShortcutChord, Surface, ToolLaunchMode, TriggerMode, WireEndpoint,
};
use oblikovati_foundation::{Diagnostic, DomainError, FeatureId, RecipeIdAllocator};
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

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

    /// Whether 2D Mirror's `Self Symmetric` option is enabled for `entities` (source curves
    /// followed by the mirror line) in `sketch`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{Sketch2D, SketchToolSlice};
    /// assert!(!SketchToolSlice::mirror_allows_self_symmetric(&Sketch2D::default(), &[]));
    /// ```
    pub fn mirror_allows_self_symmetric(
        sketch: &crate::Sketch2D,
        entities: &[crate::SketchEntityId],
    ) -> bool {
        super::tool_panel::mirror_allows_self_symmetric(sketch, entities)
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

    /// All 59 extended 2D sketch and exchange wire methods dispatched by [`Self::dispatch_extra_wire`].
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

    /// Dispatch any of the 59 extended 2D sketch and exchange wire methods against `sketches`.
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
    /// True when the tool draws new geometry; the other tools change the geometry that the user
    /// selects.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// assert!(SketchToolSlice::new(SketchToolKind::Circle).draws_geometry());
    /// assert!(!SketchToolSlice::new(SketchToolKind::Trim).draws_geometry());
    /// ```
    pub fn draws_geometry(&self) -> bool {
        let empty = SketchToolRecipe::from_values(self.kind, &BTreeMap::new());
        !uses_contract(self.kind)
            && (draws_shape(&empty)
                || matches!(
                    self.kind,
                    SketchToolKind::Spline
                        | SketchToolKind::SplineControlVertex
                        | SketchToolKind::TangentArc
                ))
    }

    /// The name of the undo step of this tool, which the history shows. A tool that draws gives
    /// `Create` and its label, because the label alone names the geometry and not the change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let line = SketchToolSlice::new(SketchToolKind::Line);
    /// assert_eq!(line.undo_step_name(), "Create Line");
    /// ```
    pub fn undo_step_name(&self) -> String {
        let label = meta_for(self.kind).label;
        // A contract method makes these curves, thus `draws_geometry` does not include them.
        let creates = matches!(
            self.kind,
            SketchToolKind::Text | SketchToolKind::EquationCurve | SketchToolKind::BridgeCurve
        );
        match creates || self.draws_geometry() {
            true => format!("Create {label}"),
            false => label.into(),
        }
    }

    /// True when a contract method does the work of this tool; see [`Self::contract_request`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// assert!(SketchToolSlice::new(SketchToolKind::Mirror).uses_contract());
    /// assert!(!SketchToolSlice::new(SketchToolKind::Line).uses_contract());
    /// ```
    pub fn uses_contract(&self) -> bool {
        uses_contract(self.kind)
    }

    /// The contract method and arguments that do what the user gave to this tool.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// use std::collections::BTreeMap;
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let slice = SketchToolSlice::new(SketchToolKind::ProjectGeometry);
    /// let (method, _) = slice
    ///     .contract_request(1, &BTreeMap::new(), &Sketch2D::default(), &sheet)
    ///     .unwrap();
    /// assert_eq!(method, "sketch.project");
    /// ```
    pub fn contract_request(
        &self,
        sketch_index: i64,
        values: &BTreeMap<String, PanelValue>,
        sketch: &crate::Sketch2D,
        parameters: &ParameterSheet,
    ) -> Result<(&'static str, serde_json::Value), DomainError> {
        let recipe = SketchToolRecipe::from_values(self.kind, values);
        let (method, mut arguments) =
            build_contract_request(self.kind, &recipe, sketch, parameters)?;
        arguments["sketchIndex"] = sketch_index.into();
        Ok((method, arguments))
    }
}

fn build_contract_request(
    kind: SketchToolKind,
    recipe: &SketchToolRecipe,
    sketch: &crate::Sketch2D,
    parameters: &ParameterSheet,
) -> Result<(&'static str, serde_json::Value), DomainError> {
    if kind == SketchToolKind::ProjectGeometry {
        return Ok(project_request(recipe));
    }
    let points = recipe.resolve_points(sketch, parameters)?;
    let entities = recipe.resolve_entities(parameters)?;
    tool_request(recipe, &points, &entities, parameters)
}

impl SketchToolSlice {
    /// Do in `sketch` what the user gave to this tool. The first list has the entities that it made
    /// or changed; the second has the typed sizes, as dimensions of these entities. The sketch stays unchanged when the tool refuses an input.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelValue;
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// use std::collections::BTreeMap;
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let mut sketch = Sketch2D::default();
    /// let points = PanelValue::Selection(vec!["0,0".into(), "10 mm,0".into()]);
    /// let values = BTreeMap::from([("points".to_owned(), points)]);
    /// SketchToolSlice::new(SketchToolKind::Line)
    ///     .edit_sketch(&values, &mut sketch, &sheet, &mut Default::default(), None)
    ///     .unwrap();
    /// assert_eq!(sketch.lines().len(), 1);
    /// ```
    pub fn edit_sketch(
        &self,
        values: &BTreeMap<String, PanelValue>,
        sketch: &mut crate::Sketch2D,
        parameters: &ParameterSheet,
        ids: &mut RecipeIdAllocator,
        session: Option<(&super::SketchWireSession, u64)>,
    ) -> Result<(Vec<u64>, Vec<AddDimensionArgs>), DomainError> {
        let recipe = SketchToolRecipe::from_values(self.kind, values);
        let format = NewCurveFormat::of(session.map(|(session, _)| session), &recipe, sketch);
        let mut context = SketchEvalContext {
            sketch,
            parameters,
            ids,
            inference: inference_of(session)?,
            fillet_anchor: session.and_then(|(session, sketch)| session.fillet_anchor(sketch)),
        };
        let edit = edit_sketch(&recipe, &mut context)?;
        NewCurveFormat::give(format, sketch).map(|()| numbers_of(edit))
    }

    /// The number of the finished sketch that the user gave to `Sketch.EditCoordinateSystem`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelValue;
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let values = [("sketch".to_owned(), PanelValue::Text("3".into()))].into();
    /// let frame = SketchToolSlice::new(SketchToolKind::EditCoordinateSystem);
    /// assert_eq!(frame.named_sketch(&values).unwrap(), Some(3));
    /// ```
    pub fn named_sketch(
        &self,
        values: &BTreeMap<String, PanelValue>,
    ) -> Result<Option<u64>, DomainError> {
        frame_sketch(&SketchToolRecipe::from_values(self.kind, values))
    }

    /// The problems that `Sketch.Doctor` finds, as text, and the entities that have them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let doctor = SketchToolSlice::new(SketchToolKind::Doctor);
    /// let (report, entities) = doctor.examine(&Default::default(), &Sketch2D::default()).unwrap();
    /// assert_eq!(report, "Sketch Doctor: no problems found");
    /// assert!(entities.is_empty());
    /// ```
    pub fn examine(
        &self,
        values: &BTreeMap<String, PanelValue>,
        sketch: &crate::Sketch2D,
    ) -> Result<(String, Vec<u64>), DomainError> {
        let recipe = SketchToolRecipe::from_values(SketchToolKind::Doctor, values);
        super::doctor::examine(sketch, recipe.text("check"))
    }

    /// The code and the name of each test of Sketch Doctor, in the order of its dialog.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchToolSlice;
    /// let tests = SketchToolSlice::doctor_tests();
    /// assert_eq!(tests[3], ("sketch.open-loop", "Open loops"));
    /// ```
    pub fn doctor_tests() -> [(&'static str, &'static str); 5] {
        super::doctor::tests()
    }

    /// The problems of `sketch` that the tests with these codes find. The message tells what is
    /// wrong and how to correct it, and the defect has the name of the problem.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolSlice};
    /// let codes = SketchToolSlice::doctor_tests().map(|(code, _)| code);
    /// assert!(SketchToolSlice::diagnose(&Sketch2D::default(), &codes).unwrap().is_empty());
    /// ```
    pub fn diagnose(
        sketch: &crate::Sketch2D,
        tests: &[&str],
    ) -> Result<Vec<Diagnostic>, DomainError> {
        super::doctor::diagnose(sketch, tests)
    }

    /// The entities that have `problem`; none when it is not from [`Self::diagnose`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{Diagnostic, Severity};
    /// use oblikovati_sketch::SketchToolSlice;
    /// let other = Diagnostic::new(Severity::Error, "E1", "Zero length");
    /// assert!(SketchToolSlice::entities_of_problem(&other).is_empty());
    /// ```
    pub fn entities_of_problem(problem: &Diagnostic) -> Vec<u64> {
        super::doctor::entities_of(problem)
    }

    /// Close Loop is a treatment for `problem`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{Diagnostic, Severity};
    /// use oblikovati_sketch::SketchToolSlice;
    /// let open = Diagnostic::new(Severity::Warning, "sketch.open-loop", "Open");
    /// assert!(SketchToolSlice::can_close_loop(&open));
    /// ```
    pub fn can_close_loop(problem: &Diagnostic) -> bool {
        super::doctor::can_close(problem)
    }
}

/// The numbers of the entities that the tool made or changed, and the typed sizes.
fn numbers_of(edit: ToolEdit) -> (Vec<u64>, Vec<AddDimensionArgs>) {
    let entities = edit.entities.into_iter().map(|id| id.0);
    (entities.collect(), edit.sizes)
}

fn inference_of(
    session: Option<(&super::SketchWireSession, u64)>,
) -> Result<Option<LineInference>, DomainError> {
    let inference = session.map(|(session, sketch)| LineInference::of(session, sketch));
    let inference = inference.transpose().map(Option::flatten);
    inference.map_err(crate::sketch::SketchError::into_domain_error)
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
        desc.availability = availability(self.kind);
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
        Surface::Provided(build_tool_panel(&SketchToolRecipe::new(self.kind)))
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

/// The frame of a sketch changes after the sketch is finished; other tools need the open sketch.
fn availability(kind: SketchToolKind) -> CommandAvailability {
    match kind {
        SketchToolKind::EditCoordinateSystem => CommandAvailability::RequiresPartDocument,
        _ => CommandAvailability::RequiresEnvironment(SKETCH_ENVIRONMENT),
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

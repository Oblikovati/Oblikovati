// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive Assembly `FeatureSlice` / `CommandSlice` registry and wire entrypoint.

mod spec;
mod specs_ext;
mod tool;
mod wire;
mod wire_derive;
mod wire_features;
mod wire_features_edit;
mod wire_occurrences;
mod wire_patterns;
mod wire_relations;
mod wire_relations_extra;
mod wire_relations_health;
pub(crate) mod wire_reps;

pub use wire::{ASSEMBLY_COMMAND_METHODS, ASSEMBLY_EXTRA_METHODS};

use crate::{
    assembly::AssemblyOccurrenceRecipe,
    document::AssemblyDocument,
    eval::{AssemblyEvaluationService, ComponentSnapshotRegistry, EvaluatedAssembly},
};
use oblikovati_api::{
    types::{LARGE_ICON_BUTTON, SMALL_ICON_BUTTON},
    wire::{
        METHOD_ASSEMBLY_OCCURRENCES, METHOD_ASSEMBLY_PLACE, METHOD_ASSEMBLY_PLACE_BY_DEFINITION,
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH, METHOD_ASSEMBLY_SUPPRESS,
    },
};
use oblikovati_command_core::{
    BindableOperation, CommandBarGrammar, CommandDescriptor, CommandSlice, FeatureSlice,
    InteractiveTool, PropertyPanelSpec, RecipeCodec, SelectorKind, Surface, ToolLaunchMode,
    WireEndpoint,
};
use oblikovati_foundation::{Dimension, DomainError, FeatureId};
use spec::{
    AssemblySliceMeta, AssemblySliceSpec, FieldBlueprint, SectionBlueprint, build_bindings,
    build_descriptor, build_grammar, build_panel, occurrence_recipe_codec,
};
use std::{collections::BTreeMap, sync::Arc};
use tool::AssemblyInteractiveTool;

/// Exhaustive enumeration of Assembly Bounded-Context vertical command slices.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AssemblyCommandKind {
    Place,
    PlaceByDefinition,
    CreateSketch,
    LoadFull,
    Suppress,
    Remove,
    Replace,
    Ground,
    Transform,
}

impl AssemblyCommandKind {
    /// Complete ordered list of every Assembly command slice.
    pub const ALL: &'static [Self] = &[
        Self::Place,
        Self::PlaceByDefinition,
        Self::CreateSketch,
        Self::LoadFull,
        Self::Suppress,
        Self::Remove,
        Self::Replace,
        Self::Ground,
        Self::Transform,
    ];

    /// Return the canonical command identifier for this assembly command slice.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::AssemblyCommandKind;
    /// assert_eq!(AssemblyCommandKind::Place.command_id(), "Assembly.Place");
    /// ```
    pub const fn command_id(self) -> &'static str {
        spec_for(self).meta.command_id
    }
}

/// Complete vertical `CommandSlice` + `FeatureSlice` for one [`AssemblyCommandKind`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AssemblyCommandSlice {
    kind: AssemblyCommandKind,
}

impl AssemblyCommandSlice {
    /// Construct a vertical slice wrapper for `kind`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyCommandKind, AssemblyCommandSlice};
    /// let _slice = AssemblyCommandSlice::new(AssemblyCommandKind::Place);
    /// ```
    pub const fn new(kind: AssemblyCommandKind) -> Self {
        Self { kind }
    }

    /// Return all registered assembly command slices in canonical order.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::AssemblyCommandSlice;
    /// assert!(!AssemblyCommandSlice::all().is_empty());
    /// ```
    pub fn all() -> Vec<Self> {
        AssemblyCommandKind::ALL
            .iter()
            .copied()
            .map(Self::new)
            .collect()
    }

    /// Dispatch any canonical Assembly wire request against an [`AssemblyDocument`].
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument};
    /// fn run(doc: &mut AssemblyDocument) {
    ///     let _ = AssemblyCommandSlice::dispatch_wire(doc, "assembly.occurrences", "{}");
    /// }
    /// ```
    pub fn dispatch_wire(
        doc: &mut AssemblyDocument,
        method: &str,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire::dispatch_wire(doc, None, None, method, request_json)
    }

    /// Dispatch any canonical Assembly wire request with open workspace assembly source revisions.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument};
    /// use std::collections::BTreeMap;
    /// fn run(doc: &mut AssemblyDocument) {
    ///     let revs = BTreeMap::new();
    ///     let _ = AssemblyCommandSlice::dispatch_wire_with_sources(doc, 1, &revs, "assembly.occurrences", "{}");
    /// }
    /// ```
    pub fn dispatch_wire_with_sources(
        doc: &mut AssemblyDocument,
        active_doc_id: u64,
        source_revisions: &BTreeMap<u64, String>,
        method: &str,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire::dispatch_wire(
            doc,
            Some(active_doc_id),
            Some(source_revisions),
            method,
            request_json,
        )
    }

    /// Return the transaction label for a mutating representation, contact, or DS joint method, or `None` for read queries.
    pub fn reps_tx_label(method: &str) -> Option<&'static str> {
        wire_reps::tx_label(method)
    }

    /// Report whether `method` belongs to the representation, contact, or DS joint group.
    pub fn handles_reps_method(method: &str) -> bool {
        wire_reps::handles(method)
    }

    /// Dispatch a read-only Assembly wire query without mutating the document.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument};
    /// fn query(doc: &AssemblyDocument) {
    ///     let _ = AssemblyCommandSlice::dispatch_query(doc, "assembly.occurrences", "{}");
    /// }
    /// ```
    pub fn dispatch_query(
        doc: &AssemblyDocument,
        method: &str,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire::dispatch_query(doc, None, None, method, request_json)
    }

    /// Encode one occurrence from `doc` as a canonical `OccurrenceResult` wire JSON string.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument};
    /// fn encode(doc: &AssemblyDocument) {
    ///     let _ = AssemblyCommandSlice::encode_occurrence_result(doc, 1);
    /// }
    /// ```
    pub fn encode_occurrence_result(
        doc: &AssemblyDocument,
        id: u64,
    ) -> Result<String, DomainError> {
        wire::encode_occurrence_result(doc, id)
    }

    /// Dispatch a read-only Assembly wire query with open workspace assembly source revisions.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument};
    /// use std::collections::BTreeMap;
    /// fn query(doc: &AssemblyDocument) {
    ///     let revs = BTreeMap::new();
    ///     let _ = AssemblyCommandSlice::dispatch_query_with_sources(doc, 1, &revs, "assembly.occurrences", "{}");
    /// }
    /// ```
    pub fn dispatch_query_with_sources(
        doc: &AssemblyDocument,
        active_doc_id: u64,
        source_revisions: &BTreeMap<u64, String>,
        method: &str,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire::dispatch_query(
            doc,
            Some(active_doc_id),
            Some(source_revisions),
            method,
            request_json,
        )
    }
}

impl CommandSlice for AssemblyCommandSlice {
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
        Surface::Provided(Box::new(AssemblyInteractiveTool::new(
            spec_for(self.kind),
            mode,
        )))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        Surface::Provided(spec_for(self.kind).meta.wire_endpoints.to_vec())
    }
}

impl FeatureSlice for AssemblyCommandSlice {
    type Recipe = AssemblyOccurrenceRecipe;
    type EvalContext<'a> = (
        &'a mut AssemblyDocument,
        &'a mut AssemblyEvaluationService,
        &'a ComponentSnapshotRegistry,
    );
    type EvalOutput = Arc<EvaluatedAssembly>;

    fn codec(&self) -> Surface<RecipeCodec<Self::Recipe>> {
        Surface::Provided(occurrence_recipe_codec())
    }

    fn evaluate(
        &self,
        _feature_id: FeatureId,
        recipe: &Self::Recipe,
        ctx: &mut Self::EvalContext<'_>,
    ) -> Surface<Result<Self::EvalOutput, DomainError>> {
        Surface::Provided(evaluate_assembly_slice(recipe, ctx))
    }
}

fn evaluate_assembly_slice(
    recipe: &AssemblyOccurrenceRecipe,
    ctx: &mut (
        &mut AssemblyDocument,
        &mut AssemblyEvaluationService,
        &ComponentSnapshotRegistry,
    ),
) -> Result<Arc<EvaluatedAssembly>, DomainError> {
    let (doc, eval, snapshots) = ctx;
    if doc.find_occurrence(recipe.session_id).is_err() {
        let _ = doc.place_occurrence(
            recipe.name.clone(),
            recipe.component.clone(),
            recipe.transform.clone(),
        )?;
    }
    eval.evaluate_full(doc, snapshots)
}

const fn spec_for(kind: AssemblyCommandKind) -> &'static AssemblySliceSpec {
    match kind {
        AssemblyCommandKind::Place => &PLACE_SPEC,
        AssemblyCommandKind::PlaceByDefinition => &PLACE_BY_DEF_SPEC,
        AssemblyCommandKind::CreateSketch => &CREATE_SKETCH_SPEC,
        AssemblyCommandKind::LoadFull => &LOAD_FULL_SPEC,
        AssemblyCommandKind::Suppress => &SUPPRESS_SPEC,
        AssemblyCommandKind::Remove => &REMOVE_SPEC,
        AssemblyCommandKind::Replace => &REPLACE_SPEC,
        AssemblyCommandKind::Ground => &GROUND_SPEC,
        AssemblyCommandKind::Transform => &TRANSFORM_SPEC,
    }
}

const PLACE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "component",
    title: "Component",
    fields: &[
        FieldBlueprint::text("component_path", "Component File", "", true),
        FieldBlueprint::toggle("grounded", "Grounded at Origin", false),
    ],
}];

const PLACE_BY_DEF_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "component",
    title: "Component",
    fields: &[
        FieldBlueprint::selector("target", "Placement", SelectorKind::AnyEntity, 1, Some(1)),
        FieldBlueprint::toggle("grounded", "Grounded at Origin", false),
    ],
}];

const OCC_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "occurrence",
    title: "Occurrence",
    fields: &[FieldBlueprint::selector(
        "occurrence",
        "Occurrence",
        SelectorKind::Body,
        1,
        Some(1),
    )],
}];

const TRANSFORM_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "transform",
    title: "Transform",
    fields: &[
        FieldBlueprint::selector("occurrence", "Occurrence", SelectorKind::Body, 1, Some(1)),
        FieldBlueprint::quantity("offset", "Offset", Dimension::Length, "0 cm"),
    ],
}];

const LOAD_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "loading",
    title: "Loading Mode",
    fields: &[FieldBlueprint::toggle(
        "load_full",
        "Load Full Geometry",
        true,
    )],
}];

const PLACE_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.Place",
        label: "Place",
        tab: "Assemble",
        category: "Component",
        alias: "P",
        primary_word: "PLACE",
        aliases: &["PL", "PLACECOMPONENT"],
        syntax: "PLACE <component> <point>",
        prompt: "Select placement point for component",
        options: &["GROUND", "DONE"],
        default_chord: Some("Shift+P"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 0,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_ASSEMBLY_PLACE, "Place a component occurrence"),
            WireEndpoint::host_command(METHOD_ASSEMBLY_OCCURRENCES, "List assembly occurrences"),
        ],
    },
    sections: PLACE_SECTIONS,
    primary_quantity_id: None,
};

const PLACE_BY_DEF_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.PlaceByDefinition",
        label: "Place by Definition",
        tab: "Assemble",
        category: "Component",
        alias: "PD",
        primary_word: "PLACEDEF",
        aliases: &["PLACEBYDEF"],
        syntax: "PLACEDEF <source> <point>",
        prompt: "Select placement point for definition instance",
        options: &["BATCH", "DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[
            WireEndpoint::host_command(
                METHOD_ASSEMBLY_PLACE_BY_DEFINITION,
                "Place occurrence by definition",
            ),
            WireEndpoint::host_command(
                METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH,
                "Place batch by definition",
            ),
        ],
    },
    sections: PLACE_BY_DEF_SECTIONS,
    primary_quantity_id: None,
};

const CREATE_SKETCH_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.CreateSketch",
        label: "Start Assembly Sketch",
        tab: "Assemble",
        category: "Sketch",
        alias: "ASK",
        primary_word: "ASMSKETCH",
        aliases: &["CREATESKETCH"],
        syntax: "ASMSKETCH <plane>",
        prompt: "Select assembly work plane or planar face",
        options: &["XY", "XZ", "YZ", "DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_ASSEMBLY_OCCURRENCES,
            "Inspect assembly context",
        )],
    },
    sections: OCC_SECTIONS,
    primary_quantity_id: None,
};

const LOAD_FULL_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.LoadFull",
        label: "Load Full",
        tab: "Assemble",
        category: "Express",
        alias: "LF",
        primary_word: "LOADFULL",
        aliases: &["FULLMODE"],
        syntax: "LOADFULL",
        prompt: "Confirm upgrading Express assembly to Full loading",
        options: &["OK"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 0,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_ASSEMBLY_OCCURRENCES,
            "Query loaded occurrences",
        )],
    },
    sections: LOAD_SECTIONS,
    primary_quantity_id: None,
};

const SUPPRESS_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.Suppress",
        label: "Suppress Occurrence",
        tab: "Assemble",
        category: "Component",
        alias: "ASUP",
        primary_word: "SUPPRESS",
        aliases: &["UNSUPPRESS"],
        syntax: "SUPPRESS <occurrence>",
        prompt: "Select occurrence to suppress or unsuppress",
        options: &["ON", "OFF", "DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_ASSEMBLY_SUPPRESS,
            "Toggle occurrence suppression",
        )],
    },
    sections: OCC_SECTIONS,
    primary_quantity_id: None,
};

use specs_ext::{GROUND_SPEC, REMOVE_SPEC, REPLACE_SPEC, TRANSFORM_SPEC};

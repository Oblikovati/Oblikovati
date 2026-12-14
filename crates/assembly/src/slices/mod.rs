// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive Assembly `FeatureSlice` / `CommandSlice` registry and wire entrypoint.

mod spec;
mod tool;
mod wire;
mod wire_occurrences;
mod wire_patterns;
mod wire_relations;
mod wire_relations_health;

pub use wire::{ASSEMBLY_COMMAND_METHODS, ASSEMBLY_EXTRA_METHODS};

use crate::{
    assembly::AssemblyOccurrenceRecipe,
    document::AssemblyDocument,
    eval::{AssemblyEvaluationService, ComponentSnapshotRegistry, EvaluatedAssembly},
};
use oblikovati_api::{
    types::{LARGE_ICON_BUTTON, SMALL_ICON_BUTTON},
    wire::{
        METHOD_ASSEMBLY_GROUND, METHOD_ASSEMBLY_OCCURRENCES, METHOD_ASSEMBLY_PLACE,
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION, METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH,
        METHOD_ASSEMBLY_REMOVE, METHOD_ASSEMBLY_REPLACE, METHOD_ASSEMBLY_SUPPRESS,
        METHOD_ASSEMBLY_TRANSFORM,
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
        wire::dispatch_wire(doc, method, request_json)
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
        wire::dispatch_query(doc, method, request_json)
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
        min_picks: 1,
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
    sections: PLACE_SECTIONS,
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

const REMOVE_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.Remove",
        label: "Remove Occurrence",
        tab: "Assemble",
        category: "Component",
        alias: "AREM",
        primary_word: "REMOVE",
        aliases: &["DELOCC"],
        syntax: "REMOVE <occurrence>",
        prompt: "Select occurrence to remove from assembly",
        options: &["DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_ASSEMBLY_REMOVE,
            "Remove occurrence from assembly",
        )],
    },
    sections: OCC_SECTIONS,
    primary_quantity_id: None,
};

const REPLACE_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.Replace",
        label: "Replace Component",
        tab: "Assemble",
        category: "Component",
        alias: "AREP",
        primary_word: "REPLACE",
        aliases: &["SWAP"],
        syntax: "REPLACE <occurrence> <component>",
        prompt: "Select occurrence to replace",
        options: &["DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_ASSEMBLY_REPLACE,
            "Replace occurrence component",
        )],
    },
    sections: OCC_SECTIONS,
    primary_quantity_id: None,
};

const GROUND_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.Ground",
        label: "Ground Occurrence",
        tab: "Assemble",
        category: "Relationships",
        alias: "GND",
        primary_word: "GROUND",
        aliases: &["UNGROUND"],
        syntax: "GROUND <occurrence>",
        prompt: "Select occurrence to ground or unground",
        options: &["ON", "OFF", "DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_ASSEMBLY_GROUND,
            "Toggle occurrence grounded flag",
        )],
    },
    sections: OCC_SECTIONS,
    primary_quantity_id: None,
};

const TRANSFORM_SPEC: AssemblySliceSpec = AssemblySliceSpec {
    meta: AssemblySliceMeta {
        command_id: "Assembly.Transform",
        label: "Move Component",
        tab: "Assemble",
        category: "Position",
        alias: "ATR",
        primary_word: "TRANSFORM",
        aliases: &["MOVECOMP"],
        syntax: "TRANSFORM <occurrence> <offset>",
        prompt: "Select occurrence to transform",
        options: &["DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_ASSEMBLY_TRANSFORM,
            "Update occurrence transform",
        )],
    },
    sections: TRANSFORM_SECTIONS,
    primary_quantity_id: Some("offset"),
};

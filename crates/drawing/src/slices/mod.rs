// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive Drawing `FeatureSlice` / `CommandSlice` registry and `drawing.*` wire entrypoint.

mod spec;
mod tool;
mod wire;
mod wire_annotations_ext;
mod wire_derived_views;
mod wire_dimensions;
mod wire_parity;
mod wire_parity_annotations;
mod wire_sheets;
mod wire_views_ext;

pub use wire::DRAWING_COMMAND_METHODS;

use crate::{
    model::{DrawingDocument, DrawingRecipe},
    projection::{DrawingProjectionService, ProjectedDrawingView},
};
use oblikovati_api::{
    types::{LARGE_ICON_BUTTON, SMALL_ICON_BUTTON},
    wire::{
        METHOD_DRAWING_ADD_SHEET, METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
        METHOD_DRAWING_ANNOTATIONS_ADD_NOTE, METHOD_DRAWING_ANNOTATIONS_LIST,
        METHOD_DRAWING_LIST_SHEETS, METHOD_DRAWING_SET_MODEL_REFERENCE,
        METHOD_DRAWING_STYLES_SET_STANDARD, METHOD_DRAWING_VIEWS_ADD_BASE,
        METHOD_DRAWING_VIEWS_ADD_DETAIL, METHOD_DRAWING_VIEWS_ADD_PROJECTED,
        METHOD_DRAWING_VIEWS_ADD_SECTION, METHOD_DRAWING_VIEWS_DELETE, METHOD_DRAWING_VIEWS_LIST,
        METHOD_DRAWING_VIEWS_ROTATE, METHOD_DRAWING_VIEWS_SET_LABEL,
    },
};
use oblikovati_command_core::{
    BindableOperation, CommandBarGrammar, CommandDescriptor, CommandSlice, FeatureSlice,
    InteractiveTool, PropertyPanelSpec, RecipeCodec, SelectorKind, Surface, ToolLaunchMode,
    WireEndpoint,
};
use oblikovati_foundation::{Dimension, DomainError, FeatureId};
use oblikovati_part::EvaluatedPart;
use spec::{
    DrawingSliceMeta, DrawingSliceSpec, FieldBlueprint, SectionBlueprint, build_bindings,
    build_descriptor, build_grammar, build_panel, drawing_recipe_codec,
};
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
    pub const fn new(kind: DrawingCommandKind) -> Self {
        Self { kind }
    }

    pub fn all() -> Vec<Self> {
        DrawingCommandKind::ALL
            .iter()
            .copied()
            .map(Self::new)
            .collect()
    }

    /// Dispatch any canonical `drawing.*` wire request against a live [`DrawingDocument`].
    pub fn dispatch_wire(
        doc: &mut DrawingDocument,
        source_part: Option<&EvaluatedPart>,
        method: &str,
        request_json: &str,
    ) -> Result<String, DomainError> {
        wire::dispatch_wire(doc, source_part, method, request_json)
    }

    /// Dispatch a read-only `drawing.*` wire query without mutating the document.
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

const fn spec_for(kind: DrawingCommandKind) -> &'static DrawingSliceSpec {
    match kind {
        DrawingCommandKind::BaseView => &BASE_VIEW_SPEC,
        DrawingCommandKind::ProjectedView => &PROJECTED_VIEW_SPEC,
        DrawingCommandKind::SectionView => &SECTION_VIEW_SPEC,
        DrawingCommandKind::DetailView => &DETAIL_VIEW_SPEC,
        DrawingCommandKind::AddSheet => &ADD_SHEET_SPEC,
        DrawingCommandKind::SetModelReference => &MODEL_REF_SPEC,
        DrawingCommandKind::AddNote => &NOTE_SPEC,
        DrawingCommandKind::AddCenterline => &CENTERLINE_SPEC,
        DrawingCommandKind::SetStandard => &STANDARD_SPEC,
    }
}

const BASE_VIEW_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "base_view",
    title: "Base View",
    fields: &[
        FieldBlueprint::selector(
            "placement",
            "Sheet Location",
            SelectorKind::AnyEntity,
            1,
            Some(1),
        ),
        FieldBlueprint::choice(
            "orientation",
            "Orientation",
            &["Front", "Top", "Right", "Iso"],
            "Front",
        ),
        FieldBlueprint::quantity("scale", "Scale", Dimension::Unitless, "1"),
    ],
}];

const PARENT_VIEW_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "derived_view",
    title: "Derived View",
    fields: &[
        FieldBlueprint::selector("parent", "Parent View", SelectorKind::AnyEntity, 1, Some(1)),
        FieldBlueprint::selector("location", "Placement", SelectorKind::AnyEntity, 1, Some(1)),
    ],
}];

const SHEET_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "sheet",
    title: "Sheet",
    fields: &[FieldBlueprint::choice(
        "size",
        "Paper Size",
        &["A4", "A3", "A2", "A1", "A0"],
        "A3",
    )],
}];

const ANNOTATION_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "annotation",
    title: "Annotation",
    fields: &[FieldBlueprint::selector(
        "anchor",
        "Anchor Point",
        SelectorKind::AnyEntity,
        1,
        Some(1),
    )],
}];

const STANDARD_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "standard",
    title: "Drafting Standard",
    fields: &[FieldBlueprint::choice(
        "standard",
        "Standard",
        &["iso", "ansi"],
        "iso",
    )],
}];

const BASE_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.BaseView",
        label: "Base View",
        tab: "Place Views",
        category: "Create",
        alias: "BV",
        primary_word: "BASEVIEW",
        aliases: &["BASE"],
        syntax: "BASEVIEW <orientation> <scale> <point>",
        prompt: "Click on sheet to place Base View",
        options: &["FRONT", "TOP", "RIGHT", "ISO", "DONE"],
        default_chord: Some("Shift+B"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ADD_BASE, "Add drawing base view"),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List drawing views"),
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_DELETE, "Delete drawing view"),
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ROTATE, "Rotate drawing view"),
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_SET_LABEL, "Update drawing view label"),
        ],
    },
    sections: BASE_VIEW_SECTIONS,
    primary_quantity_id: Some("scale"),
};

const PROJECTED_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.ProjectedView",
        label: "Projected View",
        tab: "Place Views",
        category: "Create",
        alias: "PV",
        primary_word: "PROJECTED",
        aliases: &["PROJVIEW"],
        syntax: "PROJECTED <parent> <point>",
        prompt: "Select parent view then placement point",
        options: &["DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ADD_PROJECTED, "Add projected view"),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List projected views"),
        ],
    },
    sections: PARENT_VIEW_SECTIONS,
    primary_quantity_id: None,
};

const SECTION_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.SectionView",
        label: "Section View",
        tab: "Place Views",
        category: "Create",
        alias: "SEC",
        primary_word: "SECTION",
        aliases: &["SECVIEW"],
        syntax: "SECTION <parent> <cutting-line>",
        prompt: "Select parent view then cutting line",
        options: &["FULL", "DISTANCE", "DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ADD_SECTION, "Add section view"),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List section views"),
        ],
    },
    sections: PARENT_VIEW_SECTIONS,
    primary_quantity_id: None,
};

const DETAIL_VIEW_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.DetailView",
        label: "Detail View",
        tab: "Place Views",
        category: "Create",
        alias: "DET",
        primary_word: "DETAIL",
        aliases: &["DETVIEW"],
        syntax: "DETAIL <parent> <fence>",
        prompt: "Select parent view then detail center",
        options: &["CIRCLE", "RECT", "DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_VIEWS_ADD_DETAIL, "Add detail view"),
            WireEndpoint::host_query(METHOD_DRAWING_VIEWS_LIST, "List detail views"),
        ],
    },
    sections: PARENT_VIEW_SECTIONS,
    primary_quantity_id: None,
};

const ADD_SHEET_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.AddSheet",
        label: "New Sheet",
        tab: "Place Views",
        category: "Sheets",
        alias: "SHT",
        primary_word: "NEWSHEET",
        aliases: &["ADDSHEET"],
        syntax: "NEWSHEET <size>",
        prompt: "Select paper size and press Enter",
        options: &["A4", "A3", "A2", "A1", "A0", "OK"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 0,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_ADD_SHEET, "Add drawing sheet"),
            WireEndpoint::host_query(METHOD_DRAWING_LIST_SHEETS, "List drawing sheets"),
        ],
    },
    sections: SHEET_SECTIONS,
    primary_quantity_id: None,
};

const MODEL_REF_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.SetModelReference",
        label: "Set Model Reference",
        tab: "Place Views",
        category: "Create",
        alias: "DREF",
        primary_word: "MODELREF",
        aliases: &["SETMODEL"],
        syntax: "MODELREF <path>",
        prompt: "Select model reference path",
        options: &["OK"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 0,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_DRAWING_SET_MODEL_REFERENCE,
            "Set drawing referenced Part or Assembly",
        )],
    },
    sections: SHEET_SECTIONS,
    primary_quantity_id: None,
};

const NOTE_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.AddNote",
        label: "Text Note",
        tab: "Annotate",
        category: "Text",
        alias: "DN",
        primary_word: "NOTE",
        aliases: &["DNOTE"],
        syntax: "NOTE <point>",
        prompt: "Click anchor point for drawing note",
        options: &["DONE"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[
            WireEndpoint::host_command(METHOD_DRAWING_ANNOTATIONS_ADD_NOTE, "Add drawing note"),
            WireEndpoint::host_query(METHOD_DRAWING_ANNOTATIONS_LIST, "List drawing annotations"),
        ],
    },
    sections: ANNOTATION_SECTIONS,
    primary_quantity_id: None,
};

const CENTERLINE_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.AddCenterline",
        label: "Centerline",
        tab: "Annotate",
        category: "Symbols",
        alias: "CL",
        primary_word: "CENTERLINE",
        aliases: &["CLINE"],
        syntax: "CENTERLINE <view>",
        prompt: "Select drawing view for centerlines",
        options: &["DONE"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
            "Add centerlines to drawing view",
        )],
    },
    sections: ANNOTATION_SECTIONS,
    primary_quantity_id: None,
};

const STANDARD_SPEC: DrawingSliceSpec = DrawingSliceSpec {
    meta: DrawingSliceMeta {
        command_id: "Drawing.SetStandard",
        label: "Drafting Standard",
        tab: "Manage",
        category: "Styles",
        alias: "DSTD",
        primary_word: "STANDARD",
        aliases: &["DRAFTSTD"],
        syntax: "STANDARD <iso|ansi>",
        prompt: "Choose ISO or ANSI drafting standard",
        options: &["ISO", "ANSI", "OK"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 0,
        wire_endpoints: &[WireEndpoint::host_command(
            METHOD_DRAWING_STYLES_SET_STANDARD,
            "Switch active ISO/ANSI drafting standard",
        )],
    },
    sections: STANDARD_SECTIONS,
    primary_quantity_id: None,
};

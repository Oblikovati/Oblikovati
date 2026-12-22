// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PartSliceSpec` definitions for Freeform, Base Feature conversion, and Mesh slices:
//! `FreeformBox`, `FreeformPlane`, `FreeformQuadBall`, `ConvertToBaseFeature`, and `Mesh`.

use super::{
    SurfacingSliceConfig,
    edits_ext::{
        convert_base_edit, convert_base_scalars, freeform_edit, freeform_scalars,
        hydrate_single_scalar, mesh_edit, mesh_scalars,
    },
    surfacing_slice_spec,
};
use crate::features::spec::prelude::*;

const LEVEL_OPTS: &[&str] = &["Level1", "Level2", "Level3"];
const OUTPUT_OPTS: &[&str] = &["Surface", "Solid", "Composite"];

const FF_BOX_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "freeform_box",
    title: "Freeform Box",
    collapsed: false,
    fields: &[
        FieldBlueprint::Quantity {
            id: "sizeX",
            label: "Length",
            dimension: Dimension::Length,
            default_expr: "5.0 cm",
        },
        FieldBlueprint::Choice {
            id: "level",
            label: "Subdivision",
            options: LEVEL_OPTS,
            default_selected: "Level2",
            radio: false,
        },
    ],
}];

const FF_PLANE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "freeform_plane",
    title: "Freeform Plane",
    collapsed: false,
    fields: &[
        FieldBlueprint::Quantity {
            id: "sizeX",
            label: "Length",
            dimension: Dimension::Length,
            default_expr: "7.5 cm",
        },
        FieldBlueprint::Choice {
            id: "level",
            label: "Subdivision",
            options: LEVEL_OPTS,
            default_selected: "Level2",
            radio: false,
        },
    ],
}];

const FF_BALL_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "freeform_quadball",
    title: "Freeform QuadBall",
    collapsed: false,
    fields: &[
        FieldBlueprint::Quantity {
            id: "radius",
            label: "Radius",
            dimension: Dimension::Length,
            default_expr: "5.0 cm",
        },
        FieldBlueprint::Choice {
            id: "level",
            label: "Subdivision",
            options: LEVEL_OPTS,
            default_selected: "Level2",
            radio: false,
        },
    ],
}];

const CONVERT_BASE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "convert_base",
    title: "Convert to Base Feature",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "body",
            label: "Target Body",
            kind: SelectorKind::Body,
            min_count: 1,
            max_count: Some(1),
        },
        FieldBlueprint::Quantity {
            id: "outputType",
            label: "Output Type",
            dimension: Dimension::Unitless,
            default_expr: "0",
        },
        FieldBlueprint::Choice {
            id: "outputChoice",
            label: "Output Mode",
            options: OUTPUT_OPTS,
            default_selected: "Surface",
            radio: true,
        },
    ],
}];

const MESH_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "mesh_surface",
    title: "Mesh Surface",
    collapsed: false,
    fields: &[
        FieldBlueprint::Quantity {
            id: "iterations",
            label: "Iterations",
            dimension: Dimension::Unitless,
            default_expr: "0",
        },
        FieldBlueprint::Toggle {
            id: "solid",
            label: "Solid Body",
            default_checked: false,
        },
    ],
}];

fn hydrate_ff_box(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    let val = freeform_scalars(def, p).first().map_or(5.0, |s| s.value);
    panel_map([("sizeX", expr_val(val, "cm"))])
}

fn hydrate_ff_plane(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    let val = freeform_scalars(def, p).first().map_or(7.5, |s| s.value);
    panel_map([("sizeX", expr_val(val, "cm"))])
}

fn hydrate_ff_ball(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    let val = freeform_scalars(def, p).first().map_or(5.0, |s| s.value);
    panel_map([("radius", expr_val(val, "cm"))])
}

fn hydrate_convert(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("body", "outputType", "", convert_base_scalars(def, p))
}

fn hydrate_mesh(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    let val = mesh_scalars(def, p).first().map_or(0.0, |s| s.value);
    let solid = match def {
        PartFeatureDefinition::Surfacing(s) => s.mesh_options().is_some_and(|o| o.solid),
        _ => false,
    };
    panel_map([
        ("iterations", expr_val(val, "")),
        ("solid", PanelValue::Toggle(solid)),
    ])
}

pub(crate) const FREEFORM_BOX_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Freeform.Box",
    label: "Freeform Box",
    tab: "Freeform",
    category: "Create",
    alias: "FFBX",
    primary_word: "FREEFORMBOX",
    aliases: &["FFBOX"],
    syntax: "FREEFORMBOX [sizeX] [sizeY] [sizeZ] [Level1|Level2|Level3]",
    prompt: "Specify dimensions for Freeform Box",
    options: LEVEL_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 0,
    sections: FF_BOX_SECTIONS,
    primary_quantity_id: Some("sizeX"),
    require_positive_primary: true,
    hydrate_edit: hydrate_ff_box,
    scalars: freeform_scalars,
    apply_edit: freeform_edit,
});

pub(crate) const FREEFORM_PLANE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Freeform.Plane",
    label: "Freeform Plane",
    tab: "Freeform",
    category: "Create",
    alias: "FFPL",
    primary_word: "FREEFORMPLANE",
    aliases: &["FFPLANE"],
    syntax: "FREEFORMPLANE [sizeX] [sizeY] [Level1|Level2|Level3]",
    prompt: "Specify dimensions for Freeform Plane",
    options: LEVEL_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 0,
    sections: FF_PLANE_SECTIONS,
    primary_quantity_id: Some("sizeX"),
    require_positive_primary: true,
    hydrate_edit: hydrate_ff_plane,
    scalars: freeform_scalars,
    apply_edit: freeform_edit,
});

pub(crate) const FREEFORM_QUAD_BALL_SPEC: PartSliceSpec =
    surfacing_slice_spec(SurfacingSliceConfig {
        command_id: "Freeform.QuadBall",
        label: "Freeform QuadBall",
        tab: "Freeform",
        category: "Create",
        alias: "FFQB",
        primary_word: "FREEFORMBALL",
        aliases: &["QUADBALL"],
        syntax: "FREEFORMBALL [radius] [Level1|Level2|Level3]",
        prompt: "Specify radius for Freeform QuadBall",
        options: LEVEL_OPTS,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 0,
        sections: FF_BALL_SECTIONS,
        primary_quantity_id: Some("radius"),
        require_positive_primary: true,
        hydrate_edit: hydrate_ff_ball,
        scalars: freeform_scalars,
        apply_edit: freeform_edit,
    });

pub(crate) const CONVERT_TO_BASE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.ConvertToBase",
    label: "Convert to Base Feature",
    tab: "Surface",
    category: "Solidify",
    alias: "CTBF",
    primary_word: "CONVERTBASE",
    aliases: &["BASEFEAT"],
    syntax: "CONVERTBASE <body> [Surface|Solid|Composite]",
    prompt: "Select procedural body to bake into Base Feature",
    options: OUTPUT_OPTS,
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: CONVERT_BASE_SECTIONS,
    primary_quantity_id: Some("outputType"),
    require_positive_primary: false,
    hydrate_edit: hydrate_convert,
    scalars: convert_base_scalars,
    apply_edit: convert_base_edit,
});

pub(crate) const MESH_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Mesh",
    label: "Mesh Surface",
    tab: "Surface",
    category: "Create",
    alias: "MSHS",
    primary_word: "MESHSURF",
    aliases: &["STLMESH"],
    syntax: "MESHSURF <path> [Solid|Surface]",
    prompt: "Specify ASCII STL path for mesh placement",
    options: &["Solid", "Surface"],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 0,
    sections: MESH_SECTIONS,
    primary_quantity_id: Some("iterations"),
    require_positive_primary: false,
    hydrate_edit: hydrate_mesh,
    scalars: mesh_scalars,
    apply_edit: mesh_edit,
});

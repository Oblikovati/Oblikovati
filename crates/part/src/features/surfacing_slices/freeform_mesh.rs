// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PartSliceSpec` definitions for Freeform, Base Feature conversion, and Mesh slices:
//! `FreeformBox`, `FreeformPlane`, `FreeformQuadBall`, `ConvertToBaseFeature`, and `Mesh`.

use super::{
    SurfacingSliceConfig,
    base_panels::{CONVERT_SECTIONS, MESH_SECTIONS, hydrate_convert, hydrate_mesh},
    edits_ext::{
        convert_base_edit, convert_base_scalars, freeform_edit, freeform_scalars, mesh_edit,
        mesh_scalars,
    },
    freeform_panels::{
        BALL_SECTIONS, BOX_SECTIONS, LEVEL_OPTS, PLANE_SECTIONS, hydrate_ball, hydrate_box,
        hydrate_plane,
    },
    surfacing_slice_spec,
};
use crate::features::spec::prelude::*;

pub(crate) const FREEFORM_BOX_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Freeform.Box",
    label: "Freeform Box",
    tab: "Freeform",
    category: "Create",
    alias: "FFBX",
    primary_word: "FREEFORMBOX",
    aliases: &["FFBOX"],
    syntax: "FREEFORMBOX [sizeX] [sizeY] [sizeZ] [Level1|Level2|Level3|Level4]",
    prompt: "Specify dimensions for Freeform Box",
    options: LEVEL_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 0,
    sections: BOX_SECTIONS,
    primary_quantity_id: Some("sizeX"),
    require_positive_primary: true,
    hydrate_edit: hydrate_box,
    scalars: freeform_scalars,
    apply_edit: freeform_edit,
    panel_request: super::freeform_panels::box_request,
});

pub(crate) const FREEFORM_PLANE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Freeform.Plane",
    label: "Freeform Plane",
    tab: "Freeform",
    category: "Create",
    alias: "FFPL",
    primary_word: "FREEFORMPLANE",
    aliases: &["FFPLANE"],
    syntax: "FREEFORMPLANE [sizeX] [sizeY] [Level1|Level2|Level3|Level4]",
    prompt: "Specify dimensions for Freeform Plane",
    options: LEVEL_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 0,
    sections: PLANE_SECTIONS,
    primary_quantity_id: Some("sizeX"),
    require_positive_primary: true,
    hydrate_edit: hydrate_plane,
    scalars: freeform_scalars,
    apply_edit: freeform_edit,
    panel_request: super::freeform_panels::plane_request,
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
        syntax: "FREEFORMBALL [radius] [Level1|Level2|Level3|Level4]",
        prompt: "Specify radius for Freeform QuadBall",
        options: LEVEL_OPTS,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 0,
        sections: BALL_SECTIONS,
        primary_quantity_id: Some("radius"),
        require_positive_primary: true,
        hydrate_edit: hydrate_ball,
        scalars: freeform_scalars,
        apply_edit: freeform_edit,
        panel_request: super::freeform_panels::ball_request,
    });

pub(crate) const CONVERT_TO_BASE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.ConvertToBase",
    label: "Convert to Base Feature",
    tab: "Surface",
    category: "Solidify",
    alias: "CTBF",
    primary_word: "CONVERTBASE",
    aliases: &["BASEFEAT"],
    syntax: "CONVERTBASE (body)",
    prompt: "Select procedural body to bake into Base Feature",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: CONVERT_SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: hydrate_convert,
    scalars: convert_base_scalars,
    apply_edit: convert_base_edit,
    panel_request: super::base_panels::convert_request,
});

pub(crate) const MESH_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Mesh",
    label: "Mesh Surface",
    tab: "Surface",
    category: "Create",
    alias: "MSHS",
    primary_word: "MESHSURF",
    aliases: &["STLMESH"],
    syntax: "MESHSURF",
    prompt: "Enter the path of an ASCII STL file",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 0,
    sections: MESH_SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: hydrate_mesh,
    scalars: mesh_scalars,
    apply_edit: mesh_edit,
    panel_request: super::base_panels::mesh_request,
});

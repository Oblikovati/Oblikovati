// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PartSliceSpec` definitions for primary surfacing slices:
//! `BoundaryPatch`, `RuledSurface`, `NetworkSurface`, `FillSurface`, `FitSurface`,
//! `BridgeSurface`, and `SurfaceOffset`.

use super::{
    SurfacingSliceConfig,
    edits::{
        boundary_patch_edit, boundary_patch_scalars, bridge_edit, bridge_scalars, fill_edit,
        fill_scalars, fit_edit, fit_scalars, network_edit, network_scalars, offset_edit,
        offset_scalars, ruled_edit, ruled_scalars,
    },
    edits_ext::hydrate_single_scalar,
    surfacing_slice_spec,
};
use crate::features::spec::prelude::*;

const CONTINUITY_OPTS: &[&str] = &["G0", "G1", "G2", "G3"];
const RULED_OPTS: &[&str] = &["Normal", "Tangent", "Sweep"];

const BOUNDARY_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "boundary_patch",
    title: "Boundary Patch",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "edges",
            label: "Boundary Loop",
            kind: SelectorKind::Edge,
            min_count: 1,
            max_count: None,
        },
        FieldBlueprint::Quantity {
            id: "weight",
            label: "Tangent Weight",
            dimension: Dimension::Unitless,
            default_expr: "1.0",
        },
        FieldBlueprint::Choice {
            id: "condition",
            label: "Continuity",
            options: CONTINUITY_OPTS,
            default_selected: "G0",
            radio: false,
        },
    ],
}];

const RULED_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "ruled_surface",
    title: "Ruled Surface",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "edges",
            label: "Edges / Profile",
            kind: SelectorKind::Edge,
            min_count: 1,
            max_count: None,
        },
        FieldBlueprint::Quantity {
            id: "distance",
            label: "Distance",
            dimension: Dimension::Length,
            default_expr: "2.0 cm",
        },
        FieldBlueprint::Choice {
            id: "mode",
            label: "Type",
            options: RULED_OPTS,
            default_selected: "Normal",
            radio: true,
        },
    ],
}];

const NETWORK_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "network_surface",
    title: "Network Surface",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "curves",
            label: "U/V Curves",
            kind: SelectorKind::Edge,
            min_count: 1,
            max_count: None,
        },
        FieldBlueprint::Quantity {
            id: "crown",
            label: "Crown",
            dimension: Dimension::Length,
            default_expr: "0.0 cm",
        },
    ],
}];

const FILL_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "fill_surface",
    title: "Fill Surface",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "surfaces",
            label: "Boundary Surfaces",
            kind: SelectorKind::Face,
            min_count: 1,
            max_count: None,
        },
        FieldBlueprint::Quantity {
            id: "crown",
            label: "Crown",
            dimension: Dimension::Length,
            default_expr: "0.0 cm",
        },
        FieldBlueprint::Choice {
            id: "continuity",
            label: "Continuity",
            options: CONTINUITY_OPTS,
            default_selected: "G1",
            radio: false,
        },
    ],
}];

const FIT_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "fit_surface",
    title: "Fit Surface",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "cloud",
            label: "Point Cloud / Surface",
            kind: SelectorKind::Face,
            min_count: 1,
            max_count: Some(1),
        },
        FieldBlueprint::Quantity {
            id: "degree",
            label: "Degree",
            dimension: Dimension::Unitless,
            default_expr: "3",
        },
    ],
}];

const BRIDGE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "bridge_surface",
    title: "Bridge Surface",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "surfaces",
            label: "Surfaces",
            kind: SelectorKind::Face,
            min_count: 1,
            max_count: Some(2),
        },
        FieldBlueprint::Quantity {
            id: "scaleA",
            label: "Scale A",
            dimension: Dimension::Unitless,
            default_expr: "1.0",
        },
        FieldBlueprint::Choice {
            id: "continuityA",
            label: "Continuity A",
            options: CONTINUITY_OPTS,
            default_selected: "G2",
            radio: false,
        },
    ],
}];

const OFFSET_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "surface_offset",
    title: "Surface Offset",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "surface",
            label: "Surface",
            kind: SelectorKind::Face,
            min_count: 1,
            max_count: Some(1),
        },
        FieldBlueprint::Quantity {
            id: "distance",
            label: "Distance",
            dimension: Dimension::Length,
            default_expr: "1.0 cm",
        },
    ],
}];

fn hydrate_boundary(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("edges", "weight", "", boundary_patch_scalars(def, p))
}

fn hydrate_ruled(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("edges", "distance", "cm", ruled_scalars(def, p))
}

fn hydrate_network(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("curves", "crown", "cm", network_scalars(def, p))
}

fn hydrate_fill(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("surfaces", "crown", "cm", fill_scalars(def, p))
}

fn hydrate_fit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("cloud", "degree", "", fit_scalars(def, p))
}

fn hydrate_bridge(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("surfaces", "scaleA", "", bridge_scalars(def, p))
}

fn hydrate_offset(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("surface", "distance", "cm", offset_scalars(def, p))
}

pub(crate) const BOUNDARY_PATCH_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.BoundaryPatch",
    label: "Boundary Patch",
    tab: "Surface",
    category: "Create",
    alias: "BPAT",
    primary_word: "BOUNDARYPATCH",
    aliases: &["PATCH"],
    syntax: "BOUNDARYPATCH <edges> [G0|G1|G2]",
    prompt: "Select boundary loop or sketch profile",
    options: CONTINUITY_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: BOUNDARY_SECTIONS,
    primary_quantity_id: Some("weight"),
    require_positive_primary: true,
    hydrate_edit: hydrate_boundary,
    scalars: boundary_patch_scalars,
    apply_edit: boundary_patch_edit,
});

pub(crate) const RULED_SURFACE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.RuledSurface",
    label: "Ruled Surface",
    tab: "Surface",
    category: "Create",
    alias: "RUL",
    primary_word: "RULEDSURF",
    aliases: &["RULED"],
    syntax: "RULEDSURF <edges> <distance> [Normal|Tangent|Sweep]",
    prompt: "Select edges or profile curve for ruled surface",
    options: RULED_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: RULED_SECTIONS,
    primary_quantity_id: Some("distance"),
    require_positive_primary: true,
    hydrate_edit: hydrate_ruled,
    scalars: ruled_scalars,
    apply_edit: ruled_edit,
});

pub(crate) const NETWORK_SURFACE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.NetworkSurface",
    label: "Network Surface",
    tab: "Surface",
    category: "Create",
    alias: "NETS",
    primary_word: "NETWORKSURF",
    aliases: &["NETWORK"],
    syntax: "NETWORKSURF <uCurves> [vCurves] [G0|G1|G2]",
    prompt: "Select U and V curve network",
    options: CONTINUITY_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: NETWORK_SECTIONS,
    primary_quantity_id: Some("crown"),
    require_positive_primary: false,
    hydrate_edit: hydrate_network,
    scalars: network_scalars,
    apply_edit: network_edit,
});

pub(crate) const FILL_SURFACE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.FillSurface",
    label: "Fill Surface",
    tab: "Surface",
    category: "Create",
    alias: "FILS",
    primary_word: "FILLSURF",
    aliases: &["NFILL"],
    syntax: "FILLSURF <surfaces> [G0|G1|G2]",
    prompt: "Select boundary surfaces to fill opening",
    options: CONTINUITY_OPTS,
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: FILL_SECTIONS,
    primary_quantity_id: Some("crown"),
    require_positive_primary: false,
    hydrate_edit: hydrate_fill,
    scalars: fill_scalars,
    apply_edit: fill_edit,
});

pub(crate) const FIT_SURFACE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.FitSurface",
    label: "Fit Surface",
    tab: "Surface",
    category: "Create",
    alias: "FITS",
    primary_word: "FITSURF",
    aliases: &["FITCLOUD"],
    syntax: "FITSURF <cloud> [degree] [nu] [nv]",
    prompt: "Select point cloud or surface target to fit",
    options: &["Degree3", "Degree2"],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: FIT_SECTIONS,
    primary_quantity_id: Some("degree"),
    require_positive_primary: true,
    hydrate_edit: hydrate_fit,
    scalars: fit_scalars,
    apply_edit: fit_edit,
});

pub(crate) const BRIDGE_SURFACE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.BridgeSurface",
    label: "Bridge Surface",
    tab: "Surface",
    category: "Blend & Fillet",
    alias: "BRGS",
    primary_word: "BRIDGESURF",
    aliases: &["BRIDGE"],
    syntax: "BRIDGESURF <surfaceA> <surfaceB> [G0|G1|G2]",
    prompt: "Select two surfaces to bridge",
    options: CONTINUITY_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: BRIDGE_SECTIONS,
    primary_quantity_id: Some("scaleA"),
    require_positive_primary: true,
    hydrate_edit: hydrate_bridge,
    scalars: bridge_scalars,
    apply_edit: bridge_edit,
});

pub(crate) const SURFACE_OFFSET_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Offset",
    label: "Surface Offset",
    tab: "Surface",
    category: "Modify",
    alias: "SOFF",
    primary_word: "SURFOFFSET",
    aliases: &["OFFSETSURF"],
    syntax: "SURFOFFSET <surface> <distance>",
    prompt: "Select surface and offset distance",
    options: &["Flip"],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: OFFSET_SECTIONS,
    primary_quantity_id: Some("distance"),
    require_positive_primary: false,
    hydrate_edit: hydrate_offset,
    scalars: offset_scalars,
    apply_edit: offset_edit,
});

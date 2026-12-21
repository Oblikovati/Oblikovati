// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PartSliceSpec` definitions for modify and refine surfacing slices:
//! `SurfaceFillet`, `Trim`, `Extend`, `AlignSurface`, `RebuildSurface`, and `FairSurface`.

use super::{
    SurfacingSliceConfig,
    edits_ext::hydrate_single_scalar,
    edits_modify::{
        align_edit, align_scalars, extend_edit, extend_scalars, fair_edit, fair_scalars,
        fillet_edit, fillet_scalars, rebuild_edit, rebuild_scalars, stitch_edit, stitch_scalars,
        trim_edit, trim_scalars,
    },
    surfacing_slice_spec,
};
use crate::features::spec::prelude::*;

const FILLET_MODES: &[&str] = &["Circular", "Chordal", "G2Curvature", "G3"];
const TRIM_MODES: &[&str] = &["KeepInside", "KeepOutside", "Divide"];
const EXTEND_MODES: &[&str] = &["Linear", "Extrapolate", "Circular"];
const ALIGN_MODES: &[&str] = &["G0", "G1", "G2", "G3"];

const FILLET_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "surface_fillet",
    title: "Surface Fillet",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "surfaces",
            label: "Support Surfaces",
            kind: SelectorKind::Face,
            min_count: 1,
            max_count: None,
        },
        FieldBlueprint::Quantity {
            id: "radius",
            label: "Radius",
            dimension: Dimension::Length,
            default_expr: "1.0 cm",
        },
        FieldBlueprint::Choice {
            id: "sectionMode",
            label: "Section Mode",
            options: FILLET_MODES,
            default_selected: "Circular",
            radio: false,
        },
    ],
}];

const TRIM_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "surface_trim",
    title: "Surface Trim",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "target",
            label: "Target Surface",
            kind: SelectorKind::Face,
            min_count: 1,
            max_count: Some(1),
        },
        FieldBlueprint::Quantity {
            id: "modeIndex",
            label: "Trim Mode",
            dimension: Dimension::Unitless,
            default_expr: "0",
        },
        FieldBlueprint::Choice {
            id: "trimMode",
            label: "Keep Region",
            options: TRIM_MODES,
            default_selected: "KeepInside",
            radio: true,
        },
    ],
}];

const EXTEND_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "surface_extend",
    title: "Surface Extend",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "edges",
            label: "Boundary Edges",
            kind: SelectorKind::Edge,
            min_count: 1,
            max_count: None,
        },
        FieldBlueprint::Quantity {
            id: "distance",
            label: "Distance",
            dimension: Dimension::Length,
            default_expr: "1.5 cm",
        },
        FieldBlueprint::Choice {
            id: "extendMode",
            label: "Extend Mode",
            options: EXTEND_MODES,
            default_selected: "Linear",
            radio: false,
        },
    ],
}];

const ALIGN_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "align_surface",
    title: "Align Surface",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "surfaces",
            label: "Master & Slave",
            kind: SelectorKind::Face,
            min_count: 1,
            max_count: Some(2),
        },
        FieldBlueprint::Quantity {
            id: "tangentScale",
            label: "Tangent Scale",
            dimension: Dimension::Unitless,
            default_expr: "1.0",
        },
        FieldBlueprint::Choice {
            id: "continuity",
            label: "Continuity",
            options: ALIGN_MODES,
            default_selected: "G2",
            radio: false,
        },
    ],
}];

const REBUILD_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "rebuild_surface",
    title: "Rebuild Surface",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "surface",
            label: "Target Surface",
            kind: SelectorKind::Face,
            min_count: 1,
            max_count: Some(1),
        },
        FieldBlueprint::Quantity {
            id: "spansU",
            label: "Spans U",
            dimension: Dimension::Unitless,
            default_expr: "2",
        },
    ],
}];

const FAIR_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "fair_surface",
    title: "Fair Surface",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "surface",
            label: "Target Surface",
            kind: SelectorKind::Face,
            min_count: 1,
            max_count: Some(1),
        },
        FieldBlueprint::Quantity {
            id: "smoothingFactor",
            label: "Smoothing Factor",
            dimension: Dimension::Unitless,
            default_expr: "0.4",
        },
    ],
}];

fn hydrate_fillet(def: &PartFeatureDefinition, p: &ParameterSheet) -> InitialPanelValues {
    hydrate_single_scalar("surfaces", "radius", "cm", fillet_scalars(def, p))
}

fn hydrate_trim(def: &PartFeatureDefinition, p: &ParameterSheet) -> InitialPanelValues {
    let val = trim_scalars(def, p).first().map_or(0.0, |s| s.value);
    let mode = match val.round() as i64 {
        1 => "KeepOutside",
        2 => "Divide",
        _ => "KeepInside",
    };
    panel_map([
        ("target", sel_val(vec!["target:0".into()])),
        ("modeIndex", expr_val(val, "")),
        ("trimMode", PanelValue::Choice(mode.into())),
    ])
}

fn hydrate_extend(def: &PartFeatureDefinition, p: &ParameterSheet) -> InitialPanelValues {
    hydrate_single_scalar("edges", "distance", "cm", extend_scalars(def, p))
}

fn hydrate_align(def: &PartFeatureDefinition, p: &ParameterSheet) -> InitialPanelValues {
    hydrate_single_scalar("surfaces", "tangentScale", "", align_scalars(def, p))
}

fn hydrate_rebuild(def: &PartFeatureDefinition, p: &ParameterSheet) -> InitialPanelValues {
    hydrate_single_scalar("surface", "spansU", "", rebuild_scalars(def, p))
}

fn hydrate_fair(def: &PartFeatureDefinition, p: &ParameterSheet) -> InitialPanelValues {
    hydrate_single_scalar("surface", "smoothingFactor", "", fair_scalars(def, p))
}

pub(crate) const SURFACE_FILLET_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Fillet",
    label: "Surface Fillet",
    tab: "Surface",
    category: "Blend & Fillet",
    alias: "SFIL",
    primary_word: "SURFFILLET",
    aliases: &["SFILLET"],
    syntax: "SURFFILLET <setA> <setB> <radius> [Circular|Chordal|G2Curvature]",
    prompt: "Select two support surface sets and radius",
    options: FILLET_MODES,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: FILLET_SECTIONS,
    primary_quantity_id: Some("radius"),
    require_positive_primary: true,
    hydrate_edit: hydrate_fillet,
    scalars: fillet_scalars,
    apply_edit: fillet_edit,
});

pub(crate) const TRIM_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Trim",
    label: "Surface Trim",
    tab: "Surface",
    category: "Modify",
    alias: "STRM",
    primary_word: "SURFTRIM",
    aliases: &["TRIMSRF"],
    syntax: "SURFTRIM <target> <tool> [KeepInside|KeepOutside|Divide]",
    prompt: "Select surface and cutting tool",
    options: TRIM_MODES,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: TRIM_SECTIONS,
    primary_quantity_id: Some("modeIndex"),
    require_positive_primary: false,
    hydrate_edit: hydrate_trim,
    scalars: trim_scalars,
    apply_edit: trim_edit,
});

pub(crate) const EXTEND_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Extend",
    label: "Surface Extend",
    tab: "Surface",
    category: "Modify",
    alias: "SEXT",
    primary_word: "SURFEXTEND",
    aliases: &["EXTENDSRF"],
    syntax: "SURFEXTEND <edges> <distance> [Linear|Extrapolate|Circular]",
    prompt: "Select boundary edges and extension distance",
    options: EXTEND_MODES,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: EXTEND_SECTIONS,
    primary_quantity_id: Some("distance"),
    require_positive_primary: true,
    hydrate_edit: hydrate_extend,
    scalars: extend_scalars,
    apply_edit: extend_edit,
});

pub(crate) const ALIGN_SURFACE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Align",
    label: "Align Surface",
    tab: "Surface",
    category: "Sculpt & Refine",
    alias: "ALNS",
    primary_word: "ALIGNSURF",
    aliases: &["ALIGN"],
    syntax: "ALIGNSURF <master> <slave> [G0|G1|G2|G3]",
    prompt: "Select master and slave surface edges",
    options: ALIGN_MODES,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: ALIGN_SECTIONS,
    primary_quantity_id: Some("tangentScale"),
    require_positive_primary: true,
    hydrate_edit: hydrate_align,
    scalars: align_scalars,
    apply_edit: align_edit,
});

pub(crate) const REBUILD_SURFACE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Rebuild",
    label: "Rebuild Surface",
    tab: "Surface",
    category: "Sculpt & Refine",
    alias: "RBDS",
    primary_word: "REBUILDSURF",
    aliases: &["REBUILD"],
    syntax: "REBUILDSURF <surface> [spansU] [spansV]",
    prompt: "Select surface and target degree/spans",
    options: &["NonRational"],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: REBUILD_SECTIONS,
    primary_quantity_id: Some("spansU"),
    require_positive_primary: true,
    hydrate_edit: hydrate_rebuild,
    scalars: rebuild_scalars,
    apply_edit: rebuild_edit,
});

pub(crate) const FAIR_SURFACE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Fair",
    label: "Fair Surface",
    tab: "Surface",
    category: "Sculpt & Refine",
    alias: "FAIRS",
    primary_word: "FAIRSURF",
    aliases: &["FAIR"],
    syntax: "FAIRSURF <surface> [smoothingFactor] [iterations]",
    prompt: "Select surface to fair curvature wrinkles",
    options: &["LockBoundary"],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: FAIR_SECTIONS,
    primary_quantity_id: Some("smoothingFactor"),
    require_positive_primary: true,
    hydrate_edit: hydrate_fair,
    scalars: fair_scalars,
    apply_edit: fair_edit,
});

const STITCH_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "stitch_settings",
    title: "Stitch",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "surfaces",
            label: "Surfaces",
            kind: SelectorKind::Body,
            min_count: 2,
            max_count: None,
        },
        FieldBlueprint::Quantity {
            id: "tolerance",
            label: "Tolerance",
            dimension: Dimension::Length,
            default_expr: "0.01 cm",
        },
        FieldBlueprint::Toggle {
            id: "maintainAsSurface",
            label: "Maintain as Surface",
            default_checked: true,
        },
    ],
}];

fn stitch_surface_tokens(s: &crate::feature::stitch::StitchDefinition) -> Vec<String> {
    let sources = s.surface_sources();
    s.surfaces()
        .iter()
        .enumerate()
        .map(|(i, raw)| stitch_surface_token(sources, i, raw))
        .collect()
}

fn stitch_surface_token(sources: &[crate::feature::FeatureId], idx: usize, raw: &[u8]) -> String {
    match sources.get(idx) {
        Some(&src) if sources.iter().filter(|&&f| f == src).count() == 1 => {
            format!("body:{}", src.0)
        }
        _ => crate::kernel::body_queries::hex_key(raw),
    }
}

fn hydrate_stitch(def: &PartFeatureDefinition, p: &ParameterSheet) -> InitialPanelValues {
    let val = stitch_scalars(def, p).first().map_or(0.01, |s| s.value);
    let (keys, maintain) = match def {
        PartFeatureDefinition::Stitch(s) => (stitch_surface_tokens(s), s.maintain_as_surface()),
        _ => (Vec::new(), true),
    };
    panel_map([
        ("surfaces", sel_val(keys)),
        ("tolerance", expr_val(val, "cm")),
        ("maintainAsSurface", PanelValue::Toggle(maintain)),
    ])
}

pub(crate) const STITCH_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Stitch",
    label: "Stitch Surface",
    tab: "Surface",
    category: "Surface",
    alias: "SURFSTITCH",
    primary_word: "SURFSTITCH",
    aliases: &["STITCH"],
    syntax: "SURFSTITCH (surfaces)",
    prompt: "Select adjacent surface bodies to stitch",
    options: &["MaintainAsSurface"],
    button_style: LARGE_ICON_BUTTON,
    min_picks: 2,
    sections: STITCH_SECTIONS,
    primary_quantity_id: Some("tolerance"),
    require_positive_primary: true,
    hydrate_edit: hydrate_stitch,
    scalars: stitch_scalars,
    apply_edit: stitch_edit,
});
